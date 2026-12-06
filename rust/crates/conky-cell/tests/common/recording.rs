//! A body of the tests only: it wraps another and keeps every byte written to any stream and the
//! number of bytes read. It stands in for nothing; it only watches.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use conky_link::{
    Address, Connection, Endpoint, Identity, Result, Stream, StreamReader, StreamWriter,
};

/// What the wrappers saw. Clones share it.
#[derive(Clone, Default, Debug)]
pub struct Tape {
    written: Arc<Mutex<Vec<u8>>>,
    read: Arc<AtomicUsize>,
}

impl Tape {
    pub fn written(&self) -> Vec<u8> {
        self.written.lock().unwrap().clone()
    }

    pub fn read(&self) -> usize {
        self.read.load(Ordering::SeqCst)
    }
}

#[derive(Debug)]
pub struct Recording<E> {
    pub inner: E,
    pub tape: Tape,
}

#[derive(Debug)]
pub struct RecordedConnection<C> {
    inner: C,
    tape: Tape,
}

#[derive(Debug)]
pub struct RecordedStream<S> {
    inner: S,
    tape: Tape,
}

#[derive(Debug)]
pub struct RecordedReader<R> {
    inner: R,
    tape: Tape,
}

#[derive(Debug)]
pub struct RecordedWriter<W> {
    inner: W,
    tape: Tape,
}

impl<E: Endpoint> Endpoint for Recording<E> {
    type Connection = RecordedConnection<E::Connection>;

    fn identity(&self) -> Identity {
        self.inner.identity()
    }

    fn addresses(&self) -> Vec<Address> {
        self.inner.addresses()
    }

    async fn dial(
        &self,
        identity: Identity,
        addresses: &[Address],
        protocol: &str,
        within: core::time::Duration,
    ) -> Result<Self::Connection> {
        let inner = self
            .inner
            .dial(identity, addresses, protocol, within)
            .await?;
        Ok(RecordedConnection {
            inner,
            tape: self.tape.clone(),
        })
    }

    async fn accept(&self) -> Result<Self::Connection> {
        let inner = self.inner.accept().await?;
        Ok(RecordedConnection {
            inner,
            tape: self.tape.clone(),
        })
    }

    async fn close(&self) {
        self.inner.close().await;
    }
}

impl<C: Connection> Connection for RecordedConnection<C> {
    type Stream = RecordedStream<C::Stream>;

    fn remote_identity(&self) -> Identity {
        self.inner.remote_identity()
    }

    fn protocol(&self) -> &str {
        self.inner.protocol()
    }

    async fn open_stream(&self) -> Result<Self::Stream> {
        Ok(RecordedStream {
            inner: self.inner.open_stream().await?,
            tape: self.tape.clone(),
        })
    }

    async fn accept_stream(&self) -> Result<Self::Stream> {
        Ok(RecordedStream {
            inner: self.inner.accept_stream().await?,
            tape: self.tape.clone(),
        })
    }

    async fn close(&self) {
        self.inner.close().await;
    }
}

impl Tape {
    fn saw_read(&self, got: &Result<Option<usize>>) {
        if let Ok(Some(n)) = got {
            self.read.fetch_add(*n, Ordering::SeqCst);
        }
    }

    fn saw_written(&self, bytes: &[u8]) {
        self.written.lock().unwrap().extend_from_slice(bytes);
    }
}

impl<S: Stream> StreamReader for RecordedStream<S> {
    async fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        let got = self.inner.read(buf).await;
        self.tape.saw_read(&got);
        got
    }
}

impl<S: Stream> StreamWriter for RecordedStream<S> {
    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.tape.saw_written(bytes);
        self.inner.write(bytes).await
    }

    async fn finish(&mut self) -> Result<()> {
        self.inner.finish().await
    }
}

impl<S: Stream> Stream for RecordedStream<S> {
    type Reader = RecordedReader<S::Reader>;
    type Writer = RecordedWriter<S::Writer>;

    fn split(self) -> (Self::Reader, Self::Writer) {
        let (reader, writer) = self.inner.split();
        (
            RecordedReader {
                inner: reader,
                tape: self.tape.clone(),
            },
            RecordedWriter {
                inner: writer,
                tape: self.tape,
            },
        )
    }
}

impl<R: StreamReader> StreamReader for RecordedReader<R> {
    async fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        let got = self.inner.read(buf).await;
        self.tape.saw_read(&got);
        got
    }
}

impl<W: StreamWriter> StreamWriter for RecordedWriter<W> {
    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.tape.saw_written(bytes);
        self.inner.write(bytes).await
    }

    async fn finish(&mut self) -> Result<()> {
        self.inner.finish().await
    }
}
