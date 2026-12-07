---
kind: primitive
title: The room
status: current
date: 2026-12-07
source: maintainers
---

# The room

> [!NOTE]
> Layer 6 of the Rust core ([decision 0087](../decisions/0087-a-cells-program-half-runs-in-a-room-that-gives-it-only-its-board.md)), standing on [the wall](wall.md), [the wire](wire.md), [the plug](plug.md), [the port](port.md), [the cell](cell.md) and [the link](link.md). It lives in `rust/crates/conky-room/`, beside the Python reference, which does not use it. It is specified in `openspec/specs/room/spec.md` once the change is archived, and until then in `openspec/changes/add-room-layer/`.

## Overview

A clerk works in a booth with a hatch. Letters come in through the hatch and the clerk's answers go out through it. The clerk has no key to the corridor, no telephone and no window, and if the clerk reaches for a door that is not there, the booth is shut. What is inside the booth is the clerk's own affair; what the booth gives is the hatch.

A cell's program half is that clerk. The page says which program it is, by digest, and which interface it answers. The machine says which rooms it offers. The room runs the program as a WebAssembly component and gives it its board and nothing else.

The cell's description, with the program named:

```text
---
cell: 1
identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
name: echo
ports:
- name: take
  kind: in
  type: text/plain
  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025
- name: news
  kind: out
  type: text/plain
program: 'sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'
answers: 'conky:room/cell@0.1.0'
---
```

The machine's local document, which lists the rooms to try in order:

```text
---
rooms:
- kind: component
---
```

`program` is the digest of the component's bytes and says what the program is, not where it lies, so the description travels and the bytes may come from anywhere and be checked. `answers` is the interface. The room used is not written on the description, because it differs from one machine and one start to the next.

## The interface

`rust/crates/conky-room/wit/room.wit` holds the world `cell` of `conky:room@0.1.0`: it imports `board` and exports `take`.

| Board | In the component | What the room does |
|---|---|---|
| An `in` port | `take(port, body, hops)` | Takes each stream the port layer lets through as a wire, calls `take` for each message in order, one call at a time for the cell, and writes `done` after the last succeeded. An error refuses the stream with the reason `room`; a trap stops the cell. |
| An `out` port | `send(port, body)` | Opens a wire from the output, sends one message, finishes, and gives success on `done`. The wire adds the hop from the output to its plug. An empty output, a port that is not an output and a plug that names the cell itself are errors with a line that says what to do. |
| A `wall` port | nothing | Answered by the wall, as at layer 5. |
| A `slot` | nothing | No program half consumes a slot yet. |
| The description | `describe()` | The text form of the current description. |

Nothing but the board is given. Every other import of the component is defined as a trap, so a component built by any toolchain instantiates and is stopped only if it calls an import it was not given. The report names the import, such as `wasi:filesystem/preopens@0.2.0` and `get-directories`. A program half therefore reaches no file, socket, clock, randomness, environment or standard stream. A program half is turned only by messages and has no call at start.

Fuel is on, with a yield every 10,000 units, so that stopping a cell reaches a component that never returns. A cell started again gets a fresh instance.

## Which room is used

| Said | When |
|---|---|
| `component` | The cell names a program, its bytes were handed in and match the digest, the machine offers the kind and the build has the feature `wasmtime`. |
| `unconfined` | The cell names no program: the answerers the starter handed in run as before, and nothing holds them. |
| `none` | The cell names a program and no room here can run it: no bytes, no engine in the build, a target without one, or no offered kind that runs a component. The cell is running and describes itself, its inputs are refused `unanswered`, and the line says what is missing. |

## Targets

| Target | The room |
|---|---|
| Host, feature `wasmtime` | Builds whole; the suite runs on the memory body and on the network body on loopback |
| Host, no feature | Builds; the tests that need no engine run; a named program is `none` |
| `wasm32-unknown-unknown` (browser) | Builds with no feature; the engine is never built; a named program is `none` |
| `wasm32-wasip2` (component) | Builds with no feature; as in the browser |

`scripts/check` fails if the default dependency tree of `conky-room` holds `wasmtime`, `iroh` or a `tokio` feature beyond `sync`, checks both WebAssembly targets with default features, and runs `cargo test -p conky-room --features wasmtime` once.

## The exit test

On the memory body and on the network body on loopback: a component that calls a filesystem import or opens a socket is stopped and the report names the import; an echo component written in the component text format and a guest written in C each take a message and send it on with the right hops.

## What is left to later layers

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| Later change of 6 | Native programs in rooms: `bwrap`, `docker`, `podman`, and a program in an empty folder said to be unconfined | A native program is the starter's own code, `unconfined`, and not yet roomed |
| 7 Meter | Memory, fuel and time counted against a budget | Fuel yields but nothing is counted; memory is bounded only by the engine's default |
| 8 and 16 | Program bytes kept in a record or a store, and the room used written as an event | The starter hands the bytes in; the room used is said and kept nowhere |
| A later layer | A grant of a folder, a host, a clock or randomness to a program half, through `wasmtime-wasi` | No grant; `wasmtime-wasi` is not taken |

## What is not built

Native programs are not built: they stay unconfined and are not yet roomed. The browser's own engine is not used, so a program half does not run on either WebAssembly target. Nothing is counted, and a component's memory is bounded only by the engine's default. A compiled component is not cached. The room used is kept nowhere. The suite is not run inside a browser or as a component.
