//! A read raced against a time the caller supplies as a future, so no body needs a clock.

use core::{
    future::{Future, poll_fn},
    pin::pin,
    task::Poll,
};

use crate::{Error, Result};

/// Runs `work`; if `deadline` finishes first, the work is dropped and the result is `TimedOut`.
pub(crate) async fn within<T>(
    work: impl Future<Output = Result<T>>,
    deadline: impl Future<Output = ()>,
) -> Result<T> {
    let mut work = pin!(work);
    let mut deadline = pin!(deadline);
    poll_fn(|cx| {
        if let Poll::Ready(done) = work.as_mut().poll(cx) {
            return Poll::Ready(done);
        }
        if deadline.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(Error::TimedOut));
        }
        Poll::Pending
    })
    .await
}
