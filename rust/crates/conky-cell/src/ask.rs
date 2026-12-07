//! The one question: describe yourself. Asked over a connection for the label `conky/cell/1`.

use core::{
    future::{Future, poll_fn},
    pin::pin,
    task::Poll,
};

use conky_link::{Connection, Endpoint, StreamReader, StreamWriter};

use crate::{Description, Dial, Error, LABEL, Result, description::LIMIT};

/// Asks the endpoint that `dial` names to describe itself, from any endpoint of the link. The
/// whole ask is raced against `deadline`, a future the caller supplies, so that the cell needs no
/// clock.
///
/// A description is accepted only when it is well formed, no longer than 4096 bytes, and names the
/// identity the link proved for the connection.
pub async fn ask<E: Endpoint>(
    endpoint: &E,
    dial: Dial<'_>,
    deadline: impl Future<Output = ()> + Send,
) -> Result<Description> {
    let mut reached = None;
    let told = race(deadline, async {
        let connection = endpoint
            .dial(dial.identity, dial.addresses, LABEL, dial.within)
            .await?;
        describe(reached.insert(connection)).await
    })
    .await
    .map_err(|e| match e {
        Error::Link(conky_link::Error::Refused { by }) => Error::NotAdmitted { by },
        other => other,
    });
    // Closed whether the answer came or the deadline did, so a cell is not left holding it.
    if let Some(connection) = reached {
        connection.close().await;
    }
    told
}

/// Opens a stream, finishes it without writing, and reads the answer. At most one byte more than
/// the limit is read, so that a description of exactly the limit is told from a longer answer.
async fn describe<C: Connection>(connection: &C) -> Result<Description> {
    let mut stream = connection.open_stream().await?;
    stream.finish().await?;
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
    let reached = connection.remote_identity();
    if description.identity() != reached {
        return Err(Error::NotThatCell {
            reached,
            told: description.identity(),
        });
    }
    Ok(description)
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
