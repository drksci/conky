//! Shared by the test files: the two bodies, a scratch folder, a recording answerer, and the
//! suite. Each suite function is a scenario of `specs/port/spec.md`, written once over the link's
//! `Endpoint` and run against the memory body and the network body, each from its own test file.
//! The name of a test is the name of its scenario.
#![allow(dead_code, async_fn_in_trait)]

mod suite;

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use conky_cell::{Cell, Dial, MemoryHome};
use conky_link::{
    Address, Endpoint, Identity, Secret, Settings, Stream, StreamReader, StreamWriter,
    memory::{MemoryEndpoint, Mesh},
};
use conky_port::{Answerers, Board, Incoming, Kind, Port};

#[allow(unused_imports)]
pub use suite::*;

pub fn secret(seed: u8) -> [u8; 32] {
    [seed; 32]
}

pub fn id(seed: u8) -> Identity {
    Secret::from_bytes(secret(seed)).identity()
}

/// A deadline that a working test never reaches.
pub async fn patience() {
    tokio::time::sleep(Duration::from_secs(10)).await;
}

/// A deadline for something that is meant to be missed.
pub async fn impatience() {
    tokio::time::sleep(Duration::from_millis(300)).await;
}

pub const DIAL: Duration = Duration::from_secs(5);

/// A dial of an identity at addresses, taking the time `DIAL` allows.
pub fn dial(identity: Identity, addresses: &[Address]) -> Dial<'_> {
    dial_within(identity, addresses, DIAL)
}

/// A dial of an identity at addresses, taking the time given.
pub fn dial_within(identity: Identity, addresses: &[Address], within: Duration) -> Dial<'_> {
    Dial {
        identity,
        addresses,
        within,
    }
}

/// What differs between the bodies: how an endpoint is opened.
pub trait Body: Sync {
    type E: Endpoint;
    async fn open(&self, secret: &Secret, settings: Settings) -> conky_link::Result<Self::E>;
}

/// The memory body, each test on a mesh of its own.
pub struct Memory(pub Mesh);

impl Memory {
    pub fn new() -> Self {
        Self(Mesh::new())
    }
}

impl Body for Memory {
    type E = MemoryEndpoint;
    async fn open(
        &self,
        secret: &Secret,
        settings: Settings,
    ) -> conky_link::Result<MemoryEndpoint> {
        Ok(MemoryEndpoint::open(&self.0, secret, settings))
    }
}

/// The network body on loopback.
pub struct Network;

impl Body for Network {
    type E = conky_link::network::NetworkEndpoint;
    async fn open(&self, secret: &Secret, settings: Settings) -> conky_link::Result<Self::E> {
        Self::E::open(secret, settings).await
    }
}

/// Where loopback cannot be bound, the network body's tests say so and stop.
pub fn loopback() -> bool {
    match std::net::UdpSocket::bind("127.0.0.1:0") {
        Ok(_) => true,
        Err(e) => {
            eprintln!(
                "skipped: loopback cannot be bound here ({e}); the network body is not tested"
            );
            false
        }
    }
}

/// A folder of the test's own under the system's temporary folder, removed when dropped.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("conky-port-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub async fn plain<B: Body>(body: &B, seed: u8, settings: Settings) -> B::E {
    body.open(&Secret::from_bytes(secret(seed)), settings)
        .await
        .unwrap()
}

pub fn admitting(seeds: &[u8]) -> Settings {
    seeds
        .iter()
        .fold(Settings::new(), |settings, seed| settings.admit(id(*seed)))
}

pub fn port(name: &str, kind: Kind, type_label: &str) -> Port {
    Port::new(name, kind, type_label).unwrap()
}

/// `greet` and `ask` take text in, `news` gives text out, `picture` gives an image out and
/// `clock` is a slot.
pub fn board() -> Board {
    Board::new([
        port("news", Kind::Out, "text/plain"),
        port("greet", Kind::In, "text/plain"),
        port("clock", Kind::Slot, "conky/instant/1"),
        port("ask", Kind::In, "text/plain"),
        port("picture", Kind::Out, "image/png"),
    ])
    .unwrap()
}

