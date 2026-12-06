//! A list of futures polled together, in safe code and with no runtime.

use core::{future::Future, pin::Pin, task::Context};

/// What a pool holds: work with nothing to give back.
pub(crate) type Held = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Futures that are polled in turn from one place, so that a life needs no thread and no runtime
/// to answer many things at once. The cell's life holds its connections in one, and a layer above
/// holds the streams of a connection in another.
#[derive(Default)]
pub struct Pool(Vec<Held>);

impl Pool {
    /// An empty pool.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many futures are held.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the pool holds nothing.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Adds work. It is first polled the next time the pool is.
    pub fn push(&mut self, work: impl Future<Output = ()> + Send + 'static) {
        self.0.push(Box::pin(work));
    }

    pub(crate) fn push_held(&mut self, work: Held) {
        self.0.push(work);
    }

    /// Polls each future held once, in the order they were added, and drops those that finished.
    pub fn drive(&mut self, cx: &mut Context<'_>) {
        self.0
            .retain_mut(|work| work.as_mut().poll(cx).is_pending());
    }
}

impl core::fmt::Debug for Pool {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Pool({} held)", self.0.len())
    }
}
