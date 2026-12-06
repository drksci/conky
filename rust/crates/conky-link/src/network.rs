//! The network body, built on iroh: endpoints that reach each other across processes and
//! machines, over QUIC, each proven to the other by its key.
//!
//! With default settings nothing leaves the machine: the endpoint listens on the loopback
//! address only and uses no relay, no address lookup and no port mapping. A relay or another
//! listening address each need a setting the caller gives. In a browser the crate builds, but a
//! direct connection is impossible there and no relay is configured at this layer, so a dial
//! reaches nobody.
//!
//! No type of iroh's crosses the contract. Admission is decided when the handshake completes and
//! the dialler is told by one byte on a stream the acceptor opens, so a refused caller learns it
//! was refused and a listed one is not left waiting.

use core::{fmt, time::Duration};
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::atomic::{AtomicBool, Ordering},
};

use iroh::{
    EndpointAddr, SecretKey, TransportAddr,
    endpoint::{
        AfterHandshakeOutcome, Connection as IrohConnection, ConnectionError, EndpointHooks,
        ReadError, RecvStream, SendStream, Side, TransportErrorCode, WriteError, presets,
    },
    protocol::{AcceptError, ProtocolHandler, Router},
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

/// The code a refusing endpoint closes a connection with.
const REFUSED: u32 = 403;
/// The TLS alert a dialler raises when the certificate it is shown is not one that holds the key
/// it asked for (`unknown_ca`): the endpoint answered, and it is not the one named.
const WRONG_KEY_ALERT: u8 = 48;
/// The TLS alert a peer answers with when it speaks none of the protocols offered.
const NO_PROTOCOL_ALERT: u8 = 120;
/// The one byte an admitting endpoint sends on a stream of its own, before anything else.
const ADMITTED: u8 = 1;

/// Admits or refuses a connection the moment its handshake completes, and tells the dialler.
#[derive(Debug)]
struct Gate(Admission);

impl EndpointHooks for Gate {
    async fn after_handshake<'a>(&'a self, conn: &'a IrohConnection) -> AfterHandshakeOutcome {
        if conn.side() != Side::Server {
            return AfterHandshakeOutcome::Accept;
        }
        let admitted = Identity::from_bytes(*conn.remote_id().as_bytes())
            .is_ok_and(|caller| self.0.admits(&caller));
        if !admitted {
            return AfterHandshakeOutcome::Reject {
                error_code: REFUSED.into(),
                reason: b"refused".to_vec(),
            };
        }
        if let Ok(mut tell) = conn.open_uni().await {
            let _ = tell.write_all(&[ADMITTED]).await;
            let _ = tell.finish();
        }
        AfterHandshakeOutcome::Accept
    }
}

/// Hands each admitted connection of one protocol to whoever is in [`Endpoint::accept`]. The
/// router runs the accepting for the endpoint, so a refused caller is answered at once, without
/// anyone having to be waiting in `accept`.
#[derive(Debug, Clone)]
struct Hand(UnboundedSender<NetworkConnection>);

impl ProtocolHandler for Hand {
    async fn accept(&self, conn: IrohConnection) -> core::result::Result<(), AcceptError> {
        if let Ok(remote) = Identity::from_bytes(*conn.remote_id().as_bytes()) {
            let protocol = String::from_utf8_lossy(conn.alpn()).into_owned();
            let _ = self.0.send(NetworkConnection {
                conn,
                remote,
                protocol,
            });
        }
        Ok(())
    }
}

/// An endpoint of the network body.
pub struct NetworkEndpoint {
    router: Router,
    identity: Identity,
    dialling: Dialling,
    incoming: AsyncMutex<UnboundedReceiver<NetworkConnection>>,
    closed: AtomicBool,
}

