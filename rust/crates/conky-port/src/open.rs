//! Listing and opening: from a bare endpoint, and from a running cell's output or slot.

use core::{
    future::{Future, poll_fn},
    pin::pin,
    task::Poll,
};

use conky_cell::{Cell, Description, Dial, LIMIT, ask};
use conky_link::{Connection, Endpoint, Identity, Stream, StreamReader, StreamWriter};

use crate::{
    Board, Error, Kind, LABEL, Listed, MAX_ANSWER_LINE, Reason, Result,
    port::{check_name, check_type},
};

/// A stream that reached an input, with the connection it is on. The opener is the one who
/// closes the connection, after it has read.
#[derive(Debug)]
pub struct Opened<C: Connection> {
    /// The stream: bytes both ways, the answerer's end after the cell's `ok`.
    pub stream: C::Stream,
    /// The connection the stream is on.
    pub connection: C,
}

/// The board of the cell `dial` names, asked from any endpoint of the link. It is read from the
/// description the cell gives on `conky/cell/1`, checked as the cell layer checks it. A cell that
/// declares no ports gives the empty board.
pub async fn ports_of<E: Endpoint>(
    endpoint: &E,
    dial: Dial<'_>,
    deadline: impl Future<Output = ()> + Send,
) -> Result<Board> {
    let description = ask(endpoint, dial, deadline).await?;
    Board::of(&description)
}

/// Opens the port `port` of the cell `dial` names, naming the type `type_label`, from a bare
/// endpoint of the link. On `ok` the stream is given. When the cell refuses, the error says why
/// and holds the board the cell gave. The whole is raced against `deadline`.
pub async fn open<E: Endpoint>(
    endpoint: &E,
    dial: Dial<'_>,
    port: &str,
    type_label: &str,
    deadline: impl Future<Output = ()> + Send,
) -> Result<Opened<E::Connection>> {
    check_name(port)?;
    check_type(type_label)?;
    let dialling = async {
        endpoint
            .dial(dial.identity, dial.addresses, LABEL, dial.within)
            .await
            .map_err(Error::from)
    };
    open_on(dialling, endpoint.identity(), port, type_label, deadline).await
}

/// Opens the port `port` of the cell `dial` names from `from`, one of the running cell's own
/// outputs, slots or wall ports. The type sent is the type the cell's board declares for that port. A port
/// the board does not declare as an output, a slot or a wall port is refused before any dial.
pub async fn open_from<E: Endpoint>(
    cell: &Cell<E>,
    from: &str,
    dial: Dial<'_>,
    port: &str,
    deadline: impl Future<Output = ()> + Send,
) -> Result<Opened<E::Connection>> {
    let board = Board::of(&cell.description())?;
    let Some(from) = board
        .ports()
        .iter()
        .find(|p| p.name() == from && matches!(p.kind(), Kind::Out | Kind::Slot | Kind::Wall))
    else {
        return Err(Error::NotAnOpener {
            port: from.to_owned(),
            outputs: board
                .ports()
                .iter()
                .filter(|p| matches!(p.kind(), Kind::Out | Kind::Slot | Kind::Wall))
                .map(|p| p.name().to_owned())
                .collect(),
        });
    };
    check_name(port)?;
    let dialling = async { cell.dial(dial, LABEL).await.map_err(Error::from) };
    open_on(dialling, cell.identity(), port, from.type_label(), deadline).await
}

/// Dials, opens a stream, writes the first line and reads the answer, all raced against the
/// deadline. The connection is closed unless the stream is given.
async fn open_on<C: Connection>(
    dialling: impl Future<Output = Result<C>>,
    own: Identity,
    port: &str,
    type_label: &str,
    deadline: impl Future<Output = ()>,
) -> Result<Opened<C>> {
    let mut reached = None;
    let outcome = race(deadline, async {
        let connection = reached.insert(dialling.await?);
        exchange(connection, own, port, type_label).await
    })
    .await;
    match (outcome, reached) {
        (Ok(stream), Some(connection)) => Ok(Opened { stream, connection }),
        (Err(e), Some(connection)) => {
            connection.close().await;
            Err(e)
        }
        (Err(e), None) => Err(e),
        (Ok(_), None) => Err(conky_link::Error::Closed.into()),
    }
}

async fn exchange<C: Connection>(
    connection: &C,
    own: Identity,
    port: &str,
    type_label: &str,
) -> Result<C::Stream> {
    let mut stream = connection.open_stream().await?;
    stream
        .write(format!("{port} {type_label}\n").as_bytes())
        .await?;
    let answer = read_line(&mut stream).await?;
    if answer == "ok" {
        return Ok(stream);
    }
    let reason = answer
        .strip_prefix("refused: ")
        .and_then(Reason::from_text)
        .ok_or(Error::NotSpeakingPorts)?;
    let mut text = Vec::new();
    let mut chunk = [0u8; 512];
    while text.len() <= LIMIT {
        let room = (LIMIT + 1 - text.len()).min(chunk.len());
        match stream.read(&mut chunk[..room]).await? {
            Some(n) => text.extend_from_slice(&chunk[..n]),
            None => break,
        }
    }
    let description = Description::from_text(&text)?;
    if description.identity() != connection.remote_identity() {
        return Err(Error::RefusedByAnother {
            port: port.to_owned(),
        });
    }
    let admitted = Board::admitting(&description)
        .ok()
        .and_then(|lists| lists.into_iter().find(|(name, _)| name == port))
        .map(|(_, list)| list)
        .unwrap_or_default();
    Err(Error::Refused {
        reason,
        listed: Box::new(Listed {
            opener: own,
            admitted,
        }),
        port: port.to_owned(),
        sent: type_label.to_owned(),
        board: Board::of(&description)?,
    })
}

/// Reads the answer's first line one byte at a time, at most 32 bytes, so that nothing past it
/// is taken from the stream.
async fn read_line<S: Stream>(stream: &mut S) -> Result<String> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    while line.len() < MAX_ANSWER_LINE {
        match stream.read(&mut byte).await? {
            Some(_) if byte[0] == b'\n' => {
                return String::from_utf8(line).map_err(|_| Error::NotSpeakingPorts);
            }
            Some(_) => line.push(byte[0]),
            None => break,
        }
    }
    Err(Error::NotSpeakingPorts)
}

/// Runs `work`; if `deadline` finishes first the work is dropped and the link's time-out is
/// returned.
async fn race<T>(
    deadline: impl Future<Output = ()>,
    work: impl Future<Output = Result<T>>,
) -> Result<T> {
    let mut work = pin!(work);
    let mut deadline = pin!(deadline);
    poll_fn(|cx| {
        if let Poll::Ready(done) = work.as_mut().poll(cx) {
            return Poll::Ready(done);
        }
        if deadline.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(conky_link::Error::TimedOut.into()));
        }
        Poll::Pending
    })
    .await
}
