# Proposal

## Why

The cell (layer 1) is solid: a keyed, named thing that is kept at home, started and stopped as the same one, and that answers one fixed question. It closes every connection that is not on `conky/cell/1`, so nothing else can be said to it, and nothing says what it takes in or gives out. This change is the next layer, the port: a cell's board, the complete typed list of its sockets, declared where a cell says what it is and held at the cell's edge, so that nothing enters or leaves a cell except through a port ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)).

Building it showed that the cell's description, three lines of `field: value`, is the one self-description in the runtime that is not a document. Every actor in conky is a living Markdown page, and a page is how a thing describes and configures itself. A board written in a second small format beside that would lose the idea at the lowest layer that has anything to say. So the description becomes a document in the form of a page, and the board is a field of it.

## What Changes

This change belongs to layer 2, the port. Nothing above it is touched. Two things of the cell (layer 1) change because the port needs them, and they are a delta to the `cell` capability; nothing of the link changes.

- A new crate, `rust/crates/conky-port`, in the existing workspace. It depends on `conky-cell` and on `conky-link` with its network body left out, and is generic over the link's `Endpoint`.
- A port is a name, a kind (`in`, `out` or `slot`) and a type. A board is a cell's ports in the standard order, inputs, then outputs, then slots, each with a stable short name (`in0`, `out0`, `slot0`).
- The board is declared in the cell's description, in a field `ports`. What a cell exposes is read from its document. Code supplies only what answers at an input.
- A cell lists its ports to whoever is admitted and asks: the board is read from the description the cell already gives on `conky/cell/1`.
- One new protocol label, `conky/port/1`. A stream on it opens with one line naming a port and a type. The cell answers `ok` and hands the stream to what answers at that port, or refuses with a reason and its description, so the caller is told which ports exist.
- A cell started with its board accepts connections on `conky/cell/1` and `conky/port/1` only, and opens a port of another cell only from one of its own outputs.
- **BREAKING (cell):** a description's text form becomes a document in the form of a page: frontmatter between two `---` lines, then a Markdown body, in at most 4096 bytes. The line form of layer 1 is removed, not kept beside it. The folder home's file `description` becomes `description.md`. A folder home written by the layer 1 code is refused with an error that says the form, and is made again.
- **Cell:** a cell answers further protocol labels that a layer above registers, and lends that layer its endpoint to dial from. A stop that arrives while a cell is starting is no longer dropped: the start is refused and the cell is stopped.
- `scripts/check` and the hosted checks cover the new crate, including its builds for `wasm32-unknown-unknown` and `wasm32-wasip2`.

The Python reference is not touched.

## Capabilities

### New Capabilities

- `port`: a cell's board of typed sockets, declared in its description, listed to an admitted asker, and held at the cell's edge: a stream reaches an input by name and type or is refused with the board, on native and WebAssembly targets.

### Modified Capabilities

- `cell`: the description is a document in the form of a page and may carry fields a layer above declares and a body; the folder home keeps it as `description.md`; a cell answers further labels registered by a layer above and lends it its endpoint; a stop during a start is honoured.

## Impact

- **Code:** new `rust/crates/conky-port/`, one line in `rust/Cargo.toml`. In `rust/crates/conky-cell/`: `description.rs` (the document form), `home.rs` (the file name), `cell.rs` and `life.rs` (further labels, the lent endpoint, the stop during a start), `error.rs`, the tests named in `tasks.md`, the README. No change to `conky-link` and no Python file changes.
- **Dependencies:** one new crate, `saphyr` 0.4.1 (default features off), approved by the owner on 7 December 2026, in `conky-cell`, for reading frontmatter inside one module. `conky-port` uses `conky-cell` and `conky-link` (default features off), already in the workspace.
- **Checks:** `scripts/check` gains the two WebAssembly checks for `conky-port` and a check that its dependency tree holds no network library. The hosted Rust job gains the same.
- **Docs:** a decision record (the description is a document, the board is declared in it, the port protocol), a note on decision 0082 that its line form is replaced, the vocabulary, a page under `docs/primitives/`, the cell's page, the roadmap's built-so-far line, `docs/project/status.md`, the changelog, and one line of context in `openspec/config.yaml`.
- **Out of scope, said plainly.** Plugs, wires, walls, rooms and meters are layers 3 to 7 and none of them is here. A slot is declared and listed and nothing fills it. An output is not bound to a destination: the caller names the cell and the port each time. A stream is not framed into messages, carries no list of hops, and each open is a dial of its own. A type is a name compared for equality: the bytes on a stream are not checked against it. Admission is the link's, for the whole cell, not for each port. There are no cells inside a cell. What answers at an input is Rust code the caller gives, and nothing confines it. Nothing is counted or bounded beyond two fixed limits. The board is fixed when the cell is made, as the name is: changing it is a write, and writes arrive with the page.
- **Unbuilt, target by target.** Host: everything in this change builds and is tested, on the memory body and on the network body on loopback. `wasm32-unknown-unknown` (the browser): the crate builds; a cell with ports runs on the memory body with the memory home; the suite is not run inside a browser. `wasm32-wasip2` (a component): the crate builds; a cell with ports runs on the memory body where a caller drives it; the link's network body does not build there, so a component reaches other cells only when the room's layer adds a body the host hands in; no test runs the crate as a component.