impl NetworkEndpoint {
    /// Opens an endpoint from `secret`. It listens where the settings say, and on loopback with a
    /// port the system chooses when they say nothing.
    pub async fn open(secret: &Secret, settings: Settings) -> Result<Self> {
        let listen = settings
            .listen
            .unwrap_or_else(|| SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0));
        let unavailable = |what: &str| Error::Unavailable { what: what.into() };
        let inner = listening(builder(secret, &settings), listen)
            .map_err(|_| unavailable("the address to listen on is not one this body reads"))?
            .bind()
            .await
            .map_err(|_| unavailable("the address to listen on could not be bound"))?;
        let (tx, rx) = unbounded_channel();
        let mut router = Router::builder(inner);
        for label in &settings.protocols {
            router = router.accept(label.as_bytes(), Hand(tx.clone()));
        }
        Ok(Self {
            router: router.spawn(),
            identity: secret.identity(),
            dialling: settings.dialling(),
            incoming: AsyncMutex::new(rx),
            closed: AtomicBool::new(false),
        })
    }

    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }
}

/// The builder every endpoint starts from. The two things a default would add are cleared by
/// name, so that no preset can bring them back: relays and address lookup. Port mapping is a
/// feature of iroh that this crate does not turn on.
fn builder(secret: &Secret, settings: &Settings) -> iroh::endpoint::Builder {
    iroh::Endpoint::builder(presets::Minimal)
        .clear_relay_transports()
        .clear_address_lookup()
        .secret_key(SecretKey::from_bytes(secret.expose()))
        .hooks(Gate(settings.admission()))
}

/// Listens on `listen` and nowhere else.
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
fn listening(
    builder: iroh::endpoint::Builder,
    listen: SocketAddr,
) -> core::result::Result<iroh::endpoint::Builder, iroh::endpoint::InvalidSocketAddr> {
    builder.clear_ip_transports().bind_addr(listen)
}

/// A browser cannot listen on an address; it reaches others only through a relay.
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
fn listening(
    builder: iroh::endpoint::Builder,
    _listen: SocketAddr,
) -> core::result::Result<iroh::endpoint::Builder, core::convert::Infallible> {
    Ok(builder)
}

impl fmt::Debug for NetworkEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetworkEndpoint")
            .field("identity", &self.identity)
            .field("addresses", &self.addresses())
            .finish()
    }
}

impl fmt::Display for NetworkEndpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "network endpoint {}", self.identity)
    }
}

/// The connection error somewhere in the chain behind a failed dial, if there is one.
fn connection_error<'a>(
    error: &'a (dyn core::error::Error + 'static),
) -> Option<&'a ConnectionError> {
    let mut at = Some(error);
    while let Some(e) = at {
        if let Some(found) = e.downcast_ref::<ConnectionError>() {
            return Some(found);
        }
        at = e.source();
    }
    None
}

