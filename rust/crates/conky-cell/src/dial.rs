//! Whom to dial and how long a dial may take, as one value.

use core::time::Duration;

use conky_link::{Address, Identity};

/// A dial: the identity of the endpoint to reach, the addresses to try, and the time a dial may
/// take. It is used by [`ask`](crate::ask()), [`Cell::ask`](crate::Cell::ask) and
/// [`Cell::dial`](crate::Cell::dial), and by the layers above them.
#[derive(Clone, Copy, Debug)]
pub struct Dial<'a> {
    /// The identity of the endpoint that holds the secret dialled.
    pub identity: Identity,
    /// The addresses to try.
    pub addresses: &'a [Address],
    /// The time a dial may take.
    pub within: Duration,
}
