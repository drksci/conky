//! The link: bytes between endpoints that are each named by a key and each proven to the other.
//!
//! This is the lowest layer of the runtime. It carries bytes and knows nothing of cells, records
//! or pages. One contract, two traits ([`Endpoint`] and [`Connection`] with its [`Stream`]), has
//! two bodies: the [`memory`] body connects endpoints inside one process and needs nothing, and
//! the network body (feature `iroh`) connects them across machines. One suite of tests runs
//! against both.
//!
//! Every future a trait method returns is `Send`, and every value of the traits is `Send` and
//! `'static`, so code that is generic over a body can spawn its work on a multi-thread runtime.
//! A stream splits into an owned reading half and an owned writing half that work at once.
//!
//! A stream is announced to the other end by the first thing written to it, or by finishing it.
//! The network body cannot announce it sooner; the memory body behaves the same way in the suite.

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
pub trait Endpoint: core::fmt::Debug + Send + Sync + 'static {
    /// The connections this endpoint makes and accepts.
    type Connection: Connection;

    /// Who this endpoint is.
    fn identity(&self) -> Identity;

    /// Where this endpoint can be dialled: what another endpoint needs besides the identity.
    fn addresses(&self) -> Vec<Address>;

    /// Dials the endpoint that holds the secret of `identity`, at one of `addresses`, for the
    /// protocol `protocol`, and gives up when `within` has passed. The memory body connects at
    /// once and needs no clock, so it does not use `within`.
    fn dial(
        &self,
        identity: Identity,
        addresses: &[Address],
        protocol: &str,
        within: Duration,
    ) -> impl Future<Output = Result<Self::Connection>> + Send;

    /// Waits for the next admitted connection. The identity of the caller is proven before it is
    /// returned. After [`close`](Self::close) it is an error.
    fn accept(&self) -> impl Future<Output = Result<Self::Connection>> + Send;

    /// Closes the endpoint: its connections end, each other end sees it, and nothing listens.
    fn close(&self) -> impl Future<Output = ()> + Send;
}

/// A proven connection between two endpoints, for one protocol.
pub trait Connection: core::fmt::Debug + Send + Sync + 'static {
    /// The streams this connection carries.
    type Stream: Stream;

    /// The proven identity of the other end.
    fn remote_identity(&self) -> Identity;

    /// The protocol label this connection was made for.
    fn protocol(&self) -> &str;

    /// Opens a stream that carries bytes both ways.
    fn open_stream(&self) -> impl Future<Output = Result<Self::Stream>> + Send;

    /// Waits for a stream the other end opened.
    fn accept_stream(&self) -> impl Future<Output = Result<Self::Stream>> + Send;

    /// Closes the connection. The other end sees it.
    fn close(&self) -> impl Future<Output = ()> + Send;
}

/// The reading side of a stream.
pub trait StreamReader: core::fmt::Debug + Send + 'static {
    /// Reads some bytes into `buf`, which must not be empty. `None` is the end of the stream,
    /// given only when the writer finished it; any other end is an error.
    fn read(&mut self, buf: &mut [u8]) -> impl Future<Output = Result<Option<usize>>> + Send;

    /// Like [`read`](Self::read), but fails with [`Error::TimedOut`] when `deadline` finishes
    /// first. The caller supplies the time, so no body needs a clock.
    fn read_within(
        &mut self,
        buf: &mut [u8],
        deadline: impl Future<Output = ()> + Send,
    ) -> impl Future<Output = Result<Option<usize>>> + Send {
        deadline::within(self.read(buf), deadline)
    }

    /// Reads until the end of the stream.
    fn read_to_end(&mut self) -> impl Future<Output = Result<Vec<u8>>> + Send {
        async {
            let mut all = Vec::new();
            let mut buf = vec![0u8; 16 * 1024];
            while let Some(n) = self.read(&mut buf).await? {
                all.extend_from_slice(&buf[..n]);
            }
            Ok(all)
        }
    }
}

/// The writing side of a stream.
pub trait StreamWriter: core::fmt::Debug + Send + 'static {
    /// Writes every byte of `bytes`.
    fn write(&mut self, bytes: &[u8]) -> impl Future<Output = Result<()>> + Send;

    /// Finishes the writing side: the other end reads the end of the bytes after every byte
    /// written.
    fn finish(&mut self) -> impl Future<Output = Result<()>> + Send;
}

/// Bytes both ways, in order and unchanged. A stream reads and writes through `&mut self`; to
/// read in one task while another writes, [`split`](Self::split) it.
pub trait Stream: StreamReader + StreamWriter {
    /// The reading half.
    type Reader: StreamReader;

    /// The writing half.
    type Writer: StreamWriter;

    /// Splits the stream into an owned reading half and an owned writing half. Each can be moved
    /// to its own task and used at the same time as the other. Finishing the writing half
    /// finishes the stream's writing side, exactly as finishing the whole stream does.
    fn split(self) -> (Self::Reader, Self::Writer);
}