fn joined(addresses: &[Address]) -> String {
    addresses
        .iter()
        .map(Address::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

fn socket(address: &Address) -> Result<SocketAddr> {
    address.as_str().parse().map_err(|_| Error::BadAddress {
        text: address.as_str().to_owned(),
    })
}

/// How a closed or lost connection reads to a caller.
fn lost(error: &ConnectionError) -> Error {
    match error {
        ConnectionError::ApplicationClosed(_) | ConnectionError::ConnectionClosed(_) => {
            Error::PeerClosed
        }
        ConnectionError::LocallyClosed => Error::Closed,
        _ => Error::LinkLost,
    }
}

fn read_failed(error: &ReadError) -> Error {
    match error {
        ReadError::ConnectionLost(e) => lost(e),
        ReadError::ClosedStream => Error::Closed,
        _ => Error::LinkLost,
    }
}

fn write_failed(error: &WriteError) -> Error {
    match error {
        WriteError::ConnectionLost(e) => lost(e),
        WriteError::ClosedStream => Error::Closed,
        WriteError::Stopped(_) => Error::PeerClosed,
        _ => Error::LinkLost,
    }
}

impl Endpoint for NetworkEndpoint {
    type Connection = NetworkConnection;

    fn identity(&self) -> Identity {
        self.identity
    }

    fn addresses(&self) -> Vec<Address> {
        if self.is_closed() {
            return Vec::new();
        }
        self.router
            .endpoint()
            .addr()
            .ip_addrs()
            .map(|a| Address::from_text(a.to_string()))
            .collect()
    }

    async fn dial(
        &self,
        identity: Identity,
        addresses: &[Address],
        protocol: &str,
        within: Duration,
    ) -> Result<NetworkConnection> {
        if self.is_closed() {
            return Err(Error::Closed);
        }
        self.dialling.check(&identity)?;
        if addresses.is_empty() {
            return Err(Error::NoAddress);
        }
        let sockets = addresses.iter().map(socket).collect::<Result<Vec<_>>>()?;
        let nothing = || Error::NothingAnswered {
            identity,
            addresses: joined(addresses),
        };
        let wanted = iroh::EndpointId::from_bytes(identity.as_bytes()).map_err(|_| nothing())?;
        let target = EndpointAddr::from_parts(wanted, sockets.into_iter().map(TransportAddr::Ip));
        let attempt = async {
            let conn = self
                .router
                .endpoint()
                .connect(target, protocol.as_bytes())
                .await
                .map_err(|e| match connection_error(&e) {
                    Some(ConnectionError::ConnectionClosed(close))
                        if close.error_code == TransportErrorCode::crypto(NO_PROTOCOL_ALERT) =>
                    {
                        Error::ProtocolRefused {
                            label: protocol.to_owned(),
                        }
                    }
                    Some(ConnectionError::TransportError(wrong))
                        if wrong.code == TransportErrorCode::crypto(WRONG_KEY_ALERT) =>
                    {
                        Error::WrongEndpoint {
                            identity,
                            address: joined(addresses),
                        }
                    }
                    Some(ConnectionError::ApplicationClosed(close))
                        if close.error_code == REFUSED.into() =>
                    {
                        Error::Refused { by: identity }
                    }
                    _ => nothing(),
                })?;
            // The acceptor says it admitted this endpoint before anything else happens.
            let mut told = match conn.accept_uni().await {
                Ok(told) => told,
                Err(ConnectionError::ApplicationClosed(close))
                    if close.error_code == REFUSED.into() =>
                {
                    return Err(Error::Refused { by: identity });
                }
                Err(_) => return Err(nothing()),
            };
            let mut byte = [0u8; 1];
            match told.read_exact(&mut byte).await {
                Ok(()) if byte[0] == ADMITTED => Ok(conn),
                _ => Err(Error::Refused { by: identity }),
            }
        };
        let conn = timed(within, attempt)
            .await
            .unwrap_or_else(|| Err(nothing()))?;
        Ok(NetworkConnection {
            conn,
            remote: identity,
            protocol: protocol.to_owned(),
        })
    }

    async fn accept(&self) -> Result<NetworkConnection> {
        if self.is_closed() {
            return Err(Error::Closed);
        }
        self.incoming.lock().await.recv().await.ok_or(Error::Closed)
    }

    async fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        let _ = self.router.shutdown().await;
    }
}

/// Runs `work` for at most `within`. Where the target has no clock the work is run unbounded.
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
async fn timed<T>(within: Duration, work: impl Future<Output = T>) -> Option<T> {
    tokio::time::timeout(within, work).await.ok()
}

#[cfg(all(target_family = "wasm", target_os = "unknown"))]
async fn timed<T>(_within: Duration, work: impl Future<Output = T>) -> Option<T> {
    Some(work.await)
}

/// One end of a connection of the network body.
pub struct NetworkConnection {
    conn: IrohConnection,
    remote: Identity,
    protocol: String,
}

impl fmt::Debug for NetworkConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NetworkConnection")
            .field("remote", &self.remote)
            .field("protocol", &self.protocol)
            .finish()
    }
}

impl Connection for NetworkConnection {
    type Stream = NetworkStream;

