//! Shared by the test files: the two bodies, answerers that record, and the cells the scenarios
//! use. Each suite function is a scenario of `specs/wire/spec.md`, written once over the link's
//! `Endpoint` and run on the memory body and on the network body. The name of a test is the name
//! of its scenario.
#![allow(dead_code, async_fn_in_trait)]

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use conky_cell::{Cell, Dial, MemoryHome};
use conky_link::{
    Address, Connection, Endpoint, Identity, Secret, Settings as LinkSettings, Stream,
    StreamReader, StreamWriter,
    memory::{MemoryEndpoint, Mesh},
};
use conky_plug::{Plug, Settings};
use conky_port::{Answerers, Board, Incoming, Kind, Opened, Port};
use conky_wire::{Error, Message, Receiver, Sender, Wired};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

mod suite;

#[allow(unused_imports)]
pub use suite::*;

pub const TEXT: &str = "text/plain";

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

/// What differs between the bodies: how an endpoint is opened.
pub trait Body: Sync {
    type E: Endpoint;
    async fn open(&self, secret: &Secret, settings: LinkSettings) -> conky_link::Result<Self::E>;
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
        settings: LinkSettings,
    ) -> conky_link::Result<MemoryEndpoint> {
        Ok(MemoryEndpoint::open(&self.0, secret, settings))
    }
}

/// The network body on loopback.
pub struct Network;

impl Body for Network {
    type E = conky_link::network::NetworkEndpoint;
    async fn open(&self, secret: &Secret, settings: LinkSettings) -> conky_link::Result<Self::E> {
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

pub async fn plain<B: Body>(body: &B, seed: u8, settings: LinkSettings) -> B::E {
    body.open(&Secret::from_bytes(secret(seed)), settings)
        .await
        .unwrap()
}

pub fn admitting(seeds: &[u8]) -> LinkSettings {
    seeds.iter().fold(LinkSettings::new(), |settings, seed| {
        settings.admit(id(*seed))
    })
}

pub fn port(name: &str, kind: Kind, type_label: &str) -> Port {
    Port::new(name, kind, type_label).unwrap()
}

pub fn board(ports: &[(&str, Kind, &str)]) -> Board {
    Board::new(ports.iter().map(|(n, k, t)| port(n, *k, t))).unwrap()
}

/// A cell with this board, made in a memory home, not started.
pub fn made<B: Body>(seed: u8, name: &str, board: &Board) -> Arc<Cell<B::E>> {
    made_in::<B>(MemoryHome::new(), seed, name, board)
}

/// The same, in a home the test keeps a handle to.
pub fn made_in<B: Body>(home: MemoryHome, seed: u8, name: &str, board: &Board) -> Arc<Cell<B::E>> {
    Arc::new(conky_port::make(home, name, secret(seed), board, "").unwrap())
}

/// A cell with one output `news` of text.
pub fn source<B: Body>(seed: u8, name: &str) -> Arc<Cell<B::E>> {
    made::<B>(seed, name, &board(&[("news", Kind::Out, TEXT)]))
}

/// A cell with one input `take` of text.
pub fn taker<B: Body>(seed: u8, name: &str) -> Arc<Cell<B::E>> {
    made::<B>(seed, name, &board(&[("take", Kind::In, TEXT)]))
}

/// A cell with an input `take` and an output `news`, both of text.
pub fn middle<B: Body>(seed: u8, name: &str) -> Arc<Cell<B::E>> {
    made::<B>(
        seed,
        name,
        &board(&[("take", Kind::In, TEXT), ("news", Kind::Out, TEXT)]),
    )
}

pub fn plug_to(seed: u8, port: &str) -> Plug {
    Plug::new(id(seed), port).unwrap()
}

/// What an answerer saw: the port, the opener, and what it read to the end.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub port: String,
    pub opener: Identity,
    pub read: Result<Vec<u8>, conky_link::Error>,
}

pub type Log = Arc<Mutex<Vec<Seen>>>;

/// Reads the stream to its end, records it, writes `reply` and finishes.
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

/// An answerer for `port` that does not take its stream as a wire: it records what it saw in
/// `log`, as bytes, and gives `reply` to the end.
pub fn replying<B: Body>(port: &str, log: &Log, reply: &'static [u8]) -> Answerers<B::E> {
    let log = log.clone();
    Answerers::new().at(port, move |incoming| record(incoming, log.clone(), reply))
}

/// Starts a cell with its board, the entries of its inputs admitting the seeds, and drives its
/// life as a task.
pub async fn serving<B: Body>(
    body: &B,
    cell: &Cell<B::E>,
    admit: &[u8],
    answerers: Answerers<B::E>,
) -> tokio::task::JoinHandle<()> {
    let identities: Vec<Identity> = admit.iter().map(|seed| id(*seed)).collect();
    serving_admitting(body, cell, &identities, answerers).await
}

/// The same, with the identities that may open the inputs given.
pub async fn serving_admitting<B: Body>(
    body: &B,
    cell: &Cell<B::E>,
    admit: &[Identity],
    answerers: Answerers<B::E>,
) -> tokio::task::JoinHandle<()> {
    if !admit.is_empty() {
        let board = Board::of(&cell.description()).unwrap();
        for port in board
            .ports()
            .iter()
            .filter(|p| matches!(p.kind(), Kind::In | Kind::Wall))
        {
            conky_port::admit(cell, port.name(), admit).unwrap();
        }
    }
    let life = conky_port::start(
        cell,
        LinkSettings::new(),
        async |secret: &Secret, settings: LinkSettings| body.open(secret, settings).await,
        answerers,
    )
    .await
    .unwrap();
    tokio::spawn(life)
}

pub async fn stop<B: Body>(cell: &Cell<B::E>, life: tokio::task::JoinHandle<()>) {
    cell.stop().await;
    life.await.unwrap();
}

/// Where each cell the scenario runs can be dialled: the plug settings read it at each open.
#[derive(Clone, Default)]
pub struct Directory(Arc<Mutex<HashMap<Identity, Vec<Address>>>>);

impl Directory {
    pub fn new() -> Self {
        Self::default()
    }

