//! The memory body: endpoints that reach each other inside one process through a [`Mesh`] the
//! caller makes. It needs no network, no file system and no clock, and it builds on every target.
//!
//! The mesh holds no shortcut a real body could not take: a dial names an identity and an
//! address, the identity must be the one the listening endpoint derived from its secret,
//! admission and protocol labels are checked, and bytes move only through streams.
//!
//! A test can make a link misbehave on purpose through [`MemoryConnection::link`].

use core::{fmt, time::Duration};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};

use tokio::sync::{
    Mutex as AsyncMutex,
    mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};

use crate::{
    Address, Connection, Endpoint, Error, Identity, Result, Secret, Settings, Stream, StreamReader,
    StreamWriter,
    settings::{Admission, Dialling},
};

const SCHEME: &str = "memory:";

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The meeting place of memory endpoints. A value, never a global: two meshes know nothing of
/// each other, and cloning a mesh gives another handle to the same one.
#[derive(Clone, Default)]
pub struct Mesh {
    inner: Arc<Mutex<MeshState>>,
}

#[derive(Default)]
struct MeshState {
    next: u64,
    listeners: HashMap<u64, Arc<Listener>>,
}

impl Mesh {
    /// An empty mesh.
    pub fn new() -> Self {
        Self::default()
    }
}

impl fmt::Debug for Mesh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Mesh({} endpoints)", lock(&self.inner).listeners.len())
    }
}

struct Listener {
    identity: Identity,
    admission: Admission,
    protocols: Vec<String>,
    incoming: Mutex<Option<UnboundedSender<MemoryConnection>>>,
    endpoint: Weak<EndpointState>,
}

struct EndpointState {
    identity: Identity,
    mesh: Mesh,
    key: u64,
    dialling: Dialling,
    closed: Mutex<bool>,
    links: Mutex<Vec<Weak<Link>>>,
}

/// An endpoint of the memory body.
pub struct MemoryEndpoint {
    state: Arc<EndpointState>,
    address: Address,
    incoming: AsyncMutex<UnboundedReceiver<MemoryConnection>>,
}

impl MemoryEndpoint {
    /// Opens an endpoint on `mesh` from `secret`. Its address is its place in the mesh.
    pub fn open(mesh: &Mesh, secret: &Secret, settings: Settings) -> Self {
        let identity = secret.identity();
        let (tx, rx) = unbounded_channel();
        let mut mesh_state = lock(&mesh.inner);
        let key = mesh_state.next;
        mesh_state.next += 1;
        let state = Arc::new(EndpointState {
            identity,
            mesh: mesh.clone(),
            key,
            dialling: settings.dialling(),
            closed: Mutex::new(false),
            links: Mutex::new(Vec::new()),
        });
        let listener = Arc::new(Listener {
            identity,
            admission: settings.admission(),
            protocols: settings.protocols.clone(),
            incoming: Mutex::new(Some(tx)),
            endpoint: Arc::downgrade(&state),
        });
        mesh_state.listeners.insert(key, listener);
        Self {
            state,
            address: Address::from_text(format!("{SCHEME}{key}")),
            incoming: AsyncMutex::new(rx),
        }
    }

    fn is_closed(&self) -> bool {
        *lock(&self.state.closed)
    }
}

impl fmt::Debug for MemoryEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemoryEndpoint")
            .field("identity", &self.state.identity)
            .field("address", &self.address)
            .finish()
    }
}

impl fmt::Display for MemoryEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "memory endpoint {}", self.state.identity)
    }
}

fn parse(address: &Address) -> Result<u64> {
    address
        .as_str()
        .strip_prefix(SCHEME)
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| Error::BadAddress {
            text: address.as_str().to_owned(),
        })
}

impl Endpoint for MemoryEndpoint {
    type Connection = MemoryConnection;

    fn identity(&self) -> Identity {
        self.state.identity
    }

    fn addresses(&self) -> Vec<Address> {
        if self.is_closed() {
            Vec::new()
        } else {
            vec![self.address.clone()]
        }
    }

