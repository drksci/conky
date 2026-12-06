//! Shared by the test files: the two bodies, a scratch folder, a recording body and the suite.
//! Each suite function is a scenario of `specs/cell/spec.md`, written once over the link's
//! `Endpoint` and run against the memory body and the network body, each from its own test file.
//! The name of a test is the name of its scenario.
#![allow(dead_code, async_fn_in_trait)]

mod recording;
mod suite;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use conky_cell::{Cell, Dial, Life, MemoryHome, frontmatter::write_value, write_identities};
use conky_link::{
    Address, Endpoint, Identity, Secret, Settings,
    memory::{MemoryEndpoint, Mesh},
};

pub use recording::{Recording, Tape};
#[allow(unused_imports)]
pub use suite::*;

/// The secret of a seed: 32 copies of one byte, so that tests can say which cell they mean.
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

/// What differs between the bodies: how an endpoint is opened and where nothing listens.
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

/// Where loopback cannot be bound, the network body's tests say so and stop, and the memory
/// body's still run.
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

/// A folder of the test's own under the system's temporary folder, empty when made and removed
/// when dropped.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("conky-cell-{test}-{}", std::process::id()));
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

/// A plain endpoint of the link, with no cell on it: an asker or something that is not a cell.
pub async fn plain<B: Body>(body: &B, seed: u8, settings: Settings) -> B::E {
    body.open(&Secret::from_bytes(secret(seed)), settings)
        .await
        .unwrap()
}

/// The settings that admit the seeds listed.
pub fn admitting(seeds: &[u8]) -> Settings {
    seeds
        .iter()
        .fold(Settings::new(), |settings, seed| settings.admit(id(*seed)))
}

/// The function handed to a start by a caller that adds nothing to who the cell admits.
pub fn nothing_more() -> conky_cell::Admitting {
    Arc::new(|_, list| list)
}

/// A cell made in a memory home, not started.
pub fn made<B: Body>(seed: u8, name: &str) -> Arc<Cell<B::E>> {
    Arc::new(Cell::make(MemoryHome::new(), name, secret(seed)).unwrap())
}

/// Writes `admit` on the cell's description, listing the identities given. None lists no field.
pub fn admit_identities<E: Endpoint>(cell: &Cell<E>, identities: &[Identity]) {
    if identities.is_empty() {
        return;
    }
    let line = format!("admit: {}\n", write_value(&write_identities(identities)));
    cell.rewrite(|description| Ok(description.with_field("admit", &line)?.to_text()))
        .unwrap();
}

/// Writes `admit` on the cell's description, listing the seeds.
pub fn admit_seeds<E: Endpoint>(cell: &Cell<E>, seeds: &[u8]) {
    let identities: Vec<Identity> = seeds.iter().map(|seed| id(*seed)).collect();
    admit_identities(cell, &identities);
}

/// Starts a cell on a body, its description admitting the seeds listed.
pub async fn started<B: Body>(body: &B, cell: &Cell<B::E>, admit: &[u8]) -> Life {
    admit_seeds(cell, admit);
    cell.start(
        Settings::new(),
        async |secret: &Secret, settings: Settings| body.open(secret, settings).await,
    )
    .await
    .unwrap()
}

/// A cell made, started and driven as a task.
pub async fn running<B: Body>(
    body: &B,
    seed: u8,
    name: &str,
    admit: &[u8],
) -> (Arc<Cell<B::E>>, tokio::task::JoinHandle<()>) {
    let cell = made::<B>(seed, name);
    let life = started(body, &cell, admit).await;
    (cell, tokio::spawn(life))
}

pub fn addresses_text(addresses: &[Address]) -> Vec<String> {
    addresses.iter().map(ToString::to_string).collect()
}