/// What an answerer saw: the port, the opener, and what it read to the end or why it could not.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub port: String,
    pub opener: Identity,
    pub read: Result<Vec<u8>, conky_link::Error>,
}

pub type Log = Arc<Mutex<Vec<Seen>>>;

/// Reads the stream to its end, writes `reply` and finishes.
async fn record<S: Stream>(incoming: Incoming<S>, log: Log, reply: &'static [u8]) {
    let Incoming {
        stream,
        port,
        opener,
    } = incoming;
    let (mut reader, mut writer) = stream.split();
    let read = reader.read_to_end().await;
    log.lock().unwrap().push(Seen { port, opener, read });
    let _ = writer.write(reply).await;
    let _ = writer.finish().await;
}

/// Answerers for these inputs, each of which records what it saw in `log` and replies `reply`.
pub fn answering<B: Body>(ports: &[&str], log: &Log, reply: &'static [u8]) -> Answerers<B::E> {
    ports.iter().fold(Answerers::new(), |answerers, name| {
        let log = log.clone();
        answerers.at(*name, move |incoming| record(incoming, log.clone(), reply))
    })
}

/// A cell with the test board, made in a memory home, not started.
pub fn made<B: Body>(seed: u8, name: &str) -> Arc<Cell<B::E>> {
    Arc::new(conky_port::make(MemoryHome::new(), name, secret(seed), &board(), "").unwrap())
}

/// Writes the cell's own `admit` field, which lets the seeds ask it to describe itself.
pub fn admit_asking<E: Endpoint>(cell: &Cell<E>, seeds: &[u8]) {
    let identities: Vec<Identity> = seeds.iter().map(|seed| id(*seed)).collect();
    let line = format!(
        "admit: {}\n",
        conky_cell::frontmatter::write_value(&conky_cell::write_identities(&identities))
    );
    cell.rewrite(|now| Ok(now.with_field("admit", &line)?.to_text()))
        .unwrap();
}

/// Writes `admit` on every `in` and `wall` entry of the cell, listing the seeds. No seeds
/// leaves the entries as they are, admitting nobody.
pub fn admit_ports<E: Endpoint>(cell: &Cell<E>, seeds: &[u8]) {
    if seeds.is_empty() {
        return;
    }
    let identities: Vec<Identity> = seeds.iter().map(|seed| id(*seed)).collect();
    let board = Board::of(&cell.description()).unwrap();
    for port in board
        .ports()
        .iter()
        .filter(|p| matches!(p.kind(), Kind::In | Kind::Wall))
    {
        conky_port::admit(cell, port.name(), &identities).unwrap();
    }
}

/// Starts a cell with its board, the entries of its inputs admitting the seeds, and drives its
/// life as a task.
pub async fn serving<B: Body>(
    body: &B,
    cell: &Cell<B::E>,
    admit: &[u8],
    answerers: Answerers<B::E>,
) -> tokio::task::JoinHandle<()> {
    admit_ports(cell, admit);
    let life = conky_port::start(
        cell,
        Settings::new(),
        async |secret: &Secret, settings: Settings| body.open(secret, settings).await,
        answerers,
    )
    .await
    .unwrap();
    tokio::spawn(life)
}

/// The test board's cell, serving `greet` and `ask` with a recording answerer.
pub async fn greeter<B: Body>(
    body: &B,
    seed: u8,
    admit: &[u8],
    log: &Log,
) -> (Arc<Cell<B::E>>, tokio::task::JoinHandle<()>) {
    let cell = made::<B>(seed, "ada");
    let life = serving(
        body,
        &cell,
        admit,
        answering::<B>(&["greet", "ask"], log, b"hi"),
    )
    .await;
    (cell, life)
}

/// The text of a board, one line for each port.
pub fn listing(board: &Board) -> Vec<String> {
    board.listing()
}