    fn remote_identity(&self) -> Identity {
        self.remote
    }

    fn protocol(&self) -> &str {
        &self.protocol
    }

    async fn open_stream(&self) -> Result<NetworkStream> {
        let (send, recv) = self.conn.open_bi().await.map_err(|e| lost(&e))?;
        Ok(NetworkStream::new(send, recv))
    }

    async fn accept_stream(&self) -> Result<NetworkStream> {
        let (send, recv) = self.conn.accept_bi().await.map_err(|e| lost(&e))?;
        Ok(NetworkStream::new(send, recv))
    }

    async fn close(&self) {
        self.conn.close(0u32.into(), b"closed");
    }
}

/// One stream of the network body.
pub struct NetworkStream {
    reader: NetworkReader,
    writer: NetworkWriter,
}

/// The reading half of a stream of the network body.
pub struct NetworkReader(RecvStream);

/// The writing half of a stream of the network body.
pub struct NetworkWriter(SendStream);

impl NetworkStream {
    fn new(send: SendStream, recv: RecvStream) -> Self {
        Self {
            reader: NetworkReader(recv),
            writer: NetworkWriter(send),
        }
    }
}

impl fmt::Debug for NetworkStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkStream")
    }
}

impl fmt::Debug for NetworkReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkReader")
    }
}

impl fmt::Debug for NetworkWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkWriter")
    }
}

impl Stream for NetworkStream {
    type Reader = NetworkReader;
    type Writer = NetworkWriter;

    fn split(self) -> (NetworkReader, NetworkWriter) {
        (self.reader, self.writer)
    }
}

impl StreamReader for NetworkStream {
    async fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        self.reader.read(buf).await
    }
}

impl StreamWriter for NetworkStream {
    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.writer.write(bytes).await
    }

    async fn finish(&mut self) -> Result<()> {
        self.writer.finish().await
    }
}

impl StreamReader for NetworkReader {
    async fn read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        if buf.is_empty() {
            return Ok(Some(0));
        }
        self.0.read(buf).await.map_err(|e| read_failed(&e))
    }
}

impl StreamWriter for NetworkWriter {
    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.0.write_all(bytes).await.map_err(|e| write_failed(&e))
    }

    async fn finish(&mut self) -> Result<()> {
        self.0.finish().map_err(|_| Error::Closed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iroh::Watcher;

    /// Scenario "Default settings", the half that needs iroh's own view of the endpoint: with
    /// default settings it has no address lookup, no relay and a socket on loopback only.
    #[tokio::test]
    async fn default_settings_configure_no_relay_and_no_lookup() {
        if std::net::UdpSocket::bind("127.0.0.1:0").is_err() {
            eprintln!("skipped: loopback cannot be bound here; the network body is not tested");
            return;
        }
        let e = NetworkEndpoint::open(&Secret::from_bytes([1; 32]), Settings::new())
            .await
            .unwrap();
        let inner = e.router.endpoint();
        assert!(inner.address_lookup().unwrap().is_empty());
        assert!(inner.home_relay_status().get().is_empty());
        assert_eq!(inner.addr().relay_urls().count(), 0);
        let bound = inner.bound_sockets();
        assert!(!bound.is_empty());
        assert!(bound.iter().all(|s| s.ip().is_loopback()), "{bound:?}");
        e.close().await;
    }

    /// The same view of an endpoint iroh was told to look up and relay does show them, so the
    /// test above can fail.
    #[tokio::test]
    async fn the_view_shows_a_lookup_when_one_is_set() {
        let with = iroh::Endpoint::builder(presets::N0)
            .bind_addr("127.0.0.1:0")
            .unwrap()
            .bind()
            .await;
        let Ok(with) = with else {
            eprintln!("skipped: loopback cannot be bound here");
            return;
        };
        assert!(!with.address_lookup().unwrap().is_empty());
        with.close().await;
    }
}
