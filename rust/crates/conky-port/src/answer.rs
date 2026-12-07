//! Answering: what a cell does with a stream opened on `conky/port/1`.

use core::{
    future::{Future, poll_fn},
    pin::{Pin, pin},
    task::Poll,
};
use std::sync::Arc;

use conky_cell::{Admitting, Cell, Current, Labels, Life, Pool};
use conky_link::{Connection, Endpoint, Identity, Secret, Settings, Stream};

use crate::{
    Board, Error, Kind, LABEL, MAX_FIRST_LINE, MAX_STREAMS, Reason, Result,
    port::{check_name, check_type},
};

type Held = Pin<Box<dyn Future<Output = ()> + Send>>;
type Handle<S> = Arc<dyn Fn(Incoming<S>) -> Held + Send + Sync>;

/// A stream the cell refused on `conky/port/1`, as it is handed to the report.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal {
    /// The port the first line named; empty when the first line is not a name and a type.
    pub port: String,
    /// The proven identity of the opener.
    pub opener: Identity,
    /// Why it was refused.
    pub reason: Reason,
}

/// What is handed each refusal, as it is made.
pub type Report = Arc<dyn Fn(&Refusal) + Send + Sync>;

/// A stream that reached an input, with the port it was opened to and the identity the link
/// proved for whoever opened it.
#[derive(Debug)]
pub struct Incoming<S> {
    /// The stream. The cell has read the first line and written `ok`; the rest is the
    /// answerer's.
    pub stream: S,
    /// The name of the port.
    pub port: String,
    /// The proven identity of the opener.
    pub opener: Identity,
}

/// What answers at each input the caller chooses. An input with no answerer is listed and
/// refuses every stream.
pub struct Answerers<E: Endpoint> {
    list: Vec<(String, Handle<<E::Connection as Connection>::Stream>)>,
}

impl<E: Endpoint> Answerers<E> {
    /// No answerer.
    pub fn new() -> Self {
        Self { list: Vec::new() }
    }

    /// Sets the answerer for an input, in place of any set before. It is driven within the
    /// cell's life, once for each stream opened to the port.
    #[must_use]
    pub fn at<F>(
        mut self,
        port: impl Into<String>,
        answer: impl Fn(Incoming<<E::Connection as Connection>::Stream>) -> F + Send + Sync + 'static,
    ) -> Self
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let port = port.into();
        self.list.retain(|(have, _)| *have != port);
        self.list
            .push((port, Arc::new(move |i| Box::pin(answer(i)))));
        self
    }
}

impl<E: Endpoint> Answerers<E> {
    /// The ports an answerer is set for, in the order they were set.
    pub fn ports(&self) -> impl Iterator<Item = &str> {
        self.list.iter().map(|(port, _)| port.as_str())
    }
}

impl<E: Endpoint> Default for Answerers<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: Endpoint> core::fmt::Debug for Answerers<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list()
            .entries(self.list.iter().map(|(port, _)| port))
            .finish()
    }
}

/// What every connection of a started cell shares.
struct Served<S> {
    board: Board,
    /// Read at each stream, so that who a port admits and what a refusal carries are the
    /// description as it is then.
    current: Current,
    answerers: Vec<(String, Handle<S>)>,
    report: Option<Report>,
}

/// Starts a cell with its board: the board is read from the cell's description, `conky/port/1`
/// is registered with the cell, and each answerer is bound to its input or wall port. An answerer
/// for a port that is not a declared input or wall port refuses the start. Everything else is
/// the cell's own [`start`](Cell::start_with). Who the cell admits at the link is its own `admit`
/// and the `admit` of every `in` and `wall` entry, read from the description at each connection.
pub async fn start<E: Endpoint>(
    cell: &Cell<E>,
    settings: Settings,
    open: impl AsyncFnOnce(&Secret, Settings) -> conky_link::Result<E>,
    answerers: Answerers<E>,
) -> Result<Life> {
    start_with(
        cell,
        settings,
        open,
        answerers,
        None,
        Arc::new(|_, list| list),
    )
    .await
}