    async fn dial(
        &self,
        identity: Identity,
        addresses: &[Address],
        protocol: &str,
        _within: Duration,
    ) -> Result<MemoryConnection> {
        if self.is_closed() {
            return Err(Error::Closed);
        }
        self.state.dialling.check(&identity)?;
        if addresses.is_empty() {
            return Err(Error::NoAddress);
        }
        let mut found = None;
        let mut wrong = None;
        for address in addresses {
            let key = parse(address)?;
            match lock(&self.state.mesh.inner).listeners.get(&key) {
                Some(listener) if listener.identity == identity => {
                    found = Some(listener.clone());
                    break;
                }
                Some(_) => wrong = wrong.or_else(|| Some(address.to_string())),
                None => {}
            }
        }
        let Some(listener) = found else {
            return Err(match wrong {
                Some(address) => Error::WrongEndpoint { identity, address },
                None => Error::NothingAnswered {
                    identity,
                    addresses: join(addresses),
                },
            });
        };
        if !listener.protocols.iter().any(|p| p == protocol) {
            return Err(Error::ProtocolRefused {
                label: protocol.to_owned(),
            });
        }
        if !listener.admission.admits(&self.state.identity) {
            return Err(Error::Refused { by: identity });
        }
        let (dialler, acceptor) = connect_pair(self.state.identity, identity, protocol);
        let sent = lock(&listener.incoming)
            .as_ref()
            .is_some_and(|tx| tx.send(acceptor).is_ok());
        if !sent {
            return Err(Error::NothingAnswered {
                identity,
                addresses: join(addresses),
            });
        }
        lock(&self.state.links).push(Arc::downgrade(&dialler.link));
        if let Some(endpoint) = listener.endpoint.upgrade() {
            lock(&endpoint.links).push(Arc::downgrade(&dialler.link));
        }
        Ok(dialler)
    }

    async fn accept(&self) -> Result<MemoryConnection> {
        if self.is_closed() {
            return Err(Error::Closed);
        }
        self.incoming.lock().await.recv().await.ok_or(Error::Closed)
    }

    async fn close(&self) {
        {
            let mut closed = lock(&self.state.closed);
            if *closed {
                return;
            }
            *closed = true;
        }
        if let Some(listener) = lock(&self.state.mesh.inner)
            .listeners
            .remove(&self.state.key)
        {
            lock(&listener.incoming).take();
        }
        let links = std::mem::take(&mut *lock(&self.state.links));
        for link in links.iter().filter_map(Weak::upgrade) {
            link.close_by_endpoint(self.state.identity);
        }
    }
}

