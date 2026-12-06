//! A message: a body and the hops it took.

use conky_plug::Plug;

/// The most bytes in a message's body. A larger thing is a slot's stream, which is bytes.
pub const MAX_BODY: usize = 1_048_576;

/// The most hops a message crosses. A loop of wires stops at the 16th.
pub const MAX_HOPS: usize = 16;

/// One crossing: the port that faces out the message left by, and the input it reached.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Hop {
    /// The output the message left by.
    pub from: Plug,
    /// The input the message reached.
    pub to: Plug,
}

/// A body of 0 to [`MAX_BODY`] bytes and the hops it took, first first. A message a caller makes
/// has no hops: they are added by the wire that carries it, and a message received keeps the ones
/// it arrived with. The body is carried unchanged and is not checked against a port's type.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Message {
    body: Vec<u8>,
    hops: Vec<Hop>,
}

impl Message {
    /// A message with this body and no hops. A body over the limit is made and refused when it is
    /// sent.
    pub fn new(body: impl Into<Vec<u8>>) -> Self {
        Self {
            body: body.into(),
            hops: Vec::new(),
        }
    }

    pub(crate) fn with_hops(body: Vec<u8>, hops: Vec<Hop>) -> Self {
        Self { body, hops }
    }

    /// The body.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The body, taken.
    pub fn into_body(self) -> Vec<u8> {
        self.body
    }

    /// The hops, first first.
    pub fn hops(&self) -> &[Hop] {
        &self.hops
    }

    pub(crate) fn push_hop(&mut self, hop: Hop) {
        self.hops.push(hop);
    }
}