/// Starts a cell as [`start`] does, with a `report` handed each stream the cell refuses, and
/// `admitting`, which a layer above hands down: it is given the description and the identities
/// listed so far, which end with every entry's list, and gives those the link is to admit.
pub async fn start_with<E: Endpoint>(
    cell: &Cell<E>,
    settings: Settings,
    open: impl AsyncFnOnce(&Secret, Settings) -> conky_link::Result<E>,
    answerers: Answerers<E>,
    report: Option<Report>,
    admitting: Admitting,
) -> Result<Life> {
    let board = Board::of(&cell.description())?;
    for (port, _) in &answerers.list {
        if !board
            .ports()
            .iter()
            .any(|p| p.name() == port && takes_in(p.kind()))
        {
            return Err(Error::NotAnInput {
                port: port.clone(),
                inputs: board
                    .ports()
                    .iter()
                    .filter(|p| takes_in(p.kind()))
                    .map(|p| p.name().to_owned())
                    .collect(),
            });
        }
    }
    let served = Arc::new(Served {
        board,
        current: cell.current(),
        answerers: answerers.list,
        report,
    });
    let labels = Labels::<E>::new().at(LABEL, move |connection| serve(connection, served.clone()));
    let admitting: Admitting = Arc::new(move |description, mut list| {
        if let Ok(lists) = Board::admitting(description) {
            for identity in lists.into_iter().flat_map(|(_, identities)| identities) {
                if !list.contains(&identity) {
                    list.push(identity);
                }
            }
        }
        admitting(description, list)
    });
    Ok(cell.start_with(settings, open, labels, admitting).await?)
}

/// Whether a port of this kind is opened to, as an input is.
fn takes_in(kind: Kind) -> bool {
    matches!(kind, Kind::In | Kind::Wall)
}

/// Answers the streams of one connection together, at most [`MAX_STREAMS`] at once, until the
/// connection ends.
async fn serve<C: Connection>(connection: C, served: Arc<Served<C::Stream>>) {
    let opener = connection.remote_identity();
    let mut streams = Pool::new();
    loop {
        let mut accept = pin!(connection.accept_stream());
        let step = poll_fn(|cx| {
            streams.drive(cx);
            if streams.len() < MAX_STREAMS
                && let Poll::Ready(stream) = accept.as_mut().poll(cx)
            {
                return Poll::Ready(stream);
            }
            Poll::Pending
        })
        .await;
        match step {
            Ok(stream) => streams.push(answer(stream, opener, served.clone())),
            Err(_) => break,
        }
    }
}

/// One stream: read the first line, and either refuse or say `ok` and hand the stream on.
async fn answer<S: Stream>(mut stream: S, opener: Identity, served: Arc<Served<S>>) {
    let Some(line) = first_line(&mut stream).await else {
        return;
    };
    let (port, handle) = match check(&served, opener, line.as_deref()) {
        Ok(found) => found,
        Err(reason) => {
            if let Some(report) = &served.report {
                let port = line
                    .as_deref()
                    .and_then(|line| line.split_once(' '))
                    .map_or("", |(name, _)| name);
                report(&Refusal {
                    port: port.to_owned(),
                    opener,
                    reason,
                });
            }
            let mut said = format!("refused: {}\n", reason.as_str()).into_bytes();
            said.extend_from_slice(served.current.description().to_text().as_bytes());
            if stream.write(&said).await.is_ok() {
                let _ = stream.finish().await;
            }
            return;
        }
    };
    if stream.write(b"ok\n").await.is_err() {
        return;
    }
    let incoming = Incoming {
        stream,
        port: port.to_owned(),
        opener,
    };
    handle(incoming).await;
}

/// The checks, in their fixed order. The first that fails is the reason.
fn check<'a, S>(
    served: &'a Served<S>,
    opener: Identity,
    line: Option<&'a str>,
) -> core::result::Result<(&'a str, &'a Handle<S>), Reason> {
    let (name, type_label) = line
        .and_then(|line| line.split_once(' '))
        .filter(|(name, type_label)| check_name(name).is_ok() && check_type(type_label).is_ok())
        .ok_or(Reason::Malformed)?;
    let port = served.board.get(name).ok_or(Reason::Unknown)?;
    if !takes_in(port.kind()) {
        return Err(Reason::Kind);
    }
    // Read from the description as it is now, so a change is taken at the next stream.
    let admitted = Board::admitting(&served.current.description())
        .ok()
        .and_then(|lists| lists.into_iter().find(|(have, _)| have == name))
        .is_some_and(|(_, list)| list.contains(&opener));
    if !admitted {
        return Err(Reason::Admit);
    }
    if port.type_label() != type_label {
        return Err(Reason::Type);
    }
    let (_, handle) = served
        .answerers
        .iter()
        .find(|(have, _)| have == name)
        .ok_or(Reason::Unanswered)?;
    Ok((name, handle))
}

/// Reads the first line one byte at a time, so that no byte past it is taken from the stream.
/// `None` when the stream failed, so that nothing can be said; `Some(None)` when what was read
/// is not a line.
async fn first_line<S: Stream>(stream: &mut S) -> Option<Option<String>> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    while line.len() < MAX_FIRST_LINE {
        match stream.read(&mut byte).await {
            Ok(Some(_)) if byte[0] == b'\n' => {
                return Some(String::from_utf8(line).ok());
            }
            Ok(Some(_)) => line.push(byte[0]),
            Ok(None) => return Some(None),
            Err(_) => return None,
        }
    }
    Some(None)
}