fn join(addresses: &[Address]) -> String {
    addresses
        .iter()
        .map(Address::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Dialler,
    Acceptor,
}

enum Status {
    Open,
    Closed(Side),
    Lost,
}

enum Fault {
    None,
    Stall,
    DropAfter(u64),
    CutAfter(u64),
}

enum Message {
    Data(Vec<u8>),
    Finish,
    Abort,
}

type Notice = Option<MemoryStream>;

/// The state that both ends of one memory connection share.
struct Link {
    state: Mutex<LinkState>,
    /// The identities of the dialler and the acceptor, to tell who closed.
    ends: [Identity; 2],
}

struct LinkState {
    status: Status,
    fault: Fault,
    passed: u64,
    held: Vec<(UnboundedSender<Message>, Message)>,
    senders: Vec<UnboundedSender<Message>>,
    notices: [UnboundedSender<Notice>; 2],
}

impl Link {
    fn error_for(&self, me: Side) -> Error {
        match lock(&self.state).status {
            Status::Open => Error::LinkLost,
            Status::Closed(by) if by == me => Error::Closed,
            Status::Closed(_) => Error::PeerClosed,
            Status::Lost => Error::LinkLost,
        }
    }

    fn close(&self, by: Side) {
        let mut state = lock(&self.state);
        if matches!(state.status, Status::Open) {
            state.status = Status::Closed(by);
            state.abort_all();
        }
    }

    fn close_by_endpoint(&self, identity: Identity) {
        let side = if self.ends[0] == identity {
            Side::Dialler
        } else {
            Side::Acceptor
        };
        self.close(side);
    }

    fn deliver(&self, me: Side, tx: &UnboundedSender<Message>, message: Message) -> Result<()> {
        let mut state = lock(&self.state);
        match state.status {
            Status::Open => {}
            Status::Closed(by) if by == me => return Err(Error::Closed),
            Status::Closed(_) => return Err(Error::PeerClosed),
            Status::Lost => return Err(Error::LinkLost),
        }
        match state.fault {
            Fault::None => {
                if let Message::Data(bytes) = &message {
                    state.passed += bytes.len() as u64;
                }
                let _ = tx.send(message);
                Ok(())
            }
            Fault::Stall => {
                state.held.push((tx.clone(), message));
                Ok(())
            }
            Fault::DropAfter(limit) => {
                let room = limit.saturating_sub(state.passed);
                match message {
                    Message::Data(mut bytes) => {
                        bytes.truncate(usize::try_from(room).unwrap_or(usize::MAX));
                        state.passed += bytes.len() as u64;
                        if !bytes.is_empty() {
                            let _ = tx.send(Message::Data(bytes));
                        }
                    }
                    Message::Finish if room > 0 => {
                        let _ = tx.send(Message::Finish);
                    }
                    Message::Finish | Message::Abort => {}
                }
                Ok(())
            }
            Fault::CutAfter(limit) => {
                let room = limit.saturating_sub(state.passed);
                match message {
                    Message::Data(mut bytes) => {
                        let whole = bytes.len() as u64 <= room;
                        bytes.truncate(usize::try_from(room).unwrap_or(usize::MAX));
                        state.passed += bytes.len() as u64;
                        if !bytes.is_empty() {
                            let _ = tx.send(Message::Data(bytes));
                        }
                        if state.passed >= limit {
                            state.cut();
                        }
                        if whole { Ok(()) } else { Err(Error::LinkLost) }
                    }
                    Message::Finish if room > 0 => {
                        let _ = tx.send(Message::Finish);
                        Ok(())
                    }
                    Message::Finish | Message::Abort => {
                        state.cut();
                        Err(Error::LinkLost)
                    }
                }
            }
        }
    }
}

impl LinkState {
    fn abort_all(&mut self) {
        self.held.clear();
        for tx in &self.senders {
            let _ = tx.send(Message::Abort);
        }
        for tx in &self.notices {
            let _ = tx.send(None);
        }
    }

    fn cut(&mut self) {
        if matches!(self.status, Status::Open) {
            self.status = Status::Lost;
            self.abort_all();
        }
    }
}

/// A handle on the link under one connection, for tests that make it misbehave on purpose. A
/// fault is a setting of the memory body and has no counterpart in the contract. Bytes are
/// counted over the whole connection, both ways.
#[derive(Clone)]
pub struct MemoryLink(Arc<Link>);

impl MemoryLink {
    /// Holds every byte written from now on until [`resume`](Self::resume). Readers get nothing.
    pub fn stall(&self) {
        lock(&self.0.state).fault = Fault::Stall;
    }

    /// Delivers what a stall held, in order, and goes on as normal.
    pub fn resume(&self) {
        let mut state = lock(&self.0.state);
        state.fault = Fault::None;
        for (tx, message) in std::mem::take(&mut state.held) {
            if let Message::Data(bytes) = &message {
                state.passed += bytes.len() as u64;
            }
            let _ = tx.send(message);
        }
    }

    /// Lets `bytes` more bytes through, then loses everything after them without a word: not
    /// even the end of a stream arrives, so a reader sees silence.
    pub fn drop_after(&self, bytes: u64) {
        let mut state = lock(&self.0.state);
        state.fault = Fault::DropAfter(state.passed + bytes);
    }

    /// Lets `bytes` more bytes through, then cuts the link: readers get an error that says the
    /// link was lost.
    pub fn cut_after(&self, bytes: u64) {
        let mut state = lock(&self.0.state);
        let limit = state.passed + bytes;
        state.fault = Fault::CutAfter(limit);
        if bytes == 0 {
            state.cut();
        }
    }

    /// Cuts the link now.
    pub fn cut(&self) {
        lock(&self.0.state).cut();
    }
}

fn connect_pair(
    dialler: Identity,
    acceptor: Identity,
    protocol: &str,
) -> (MemoryConnection, MemoryConnection) {
    let (to_dialler, from_acceptor) = unbounded_channel();
    let (to_acceptor, from_dialler) = unbounded_channel();
    let link = Arc::new(Link {
        state: Mutex::new(LinkState {
            status: Status::Open,
            fault: Fault::None,
            passed: 0,
            held: Vec::new(),
            senders: Vec::new(),
            notices: [to_dialler.clone(), to_acceptor.clone()],
        }),
        ends: [dialler, acceptor],
    });
    let end = |side, remote, notices_in, peer_notices| MemoryConnection {
        link: link.clone(),
        side,
        remote,
        protocol: protocol.to_owned(),
        notices_in: AsyncMutex::new(notices_in),
        peer_notices,
    };
    (
        end(Side::Dialler, acceptor, from_acceptor, to_acceptor),
        end(Side::Acceptor, dialler, from_dialler, to_dialler),
    )
}

/// One end of a connection of the memory body.
pub struct MemoryConnection {
    link: Arc<Link>,
    side: Side,
    remote: Identity,
    protocol: String,
    notices_in: AsyncMutex<UnboundedReceiver<Notice>>,
    peer_notices: UnboundedSender<Notice>,
}

impl MemoryConnection {
    /// The handle that makes this connection's link misbehave, for tests.
    pub fn link(&self) -> MemoryLink {
        MemoryLink(self.link.clone())
    }
}

impl fmt::Debug for MemoryConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemoryConnection")
            .field("remote", &self.remote)
            .field("protocol", &self.protocol)
            .finish()
    }
}