    /// Notes where a running cell can be dialled.
    pub fn note<E: Endpoint>(&self, cell: &Cell<E>) {
        self.0
            .lock()
            .unwrap()
            .insert(cell.identity(), cell.addresses());
    }

    /// Plug settings that look an identity up here, and count each lookup in `looked`.
    pub fn settings(&self, looked: Arc<Mutex<usize>>) -> Settings {
        self.settings_within(looked, DIAL)
    }

    /// The same, allowing a dial only `within`.
    pub fn settings_within(&self, looked: Arc<Mutex<usize>>, within: Duration) -> Settings {
        let known = self.0.clone();
        Settings::new(within, move |identity| {
            *looked.lock().unwrap() += 1;
            known
                .lock()
                .unwrap()
                .get(&identity)
                .cloned()
                .unwrap_or_default()
        })
    }
}

/// What an answerer that takes its streams as wires saw.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A message arrived.
    Got(Message),
    /// The end of a wire, after a whole message.
    End,
    /// A receive failed.
    Failed(Error),
    /// Passing a message on failed.
    NotPassed(Error),
}

pub type Events = UnboundedReceiver<Event>;

pub fn channel() -> (UnboundedSender<Event>, Events) {
    unbounded_channel()
}

/// The next event, or a panic when none comes in ten seconds.
pub async fn next(events: &mut Events) -> Event {
    tokio::time::timeout(Duration::from_secs(10), events.recv())
        .await
        .expect("no event in ten seconds")
        .expect("the answerer went away")
}

/// Takes each stream as a wire and reports what it receives, until the end or an error.
async fn take_as_wire<S: Stream>(incoming: Incoming<S>, own: Identity, to: UnboundedSender<Event>) {
    let mut receiver = Receiver::new(incoming, own);
    loop {
        match receiver.receive().await {
            Ok(Some(message)) => {
                let _ = to.send(Event::Got(message));
            }
            Ok(None) => {
                let _ = to.send(Event::End);
                return;
            }
            Err(e) => {
                let _ = to.send(Event::Failed(e));
                return;
            }
        }
    }
}

/// An answerer for `port` that takes each stream as a wire at the cell with identity `own`.
pub fn wire_taker<B: Body>(
    port: &str,
    own: Identity,
    to: &UnboundedSender<Event>,
) -> Answerers<B::E> {
    let to = to.clone();
    Answerers::new().at(port, move |incoming| {
        take_as_wire(incoming, own, to.clone())
    })
}

/// Takes each stream as a wire, reports each message, and sends it on a wire on the cell's own
/// output `news`, which stays open until the stream ends.
async fn pass_on<E: Endpoint>(
    incoming: Incoming<<E::Connection as Connection>::Stream>,
    cell: Arc<Cell<E>>,
    settings: Settings,
    to: UnboundedSender<Event>,
) {
    let mut receiver = Receiver::new(incoming, cell.identity());
    let mut wire: Option<Sender<E::Connection>> = None;
    while let Ok(Some(message)) = receiver.receive().await {
        let _ = to.send(Event::Got(message.clone()));
        if wire.is_none() {
            wire = match conky_wire::open(&*cell, "news", &settings, patience()).await {
                Ok(Wired::Open(sender, _)) => Some(sender),
                Ok(Wired::Default(d)) => panic!("the wire gave its default: {d}"),
                Err(e) => panic!("the wire did not open: {e}"),
            };
        }
        if let Some(sender) = wire.as_mut()
            && let Err(e) = sender.send(message).await
        {
            let _ = to.send(Event::NotPassed(e));
        }
    }
    if let Some(sender) = wire {
        let _ = sender.finish(patience()).await;
    }
}

/// An answerer for `take` that passes each message on through the cell's own output.
pub fn passing<E: Endpoint>(
    cell: &Arc<Cell<E>>,
    settings: &Settings,
    to: &UnboundedSender<Event>,
) -> Answerers<E> {
    let (cell, settings, to) = (cell.clone(), settings.clone(), to.clone());
    Answerers::new().at("take", move |incoming| {
        pass_on(incoming, cell.clone(), settings.clone(), to.clone())
    })
}

