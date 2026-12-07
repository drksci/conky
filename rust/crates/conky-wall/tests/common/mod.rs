//! Shared by the test files: the two bodies, a world of cells started through the wall, and
//! answerers that report. Each suite function is a scenario of `specs/wall/spec.md`, written once
//! over the link's `Endpoint` and run on the memory body and on the network body. The name of a
//! test is the name of its scenario.
#![allow(dead_code, async_fn_in_trait)]

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use conky_cell::{Cell, Description, Dial, MemoryHome};
use conky_link::{
    Address, Endpoint, Identity, Secret, Settings as LinkSettings, Stream,
    memory::{MemoryEndpoint, Mesh},
};
use conky_plug::{Plug, Settings};
use conky_port::{Answerers, Board, Incoming, Kind, Port};
use conky_wall::{Onward, Refusal, Report};
use conky_wire::{Error as WireError, Message, Receiver, Wired};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

mod suite;

#[allow(unused_imports)]
pub use suite::*;

pub const TEXT: &str = "text/plain";

/// The seeds of the cells the scenarios use.
pub const OUT: u8 = 1;
pub const HALL: u8 = 2;
pub const ROOM: u8 = 3;
pub const NOOK: u8 = 4;
pub const OTHER: u8 = 5;
pub const WING: u8 = 6;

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

pub fn board() -> Board {
    let port = |name, kind| Port::new(name, kind, TEXT).unwrap();
    Board::new([
        port("take", Kind::In),
        port("greet", Kind::In),
        port("news", Kind::Out),
        port("door", Kind::Wall),
        port("post", Kind::Wall),
        port("back", Kind::Wall),
    ])
    .unwrap()
}

/// A cell with the one board every scenario uses: inputs `take` and `greet`, an output `news`
/// and wall ports `door`, `post` and `back`, all of text. It is made in a memory home, stopped.
pub fn made<B: Body>(seed: u8, name: &str) -> Arc<Cell<B::E>> {
    Arc::new(conky_port::make(MemoryHome::new(), name, secret(seed), &board(), "").unwrap())
}

pub fn plug_to(seed: u8, port: &str) -> Plug {
    Plug::new(id(seed), port).unwrap()
}

/// Plugs a port of `cell` to a port of the cell with this seed.
pub fn plug<E: Endpoint>(cell: &Cell<E>, port: &str, seed: u8, to: &str) {
    conky_plug::plug(cell, port, &plug_to(seed, to)).unwrap();
}

/// Sets who may open `port` of `cell`.
pub fn admit<E: Endpoint>(cell: &Cell<E>, port: &str, seeds: &[u8]) {
    let identities: Vec<Identity> = seeds.iter().map(|seed| id(*seed)).collect();
    conky_port::admit(cell, port, &identities).unwrap();
}

/// Sets the field `admit` of the description: who may reach the cell and ask it to describe
/// itself.
pub fn admit_asking<E: Endpoint>(cell: &Cell<E>, seeds: &[u8]) {
    let identities: Vec<Identity> = seeds.iter().map(|seed| id(*seed)).collect();
    cell.rewrite(|now| {
        let value = conky_cell::write_identities(&identities);
        let line = format!("admit: {}\n", conky_cell::frontmatter::write_value(&value));
        Ok(now.with_field("admit", &line)?.to_text())
    })
    .unwrap();
}

/// What an answerer that takes its streams as wires saw.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A message arrived.
    Got(Message),
    /// The end of a wire, after a whole message.
    End,
    /// A receive failed.
    Failed(WireError),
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

/// The next message, hops and all.
pub async fn message(events: &mut Events) -> Message {
    match next(events).await {
        Event::Got(message) => message,
        other => panic!("not a message: {other:?}"),
    }
}

/// Whether nothing has arrived, after the other end has been told to finish.
pub fn nothing(events: &mut Events) -> bool {
    events.try_recv().is_err()
}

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

/// An answerer for `port` that takes each stream as a wire at the cell with this identity.
pub fn taker<E: Endpoint>(port: &str, own: Identity, to: &UnboundedSender<Event>) -> Answerers<E> {
    let to = to.clone();
    Answerers::new().at(port, move |incoming| {
        take_as_wire(incoming, own, to.clone())
    })
}