impl Connection for MemoryConnection {
    type Stream = MemoryStream;

    fn remote_identity(&self) -> Identity {
        self.remote
    }

    fn protocol(&self) -> &str {
        &self.protocol
    }

    async fn open_stream(&self) -> Result<MemoryStream> {
        let (mine, theirs) = {
            let mut state = lock(&self.link.state);
            match state.status {
                Status::Open => {}
                _ => {
                    drop(state);
                    return Err(self.link.error_for(self.side));
                }
            }
            let (to_peer, from_me) = unbounded_channel();
            let (to_me, from_peer) = unbounded_channel();
            state.senders.retain(|tx| !tx.is_closed());
            state.senders.push(to_peer.clone());
            state.senders.push(to_me.clone());
            let make = |side, tx, rx| MemoryStream::new(self.link.clone(), side, tx, rx);
            (
                make(self.side, to_peer, from_peer),
                make(
                    if self.side == Side::Dialler {
                        Side::Acceptor
                    } else {
                        Side::Dialler
                    },
                    to_me,
                    from_me,
                ),
            )
        };
        self.peer_notices
            .send(Some(theirs))
            .map_err(|_| Error::PeerClosed)?;
        Ok(mine)
    }

    async fn accept_stream(&self) -> Result<MemoryStream> {
        match self.notices_in.lock().await.recv().await {
            Some(Some(stream)) => Ok(stream),
            Some(None) | None => Err(self.link.error_for(self.side)),
        }
    }

    async fn close(&self) {
        self.link.close(self.side);
    }
}

/// One stream of the memory body: two channels of bytes, one each way.
pub struct MemoryStream {
    reader: MemoryReader,
    writer: MemoryWriter,
}

/// The reading half of a stream of the memory body.
pub struct MemoryReader {
    link: Arc<Link>,
    side: Side,
    rx: UnboundedReceiver<Message>,
    pending: Vec<u8>,
    taken: usize,
    ended: bool,
    broken: bool,
}

/// The writing half of a stream of the memory body.
pub struct MemoryWriter {
    link: Arc<Link>,
    side: Side,
    tx: UnboundedSender<Message>,
    finished: bool,
}

impl MemoryStream {
    fn new(
        link: Arc<Link>,
        side: Side,
        tx: UnboundedSender<Message>,
        rx: UnboundedReceiver<Message>,
    ) -> Self {
        Self {
            reader: MemoryReader {
                link: link.clone(),
                side,
                rx,
                pending: Vec::new(),
                taken: 0,
                ended: false,
                broken: false,
            },
            writer: MemoryWriter {
                link,
                side,
                tx,
                finished: false,
            },
        }
    }
}

impl fmt::Debug for MemoryStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MemoryStream")
    }
}

impl fmt::Debug for MemoryReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MemoryReader")
    }
}

impl fmt::Debug for MemoryWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MemoryWriter")
    }
}

impl Stream for MemoryStream {
    type Reader = MemoryReader;
    type Writer = MemoryWriter;

    fn split(self) -> (MemoryReader, MemoryWriter) {
        (self.reader, self.writer)
    }
}

impl StreamReader for MemoryStream {
    async fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        self.reader.read(buf).await
    }
}

impl StreamWriter for MemoryStream {
    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.writer.write(bytes).await
    }

    async fn finish(&mut self) -> Result<()> {
        self.writer.finish().await
    }
}

impl StreamWriter for MemoryWriter {
    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        if self.finished {
            return Err(Error::Closed);
        }
        if bytes.is_empty() {
            return Ok(());
        }
        self.link
            .deliver(self.side, &self.tx, Message::Data(bytes.to_vec()))
    }

    async fn finish(&mut self) -> Result<()> {
        if self.finished {
            return Ok(());
        }
        self.link.deliver(self.side, &self.tx, Message::Finish)?;
        self.finished = true;
        Ok(())
    }
}

impl StreamReader for MemoryReader {
    async fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        if buf.is_empty() {
            return Ok(Some(0));
        }
        loop {
            if self.taken < self.pending.len() {
                let n = buf.len().min(self.pending.len() - self.taken);
                buf[..n].copy_from_slice(&self.pending[self.taken..self.taken + n]);
                self.taken += n;
                return Ok(Some(n));
            }
            if self.ended {
                return Ok(None);
            }
            if self.broken {
                return Err(self.link.error_for(self.side));
            }
            match self.rx.recv().await {
                Some(Message::Data(bytes)) => {
                    self.pending = bytes;
                    self.taken = 0;
                }
                Some(Message::Finish) => self.ended = true,
                Some(Message::Abort) | None => self.broken = true,
            }
        }
    }
}