/// Opens a wire on `news` of `cell` with a deadline a working test never reaches.
pub async fn wire_of<E: Endpoint>(
    cell: &Cell<E>,
    settings: &Settings,
) -> (Sender<E::Connection>, Plug) {
    match conky_wire::open(cell, "news", settings, patience())
        .await
        .unwrap()
    {
        Wired::Open(sender, plug) => (sender, plug),
        Wired::Default(d) => panic!("the output gave its default: {d}"),
    }
}

/// A bare endpoint that opens `take` of `cell`, naming text, as an opener that is not a wire.
pub async fn raw<B: Body>(
    body: &B,
    seed: u8,
    cell: &Cell<B::E>,
) -> (B::E, Opened<<B::E as Endpoint>::Connection>) {
    let endpoint = plain(body, seed, LinkSettings::new()).await;
    let opened = conky_port::open(
        &endpoint,
        Dial {
            identity: cell.identity(),
            addresses: &cell.addresses(),
            within: DIAL,
        },
        "take",
        TEXT,
        patience(),
    )
    .await
    .unwrap();
    (endpoint, opened)
}

/// A frame written by hand: its hops as written, and its body.
pub fn framed(hops: &[(Plug, Plug)], body: &[u8]) -> Vec<u8> {
    let mut frame = format!("message {} {}\n", hops.len(), body.len()).into_bytes();
    for (from, to) in hops {
        frame.extend_from_slice(format!("{from} {to}\n").as_bytes());
    }
    frame.extend_from_slice(body);
    frame
}

/// A body of `length` bytes of a fixed pattern.
pub fn pattern(length: usize) -> Vec<u8> {
    (0..length).map(|i| (i % 251) as u8).collect()
}

/// Takes a stream as a wire, reports the first message, and holds the stream without receiving
/// more.
async fn hold_after_one<S: Stream>(
    incoming: Incoming<S>,
    own: Identity,
    to: UnboundedSender<Event>,
) {
    let mut receiver = Receiver::new(incoming, own);
    if let Ok(Some(message)) = receiver.receive().await {
        let _ = to.send(Event::Got(message));
    }
    std::future::pending::<()>().await;
}

/// An answerer for `port` that receives one message and then holds the stream.
pub fn holding<B: Body>(port: &str, own: Identity, to: &UnboundedSender<Event>) -> Answerers<B::E> {
    let to = to.clone();
    Answerers::new().at(port, move |incoming| {
        hold_after_one(incoming, own, to.clone())
    })
}

/// Takes each stream as a wire, reports `after` whole messages, and then refuses the stream with
/// `reason`.
async fn refuse_after<S: Stream>(
    incoming: Incoming<S>,
    own: Identity,
    after: usize,
    reason: conky_wire::Reason,
    to: UnboundedSender<Event>,
) {
    let mut receiver = Receiver::new(incoming, own);
    for _ in 0..after {
        match receiver.receive().await {
            Ok(Some(message)) => {
                let _ = to.send(Event::Got(message));
            }
            _ => return,
        }
    }
    let error = receiver.refuse_with(reason, "the test refuses").await;
    let _ = to.send(Event::Failed(error));
    // Whatever the opener sent is read to the end, so that the stream is not dropped unread.
    let _ = receiver.receive().await;
}

/// An answerer for `port` that refuses each stream with `reason` after `after` whole messages.
pub fn refusing<B: Body>(
    port: &str,
    own: Identity,
    after: usize,
    reason: conky_wire::Reason,
    to: &UnboundedSender<Event>,
) -> Answerers<B::E> {
    let to = to.clone();
    Answerers::new().at(port, move |incoming| {
        refuse_after(incoming, own, after, reason, to.clone())
    })
}

/// Takes each stream as a wire that holds `done` back, reads to the end, and then either writes
/// `done` or refuses with `reason`.
async fn end_then<S: Stream>(
    incoming: Incoming<S>,
    own: Identity,
    refuse: Option<conky_wire::Reason>,
    to: UnboundedSender<Event>,
) {
    let mut receiver = Receiver::new(incoming, own).holding_done();
    while let Ok(Some(message)) = receiver.receive().await {
        let _ = to.send(Event::Got(message));
    }
    let _ = to.send(Event::End);
    match refuse {
        None => receiver.done().await,
        Some(reason) => {
            let _ = receiver.refuse_with(reason, "the test refuses").await;
        }
    }
}

/// An answerer for `port` that holds `done` back until it has read to the end, and then writes
/// it, or refuses with `refuse`.
pub fn ending<B: Body>(
    port: &str,
    own: Identity,
    refuse: Option<conky_wire::Reason>,
    to: &UnboundedSender<Event>,
) -> Answerers<B::E> {
    let to = to.clone();
    Answerers::new().at(port, move |incoming| {
        end_then(incoming, own, refuse, to.clone())
    })
}
