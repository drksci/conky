//! The link: bytes between endpoints that are each named by a key and each proven to the other.
//!
//! This is the lowest layer of the runtime. It carries bytes and knows nothing of cells, records
//! or pages. One contract, two traits ([`Endpoint`] and [`Connection`] with its [`Stream`]), has
//! two bodies: the [`memory`] body connects endpoints inside one process and needs nothing, and
//! the network body (feature `iroh`) connects them across machines. One suite of tests runs
//! against both.
//!
//! A stream is announced to the other end by the first thing written to it, or by finishing it.
//! The network body cannot announce it sooner; the memory body behaves the same way in the suite.

#![allow(async_fn_in_trait)]

mod deadline;
mod error;
mod identity;
pub mod memory;
#[cfg(feature = "iroh")]
pub mod network;
mod settings;

use core::{future::Future, time::Duration};

pub use error::{Error, Result};
pub use identity::{Identity, Secret};
pub use settings::Settings;

/// Where an endpoint can be dialled, as plain text that can be passed to another process.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Address(String);

impl Address {
    /// An address from its text form.
    pub fn from_text(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The text form.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for Address {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A place that listens and dials. Its identity is the public key of the secret it was opened
/// with, and nothing of the secret appears in any output.
pub trait Endpoint: core::fmt::Debug {
    /// The connections this endpoint makes and accepts.
    type Connection: Connection;

    /// Who this endpoint is.
    fn identity(&self) -> Identity;

    /// Where this endpoint can be dialled: what another endpoint needs besides the identity.
    fn addresses(&self) -> Vec<Address>;

    /// Dials the endpoint that holds the secret of `identity`, at one of `addresses`, for the
    /// protocol `protocol`, and gives up when `within` has passed. The memory body connects at
    /// once and needs no clock, so it does not use `within`.
    async fn dial(
        &self,
        identity: Identity,
        addresses: &[Address],
        protocol: &str,
        within: Duration,
    ) -> Result<Self::Connection>;

    /// Waits for the next admitted connection. The identity of the caller is proven before it is
    /// returned. After [`close`](Self::close) it is an error.
    async fn accept(&self) -> Result<Self::Connection>;

    /// Closes the endpoint: its connections end, each other end sees it, and nothing listens.
    async fn close(&self);
}

/// A proven connection between two endpoints, for one protocol.
pub trait Connection: core::fmt::Debug {
    /// The streams this connection carries.
    type Stream: Stream;

    /// The proven identity of the other end.
    fn remote_identity(&self) -> Identity;

    /// The protocol label this connection was made for.
    fn protocol(&self) -> &str;

    /// Opens a stream that carries bytes both ways.
    async fn open_stream(&self) -> Result<Self::Stream>;

    /// Waits for a stream the other end opened.
    async fn accept_stream(&self) -> Result<Self::Stream>;

    /// Closes the connection. The other end sees it.
    async fn close(&self);
}

/// Bytes both ways, in order and unchanged.
pub trait Stream: core::fmt::Debug {
    /// Writes every byte of `bytes`.
    async fn write(&mut self, bytes: &[u8]) -> Result<()>;

    /// Finishes the writing side: the other end reads the end of the bytes after every byte
    /// written.
    async fn finish(&mut self) -> Result<()>;

    /// Reads some bytes into `buf`, which must not be empty. `None` is the end of the stream,
    /// given only when the writer finished it; any other end is an error.
    async fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>>;

    /// Like [`read`](Self::read), but fails with [`Error::TimedOut`] when `deadline` finishes
    /// first. The caller supplies the time, so no body needs a clock.
    async fn read_within(
        &mut self,
        buf: &mut [u8],
        deadline: impl Future<Output = ()>,
    ) -> Result<Option<usize>> {
        deadline::within(self.read(buf), deadline).await
    }

    /// Reads until the end of the stream.
    async fn read_to_end(&mut self) -> Result<Vec<u8>> {
        let mut all = Vec::new();
        let mut buf = vec![0u8; 16 * 1024];
        while let Some(n) = self.read(&mut buf).await? {
            all.extend_from_slice(&buf[..n]);
        }
        Ok(all)
    }
}
