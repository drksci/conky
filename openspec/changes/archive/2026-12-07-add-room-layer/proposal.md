# Proposal

## Why

The wall (layer 5) is solid: a cell holds cells, every crossing of its wall goes through a socket on its board, and who may cross is written on the holder's page. What answers at a cell's inputs is still Rust code its starter hands in, and nothing confines it: code that runs beside a cell can read any file, open any socket and open an endpoint of its own with any settings, so the wall holds only as long as that code is honest.

This change is the next layer, the room: a cell's program half runs as a WebAssembly component and can reach only its ports ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md); [decision 0029](../../../docs/decisions/0029-autonomy-inside-limits-that-hold.md), what a page can reach only narrows and the runtime enforces it). Which component is a cell's program half, and the interface it answers, are written in the cell's description; which rooms a machine offers is written in the machine's local document. Nothing about a room is set in code alone (principle 11, everything is a document).

## What Changes

This change belongs to layer 6, the room. Nothing above it is touched. One layer below changes, as a delta that keeps every existing scenario's name: the wire gains one refusal reason.

- A new crate of the workspace, `rust/crates/conky-room`, the layer's own, depending on `conky-wall`, `conky-wire`, `conky-plug`, `conky-port`, `conky-cell` and `conky-link` with its network body left out.
- **The description:** two fields, `program`, the SHA-256 digest of the component's bytes (`sha256:` and 64 lowercase hexadecimal characters, the form of an OCI digest), and `answers`, the interface it answers, `conky:room/cell@0.1.0`. With neither, the program half is the starter's code, as before.
- **The machine's local document:** the field `rooms`, one entry per kind of room in the order to try, each with `kind`. This layer builds `component`; a kind from a later change is skipped and said. With no document, every kind the build has.
- **One interface**, `wit/room.wit` in the crate: the world `cell` of `conky:room@0.1.0`. A component imports `board` (`describe`, `send`) and exports `take`. A message at an input is handed to `take` with the input's name, its body and its hops; `send` opens a wire from one of the cell's outputs along its plug. A guest reaches its board and nothing else.
- **Every other import traps.** A component may import anything its toolchain adds; calling any import but `board` stops the cell, and the report names the import. No file, socket, clock, randomness, environment or endpoint is given.
- **Start, call, stop.** The room starts the cell through the wall, unchanged, with the component answering every input; `done` is written after the component took every message; an error from `take` refuses the stream with `room`; a trap stops the cell; a component yields every 10,000 units of fuel so a stop reaches one that never returns.
- **The room used is said:** `component` (confined to its board), `unconfined` (the starter's code; nothing holds it) or `none` (the program cannot run here, and why). What cannot run lowers the result and says so: the cell starts, describes itself, and refuses its inputs with `unanswered`.
- **Wire (delta):** a receiving end may refuse its stream with the reason `room`.
- The exit test: on the memory body and on the network body, a component that tries to read a file or open a socket is stopped; a guest written in C, built by the WASI SDK, answers at its ports like any cell.
- `scripts/check` and the hosted checks build the crate for the host with and without the feature `wasmtime`, for `wasm32-unknown-unknown` and `wasm32-wasip2` without it, and check that its default tree holds no engine and no network library.

The Python reference is not touched.

## Capabilities

### New Capabilities

- `room`: a program half named in the description by digest and interface; the rooms a machine offers in its local document; one WIT interface, its imports and exports mapped to the cell's board; every other import a trap; start, call and stop; refusals, traps and stops reported; the room used said; the same on both link bodies; three targets, the engine behind a feature.

### Modified Capabilities

- `wire`: a receiving end refuses its stream with the reason `room`.

## Impact

- **Code:** new `rust/crates/conky-room/` with `wit/room.wit`, one line in `rust/Cargo.toml`. In `conky-wire`: `error.rs` (the reason `room` and its line), `receive.rs` if the reasons are listed there. Tests and READMEs of both. A C fixture under `rust/crates/conky-room/tests/fixtures/` with its source and build script. No Python file changes.
- **Dependencies, approved by the owner on 7 December 2026:**
  - `wasmtime` 51.0.1 (Apache-2.0 WITH LLVM-exception), optional, behind the feature `wasmtime`, default features off, with `runtime`, `cranelift`, `component-model` and `async`; `wat` 1.264 in development only. The heaviest dependency of the plan, built only when the feature is set.
  - `sha2` 0.11.3 (MIT or Apache-2.0), default features off, for the program's digest. It is already in the lock file and in every layer's default tree, through `ed25519-dalek`, so it adds no package.
  - `wasmtime-wasi` 51.0.1 is not taken by this change (see `design.md`): nothing at this layer consumes it.
- **Build tools, by hand only:** clang, `wasm-ld` and `wasm-tools` rebuild the C fixture where installed (the guest uses no C library). None is a dependency, and none runs in `scripts/check`.
- **Checks:** `scripts/check` gains `conky-room` in its dependency-tree check and its two WebAssembly checks, and runs `cargo test -p conky-room --features wasmtime` once. The hosted Rust job runs the same.
- **Docs:** a decision record, the vocabulary, a page at `docs/primitives/room.md`, the wire's page, the roadmap's built-so-far line, `docs/project/status.md`, the changelog.
- **Out of scope, said plainly.** Nothing is counted against a budget: memory, fuel and time are layer 7's, and a component may grow its memory to the engine's default limit. No grant: a page that names a folder, a host or a clock for its program half waits for the layer that first needs one, and `wasmtime-wasi` with it. Native programs (a kernel sandbox, a container, an empty folder, in the order the Python reference probes for them) are a second change of this layer, because they start an outside program, which the core does not do today, and fail independently of the component room. A compiled component is not cached. The bytes of a program come from the starter; storing them is the record's and the store's (layers 8 and 16). The kind of room used is said to the starter and kept nowhere until the record (layer 8). The browser's own engine as a room is a later body.
- **Unbuilt, target by target.** Host with the feature `wasmtime`: everything in this change builds and is tested, on the memory body and on the network body on loopback. Host without it: the crate builds; a cell that names a program runs with the room `none`. `wasm32-unknown-unknown` (the browser): the crate builds without the feature; a program half does not run (`none`), the starter's code runs (`unconfined`); the browser's own WebAssembly engine is not used yet. `wasm32-wasip2` (a component): the same as the browser; the crate is itself inside a room its own host chose, and no test runs it as a component.
