//! A cell's life: accept, answer every connection by its label, until stopped.

use core::{
    future::{Future, poll_fn},
    pin::{Pin, pin},
    task::Poll,
};
use std::sync::Arc;

use conky_link::{Connection, Endpoint, Stream, StreamWriter};
use tokio::sync::Notify;

use crate::{
    Current, LABEL,
    pool::{Held, Pool},
};

/// The most connections a cell holds at once. A caller past that waits unaccepted at the link
/// until one closes. Bounding what a cell spends is the meter's layer; this is the stand-in.
pub(crate) const MAX_HELD: usize = 32;

/// What answers the connections made for one further label.
pub(crate) type Answer<C> = Arc<dyn Fn(C) -> Held + Send + Sync>;

/// A cell's life, as work for the caller to drive: as a task, or as the whole of a process. It
/// ends when the cell is stopped. The cell starts no thread and no runtime of its own.
#[must_use = "a cell answers nobody until its life is driven"]
pub struct Life(Held);

impl Life {
    pub(crate) fn new<E: Endpoint>(
        endpoint: Arc<E>,
        stop: Arc<Notify>,
        current: Current,
        labels: Vec<(String, Answer<E::Connection>)>,
    ) -> Self {
        Self(Box::pin(live(endpoint, stop, current, labels)))
    }
}

impl Future for Life {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut core::task::Context<'_>) -> Poll<()> {
        self.0.as_mut().poll(cx)
    }
}

impl core::fmt::Debug for Life {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Life")
    }
}

/// Each admitted connection is answered by a future of its own, and the life polls them together
/// with the accept, in safe code and with no runtime.
async fn live<E: Endpoint>(
    endpoint: Arc<E>,
    stop: Arc<Notify>,
    current: Current,
    labels: Vec<(String, Answer<E::Connection>)>,
) {
    let mut stopped = pin!(stop.notified());
    let mut held = Pool::new();
    loop {
        let mut accept = pin!(endpoint.accept());
        let step = poll_fn(|cx| {
            if stopped.as_mut().poll(cx).is_ready() {
                return Poll::Ready(None);
            }
            held.drive(cx);
            if held.len() < MAX_HELD
                && let Poll::Ready(connection) = accept.as_mut().poll(cx)
            {
                return Poll::Ready(Some(connection));
            }
            Poll::Pending
        })
        .await;
        match step {
            Some(Ok(connection)) => {
                match labels
                    .iter()
                    .find(|(label, _)| label == connection.protocol())
                {
                    Some((_, answer)) => held.push_held(answer(connection)),
                    None => held.push(answer(connection, current.clone())),
                }
            }
            _ => break,
        }
    }
}

/// Answers every stream the asker opens with the description as it is when the stream is
/// answered, and goes on until the asker closes. Nothing is read from a stream.
async fn answer<C: Connection>(connection: C, current: Current) {
    if connection.protocol() != LABEL {
        connection.close().await;
        return;
    }
    while let Ok(stream) = connection.accept_stream().await {
        let (_, mut writer) = stream.split();
        let text = current.description().to_text().into_bytes();
        if writer.write(&text).await.is_err() || writer.finish().await.is_err() {
            break;
        }
    }
}
