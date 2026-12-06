# Proposal

## Why

The core is being rebuilt in Rust from the ground up, one layer at a time, and the ground is the mesh: cells are to reach each other before anything is built inside them. The Python reference has no such layer. It moves a bundle file between two folders on one machine and nothing more ([decision 0054](../../../docs/decisions/0054-a-letter-crosses-between-two-theatres-over-a-carrier.md)). This change is the lowest layer, the link: bytes between two endpoints that are each named by a key and each proven to the other. It must run wherever conky is meant to run: natively, in a browser and as a WebAssembly component.

## What Changes

- A Cargo workspace in `rust/` with one crate, `rust/crates/conky-link`, beside the Python reference in `src/conky/`, which is not touched.
- The link: make an endpoint from a key, say where it can be reached, dial another endpoint by its key, admit or refuse a caller by its key, exchange ordered byte streams, close. It carries bytes and knows nothing of cells, records or pages.
- Two bodies behind one contract, proven by one suite: a memory body that needs nothing and runs on every target, and a network body built on iroh.
- With defaults nothing leaves the machine: the network body listens on loopback only and uses no relay, no address lookup and no port mapping until a caller asks for them.
- Faults are part of the contract: a link that drops, stalls or is cut says so, and the memory body can be told to do each of these on purpose.
- New dependencies, each stated in `design.md` with why: `iroh`, `ed25519-dalek`, `tokio`.
- A decision record for the rebuild, the matching lines of `CLAUDE.md`, the roadmap and `scripts/check`, including the builds for `wasm32-unknown-unknown` and `wasm32-wasip2`.

Nothing is removed and no existing behaviour changes.

## Capabilities

### New Capabilities

- `link`: bytes between two keyed endpoints. Identity by key, admission by key, ordered streams, stated failures, a memory body and a network body, on native and WebAssembly targets.

### Modified Capabilities

None.

## Impact

- **Code:** new `rust/Cargo.toml`, `rust/crates/conky-link/`. No Python file changes.
- **Dependencies:** `iroh` 1.6.0 behind a feature (223 crates with one TLS feature, a cold build of about a minute), `ed25519-dalek` 3.0.0 and `tokio` 1.54.1 (its `sync` part; its runtime in tests only). All MIT or Apache-2.0.
- **Checks:** `scripts/check` runs the Rust tests and the two WebAssembly builds where `cargo` and the targets are installed, and says so in one line where they are not. The hosted checks gain a Rust job.
- **Docs:** a decision record, the roadmap, `docs/project/status.md`, the changelog and a short page for the layer under `docs/primitives/`.
- **Out of scope, said plainly:** finding peers, relays and reaching through a home router are later layers, so an endpoint is dialled at an address the caller gives. In a browser the network body can reach another endpoint only through a relay, and none is configured by default, so at this layer a browser runs the memory body only. As a WebAssembly component (`wasm32-wasip2`) the network body does not build, and the memory body is what runs. Keys are given by the caller as bytes; keeping them on disk belongs to the layer above.
