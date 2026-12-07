---
kind: decision
title: A cell's program half runs in a room that gives it only its board
status: accepted
date: 2026-12-07
source: maintainers
arch:
  covers:
  - part.core.rust
  items:
  - kind: unplaced
    name: a cell's program half runs in a room that gives it only its board
    text: The room, layer 6 of the Rust core, names a cell's program half on its page by `program` (an OCI-form SHA-256 digest) and `answers` (`conky:room/cell@0.1.0`), takes the rooms a machine offers from the field `rooms` of its local document, and runs the program as a WebAssembly component that is given its board and nothing else; every other import traps and stops the cell; the room used is said as `component`, `unconfined` or `none`.
---

# 0087 A cell's program half runs in a room that gives it only its board

## Context

- [Decision 0081](0081-the-core-is-rebuilt-in-rust-layer-by-layer.md) puts the room sixth, after the wall. [Decision 0086](0086-a-cell-holds-cells-and-a-socket-in-its-wall-is-a-port.md) left a held cell's code unconfined, and forecast that the room would run a program half as a component whose only body of the link is one its holder hands in, changing neither `holds`, `admit`, the kind `wall`, the frame nor the first line of a stream.
- A cell is a page where a page is enough, and a program in a room only where one is needed. The page says what the program is; the machine says how it can be met.

## Decision

- **A program half is named on the cell's page by two fields.** `program` is the digest of the component's bytes, written `sha256:` and 64 lowercase hexadecimal characters (the form of an OCI descriptor digest), and `answers` is the interface the component answers, `conky:room/cell@0.1.0`, the only one at this layer. Neither field without the other. The digest says what the program is and not where it lies, so a description travels and the bytes may come from the starter now and from a record or a store later, each checked.
- **A machine offers rooms in `rooms`** on its local document, a block sequence with one `kind` per entry in the order to try. A kind this layer does not build is skipped and said.
- **One interface.** The WIT world `cell` of `conky:room@0.1.0` (`rust/crates/conky-room/wit/room.wit`) imports `board` (`describe`, and `send` of one message on an output) and exports `take` (one message at an input, with its hops). An input maps to `take`, an output to `send`, the description to `describe`; a wall port and a slot map to nothing.
- **Nothing but the board is given, and every other import is a trap.** A component built by any toolchain instantiates, and is stopped only if it calls an import it was not given; the report names the import. A stopped cell is one thing to supervise, so a trap stops the cell and the stream is refused with the new wire reason `room`.
- **Fuel is on, with a yield every 10,000 units,** so a stop reaches a component that never returns with no clock and no thread. Nothing is counted against a budget; layer 7 sets budgets on the same counter.
- **The room used is said** as `component`, `unconfined` (the starter's own code, which nothing holds) or `none` (what cannot run here lowers the result and says why; it never blocks a start).
- **The engine is behind the feature `wasmtime`,** off by default and host only. With no feature, and on both WebAssembly targets, a named program is `none` and the line says so.
- **`wasmtime-wasi` is not taken** until a page grants a program something. Its defaults give a component the clock and randomness, which this layer does not.
- **Native programs are a second change of this layer.** Starting `bwrap`, `docker` or `podman`, or a program in an empty folder, goes beyond what the core starts today and is decided there.

## Dependencies

Approved by the owner on 7 December 2026:

- `wasmtime` 51.0.1, default features off, with `runtime`, `cranelift`, `component-model` and `async`, optional, behind the feature `wasmtime`. `wat` 1.264 is a development dependency, for test components written as text.
- `sha2` 0.11.3, default features off, for the program's digest. It is already built in every layer's tree through `ed25519-dalek`, so it adds no package.

`tokio` is not a dependency of the room. A cell's one-call-at-a-time lock is a small lock of the crate's own, in `src/component/engine/lock.rs`, built only with the feature.

## Prior art

Read from the primary sources on 7 December 2026. Wasmtime's `component::Linker` documents `define_unknown_imports_as_traps`, which is the confinement taken here, and `instantiate_pre`, which checks a component's imports before it runs. Its `bindgen!` and `func_wrap_async` give typed bindings from the WIT file and host imports that wait without blocking the caller. `Config::consume_fuel` and `Store::fuel_async_yield_interval`, and "Interrupting Wasm" on docs.wasmtime.dev, say fuel is deterministic and epochs need a clock and another thread; fuel is taken. The WebAssembly component model's explainer and WIT reference say a component interacts only through its imports and exports, so one world is the whole contract. The OCI image specification gives the digest form. `wasmi` and Wasmer state no component model and are not taken; Pulley is a later fallback for a host with no Cranelift. The full table is in the change's design.

## Consequences

- The forecast of 0086 held: the room starts a cell through the wall as any caller does, and `holds`, `admit`, the kind `wall`, the frame and the first line of a stream are unchanged. It is met more strictly than stated, since a component holds no body of the link at all and its one way out is `send`. The wire gained one reason, `room`, a delta that modifies none of its existing scenarios.
- A program half gets no file, socket, clock, randomness, environment, standard stream or endpoint. The exit test runs on both link bodies: a component that calls a filesystem or socket import is stopped and the report names the import, and a guest written in C answers at its ports like any cell.
- Native programs are still unconfined and not yet roomed. The browser's own engine is a later body behind the same contract, so a program half does not run on either WebAssembly target. A compiled component is not cached, and the room used is kept nowhere. Memory is bounded only by the engine's default, and nothing is counted until layer 7.
- The next forecast: the meter bounds a room's fuel, memory and time on its store, and changes neither `program`, `answers`, `rooms`, the world `conky:room/cell@0.1.0`, nor how a stop ends a call. If it must change any of them, this cut was wrong.