/// What a started cell's report was handed.
pub type Reports = Arc<Mutex<Vec<Refusal>>>;

/// A cell started, and the task that drives its life.
type Running<B> = (Arc<Cell<<B as Body>::E>>, tokio::task::JoinHandle<()>);

/// Where each cell the scenario runs can be dialled, and what has been started.
pub struct World<'a, B: Body> {
    body: &'a B,
    directory: Arc<Mutex<HashMap<Identity, Vec<Address>>>>,
    running: Vec<Running<B>>,
    /// How long the wall waits for each open and each finish on: the source of its deadlines.
    pub wait: Duration,
}

impl<'a, B: Body> World<'a, B> {
    pub fn new(body: &'a B) -> Self {
        Self {
            body,
            directory: Arc::default(),
            running: Vec::new(),
            wait: Duration::from_secs(10),
        }
    }

    /// Plug settings that look an identity up here at each open.
    pub fn settings(&self) -> Settings {
        let known = self.directory.clone();
        Settings::new(DIAL, move |identity| {
            known
                .lock()
                .unwrap()
                .get(&identity)
                .cloned()
                .unwrap_or_default()
        })
    }

    /// Starts `cell` through the wall, held by `holder` when one is given, with the report
    /// collected in the reports returned. The start's own error is given.
    pub async fn try_run(
        &mut self,
        cell: &Arc<Cell<B::E>>,
        holder: Option<&Arc<Cell<B::E>>>,
        answerers: Answerers<B::E>,
    ) -> Result<Reports, conky_wall::Error> {
        let reports = Reports::default();
        let kept = reports.clone();
        let report: Report = Arc::new(move |refusal: &Refusal| {
            kept.lock().unwrap().push(refusal.clone());
        });
        let body = self.body;
        let wait = self.wait;
        let holder: Option<Description> = holder.map(|holder| holder.description());
        let life = conky_wall::start(
            cell,
            holder.as_ref(),
            LinkSettings::new(),
            async |secret: &Secret, settings: LinkSettings| body.open(secret, settings).await,
            answerers,
            Onward::new(self.settings()).within(move || tokio::time::sleep(wait)),
            Some(report),
        )
        .await?;
        self.directory
            .lock()
            .unwrap()
            .insert(cell.identity(), cell.addresses());
        self.running.push((cell.clone(), tokio::spawn(life)));
        Ok(reports)
    }

    /// The same, and the start is expected to succeed.
    pub async fn run(
        &mut self,
        cell: &Arc<Cell<B::E>>,
        holder: Option<&Arc<Cell<B::E>>>,
        answerers: Answerers<B::E>,
    ) -> Reports {
        self.try_run(cell, holder, answerers)
            .await
            .unwrap_or_else(|e| panic!("the start was refused: {e}"))
    }

    /// Where the cell with this seed is, to dial it from a bare call.
    pub fn dial_of(&self, seed: u8) -> Vec<Address> {
        self.directory
            .lock()
            .unwrap()
            .get(&id(seed))
            .cloned()
            .unwrap_or_default()
    }

    /// Opens a wire on `port` of `from`, sends each body, finishes, and gives what the finish
    /// said, or the default the port gave.
    pub async fn send(
        &self,
        from: &Arc<Cell<B::E>>,
        port: &str,
        bodies: &[&[u8]],
    ) -> Result<Result<(), WireError>, conky_plug::Defaulted> {
        match conky_wire::open(&**from, port, &self.settings(), patience())
            .await
            .unwrap()
        {
            Wired::Open(mut sender, _) => {
                for body in bodies {
                    // A refused wire may refuse a send as well; the finish says why.
                    let _ = sender.send(Message::new(body.to_vec())).await;
                }
                Ok(sender.finish(patience()).await)
            }
            Wired::Default(defaulted) => Err(defaulted),
        }
    }

    /// Stops every cell started, in the order they were started.
    pub async fn stop(self) {
        for (cell, life) in self.running {
            cell.stop().await;
            life.await.unwrap();
        }
    }
}

/// A dial from the outside to a cell the world runs.
pub fn dial_to<'a>(seed: u8, addresses: &'a [Address]) -> Dial<'a> {
    Dial {
        identity: id(seed),
        addresses,
        within: DIAL,
    }
}
