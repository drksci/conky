# Proposal

## Why

The wire (layer 4) is solid: an output is wired by the `plug` line on its entry, and what flows along a wire is messages that each carry the hops they took. Every cell still stands at one level. Any cell that knows another's identity and is admitted by it reaches every input it has, so nothing can be kept inside anything: a household cannot hold its rooms, and nothing can say who may come in at which door.

This change is the next layer, the wall: a cell holds cells, and a hop that crosses the holder's wall ends at a socket on its board, where the holder lets it through or refuses it, in both directions ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md); [decision 0052](../../../docs/decisions/0052-wires-attach-to-port-boards-and-parents-broker-crossings.md), "a parent brokers what crosses its wall"). Which cells a holder holds and who may cross at each socket are written in the holder's own description, so nothing about a wall is set in code alone (principle 11, everything is a document).

## What Changes

This change belongs to layer 5, the wall. Nothing above it is touched. Five layers below change because the wall needs them, each as a delta that keeps every existing scenario's name: the link, the cell, the port, the plug and the wire.

- A new crate of the workspace, `rust/crates/conky-wall`, the layer's own, depending on `conky-wire`, `conky-plug`, `conky-port`, `conky-cell` and `conky-link` with its network body left out. No third-party crate is added.
- **The description:** a field `holds`, one entry for each cell held, each with the key `identity`; a port of the new kind `wall`, a socket in the cell's wall; on a wall port's entry, `plug` names where a crossing goes on. On every `in` and `wall` entry, `admit` lists, separated by spaces, the identities that may open it, and the cell's own `admit` field lists who may ask it to describe itself. No `admit`, nobody. Admission is written on the page and nowhere else.
- **A held cell** started through the wall with its holder's description admits at the link only its holder, the cells beside it and the cells it holds, and dials only those. A cell outside reaches it only through a socket on the holder's board.
- **The wall answers every wall port** the port layer let a crossing through: it opens a wire on the same wall port to where its `plug` names, and sends each message on with one hop added from the wall port. A crossing two walls deep passes each wall in turn.
- **A refused crossing** goes no further: refused by the list, the opener gets `refused: admit` at its open; unable to go on, `refused: wall` on its stream. Each is handed to the report the holder's caller gave.
- **Link (delta):** an endpoint's caller may list the identities it may dial; a dial to any other is refused before anything is sent. With no list, any may be dialled, as now.
- **Cell (delta):** the cell admits at the link, at each connection, what its description admits: its `admit` field and what the layers above read from it. A start whose link settings admit anyone is refused, so admission lives in one place.
- **Port (delta):** the kind `wall`, after `slot` in the standard order with the prefix `wall`; it is opened as an input is and opened from as an output is. `admit` on every `in` and `wall` entry, checked before `ok` with the new reason `admit`; no `admit`, nobody. A call that rewrites the line, and a report handed each refused stream.
- **Plug (delta):** a wall port's entry holds `plug` and `default` as an output's does; the plugs of a description list wall ports after slots.
- **Wire (delta):** a wire may leave from or arrive at a wall port; what answers a wire may refuse its stream, with the new reason `wall`.
- The exit test: on the memory body and on the network body, a cell outside cannot reach a cell inside except through the holder's board, and a refused crossing stops at the refusing wall and is reported there.
- `scripts/check` and the hosted checks cover the new crate, including its builds for `wasm32-unknown-unknown` and `wasm32-wasip2` and the check that its dependency tree holds no network library.

The Python reference is not touched.

## Capabilities

### New Capabilities

- `wall`: a holder's `holds` and its wall ports' `admit`; held cells narrowed at the link to their holder and the cells beside them; every wall port answered by the wall, which judges, passes on and adds a hop; refusals said to the opener and reported at the wall; nesting; the same on both link bodies and on native and WebAssembly targets.

### Modified Capabilities

- `link`: an endpoint dials only the identities its caller listed, when it listed any.
- `cell`: admission read from the description (its `admit` field and the layers above), never from the caller's settings.
- `port`: the kind `wall`, its place in the standard order, answerers at wall ports, opening from a wall port; `admit` on `in` and `wall` entries with the reason `admit`; the call that rewrites it; a report of refusals.
- `plug`: `plug` and `default` on a wall port's entry; wall ports among the plugs of a description, after slots.
- `wire`: wall ports at either end of a wire; a receiving end refuses its stream with a reason, and the reason `wall`.

## Impact

- **Code:** new `rust/crates/conky-wall/`, one line in `rust/Cargo.toml`. In `conky-link`: `settings.rs` (the dial list, and whether the settings admit anyone), `memory.rs` and `network.rs` (the check before a dial, shared), `error.rs` (one error). In `conky-cell`: `cell.rs` (admission from the description, settings that admit refused), `description.rs` (the `admit` field). In `conky-port`: `port.rs` (the kind), `board.rs` (the order, prefix and `admit`), `answer.rs` (answerers at wall ports, the `admit` check, the report), `open.rs` (opening from a wall port), a rewrite of `admit`. In `conky-plug`: `plugs.rs`, `rewire.rs`, `error.rs`. In `conky-wire`: `send.rs` (opening on a wall port), `receive.rs` (a public refusal), `error.rs` (the reason `wall`). Tests and READMEs of each; every test that admitted by settings writes `admit` instead. No Python file changes.
- **Dependencies:** none from outside the workspace. `conky-wall` uses the five crates below it and, only if a wake signal is needed, `tokio` 1.54.1 with `sync`, already in the lock file.
- **Checks:** `scripts/check` gains `conky-wall` in its dependency-tree check and its two WebAssembly checks. The hosted Rust job runs the same. `python -m pytest -q tests/test_house.py` passes with the new names listed once each.
- **Docs:** a decision record, the vocabulary, a page at `docs/primitives/wall.md`, the pages of the link, port, plug and wire, the roadmap's built-so-far line, `docs/project/status.md`, the changelog.
- **Out of scope, said plainly.** A held cell's code is not confined: code that holds a cell's secret can open an endpoint with any settings, and an answerer is unconfined Rust code; the room (layer 6) holds that. Nothing is counted against a budget (layer 7). The holder decides by a plain list of identities; rules that judge a crossing arrive at layer 10. A held cell has no record of its own (layer 12). The wall between two theatres is the border (layer 15). A held cell runs on the same machine as the starter that knows its holder's description; holding a cell on another machine waits for the machine's layer (17). A failure further in that comes after `done` was written is reported at the walls concerned and not carried back: `done` from a wall port says the wall read every message, not that the cell beyond did. A held cell's narrowing is read when it is started. A refusal is reported to a function the caller gives and kept nowhere.
- **Unbuilt, target by target.** Host: everything in this change builds and is tested, on the memory body and on the network body on loopback. `wasm32-unknown-unknown` (the browser): the crate builds; walls run on the memory body with the memory home; the suite is not run inside a browser. `wasm32-wasip2` (a component): the crate builds; the link's network body does not build there, so walls run on the memory body; no test runs the crate as a component.
