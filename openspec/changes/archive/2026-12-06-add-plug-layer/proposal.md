# Proposal

## Why

The port (layer 2) is solid: a cell declares its board of named, typed sockets in its description, a stream reaches an input by name and type or is refused with the board, and a cell opens another cell's port only from one of its own outputs. A slot, the third kind of port, is declared and listed and nothing fills it. Every destination is still named by the caller in code, each time, so nothing can be put between two cells without changing one of them.

This change is the next layer, the plug: what fills a slot is a name written on the slot's entry in the cell's own document, so a slot is plugged, unplugged and re-plugged by rewriting one line of that document, and whoever may write the document may rewire the cell ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md); "plug, unplug, replug: every connection is a name on a page, so whoever may write the page may rewire it"). Every slot has a default that needs nothing ([decision 0026](../../../docs/decisions/0026-it-always-works.md)).

## What Changes

This change belongs to layer 3, the plug. Nothing above it is touched. Two layers below change because the plug needs them, each as a delta: the cell gains a rewrite of its description, and the port lets a cell open from a slot and refuses with the description as it is now. Nothing of the link changes.

- A new crate of the workspace, `rust/crates/conky-plug`, the layer's own, depending on `conky-port`, `conky-cell` and `conky-link` with its network body left out. No third-party crate is added.
- A plug is a cell's identity and one of its ports, written as the value `<identity>/<port>`. It is kept on the slot's entry in the `ports` field as the key `plug`, beside the key `default`, whose one value at this layer is `none`. The form of the `ports` field and the first line of a stream do not change, as decision 0083 forecast.
- Plug, unplug and replug are rewrites of the cell's description that change only the slot's `plug` line. They are kept in the cell's home before they return, are allowed while the cell is stopped or running, and change no port.
- Every slot is known as plugged or empty, read from the description by whoever holds it or asks for it.
- A running cell opens a slot with no destination in its call: the stream goes where the slot's plug names, from the cell's own endpoint, with the slot's type. A replug takes effect at the next open. An empty slot, or a plug that cannot be opened, gives the slot's default with the reason, and never an error.
- Where a plugged cell runs is not written in the description: the caller's plug settings give the addresses for an identity, and by default give none.
- **Cell:** a description is rewritten through its cell, one rewrite at a time, keeping `cell`, `identity` and `name`; the folder home replaces `description.md` whole; a running cell gives the rewritten description to the next asker. A cell keeps the same description across stops and starts unless it was rewritten. `Cell::description` gives the description by value. The arguments of a dial (`identity`, `addresses`, `within`) are folded into one value, `Dial`, used by `ask`, `Cell::ask` and `Cell::dial`.
- **Port:** a running cell opens another cell's port from one of its own outputs or slots. A refusal carries the description as it is when the stream is refused. `ports_of`, `open` and `open_from` take a `Dial` in place of three arguments.
- `scripts/check` and the hosted checks cover the new crate, including its builds for `wasm32-unknown-unknown` and `wasm32-wasip2` and the check that its dependency tree holds no network library.

The Python reference is not touched.

## Capabilities

### New Capabilities

- `plug`: what fills a cell's slot, written on the slot's entry in the cell's description; plug, unplug and replug as rewrites of that document; every slot known as plugged or empty; a slot opened where its plug names, with a default that needs nothing, on native and WebAssembly targets.

### Modified Capabilities

- `cell`: a description is rewritten through its cell and kept whole in its home; a running cell gives the rewritten description; the same description across stops and starts unless rewritten.
- `port`: a cell opens from an output or a slot; a refusal carries the description as it is when refused.

## Impact

- **Code:** new `rust/crates/conky-plug/`, one line in `rust/Cargo.toml`. In `rust/crates/conky-cell/`: `cell.rs` (the rewrite, the shared current description, `Dial`), `description.rs` (a further field replaced), `frontmatter.rs` (one key of one entry set or removed, every other byte kept), `home.rs` (a home rewrites the description), `life.rs` (answers with the current description), `ask.rs`, `error.rs`, tests and README. In `rust/crates/conky-port/`: `open.rs` (`Dial`, opening from a slot), `answer.rs` (the current description in a refusal), tests and README. No change to `conky-link` and no Python file changes.
- **Dependencies:** none from outside the workspace. `conky-plug` uses `conky-port`, `conky-cell`, `conky-link` (default features off) and, only if a wake signal is needed, `tokio` 1.54.1 with `sync`, all already in the workspace's lock file.
- **Checks:** `scripts/check` gains `conky-plug` in its dependency-tree check and its two WebAssembly checks. The hosted Rust job runs the same.
- **Docs:** a decision record (what fills a slot is a name on the slot's entry; a description is rewritten through its cell), the vocabulary, a page at `docs/primitives/plug.md`, the cell's and the port's pages, the roadmap's built-so-far line, `docs/project/status.md`, the changelog.
- **Out of scope, said plainly.** Wires, walls, rooms and meters are layers 4 to 7 and none of them is here. An output is still bound to nothing: the caller names its destination each time. A plug names one cell by its identity, not by a name a person chose: names that reach a key are the reach's layer (13). A stream through a slot is bytes, carries no list of hops, and each open is a dial of its own. Admission is unchanged: a plugged cell answers only if its own caller admitted the opener. A type is not checked against the bytes. A rewrite is not a signed event and keeps no history: it replaces the document in the home, and writes with history arrive with the record and the page (layers 8 and 9). A person who edits `description.md` by hand while the cell runs is read at the next open of the cell, not before. Nothing judges who may rewrite: until rules exist (layer 10), whoever holds the cell in code may.
- **Unbuilt, target by target.** Host: everything in this change builds and is tested, on the memory body and on the network body on loopback. `wasm32-unknown-unknown` (the browser): the crate builds; plugging, rewriting and opening a slot run on the memory body with the memory home; the suite is not run inside a browser. `wasm32-wasip2` (a component): the crate builds, and both homes rewrite; the link's network body does not build there, so a component reaches a plugged cell only when the room's layer adds a body the host hands in; no test runs the crate as a component.
