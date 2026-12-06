# Proposal

## Why

The plug (layer 3) is solid: what fills a slot is a name written on the slot's entry in the cell's own description, and a slot is opened where that name points with no destination in the call. An output is still bound to nothing: the caller names its destination each time, so the one kind of port meant to give something out cannot be wired by a write. Every stream carries bytes with no shape, so a cell that passes something on cannot say where it came from, and nothing tells one message from the next.

This change is the next layer, the wire: an output is wired by the same line that plugs a slot, and what flows along it is messages, framed on one stream, each carrying the list of hops it took ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md); [decision 0052](../../../docs/decisions/0052-wires-attach-to-port-boards-and-parents-broker-crossings.md), "every connection is a list of hops"). A wire is what two descriptions say, and its hops are data in each message, so nothing about a wire is set in code alone (principle 11, everything is a document).

## What Changes

This change belongs to layer 4, the wire. Nothing above it is touched. One layer below changes because the wire needs it, as a delta: the plug lets an output be plugged as a slot is. Nothing of the port, the cell or the link changes.

- A new crate of the workspace, `rust/crates/conky-wire`, the layer's own, depending on `conky-plug`, `conky-port`, `conky-cell` and `conky-link` with its network body left out. No third-party crate is added.
- **Plug (delta):** the key `plug`, and the key `default`, may stand on an `out` entry as on a slot's entry, in the same written form. Plugging, unplugging and re-plugging an output rewrite one line. Reading the plugs gives every output and every slot, outputs first. Opening a slot is unchanged and opens slots only.
- A running cell opens a wire on one of its outputs with no destination in the call: one stream on `conky/port/1`, with the port layer's first line unchanged, to where the output's plug names. An empty output, or a plug that cannot be opened, gives the output's default with the reason, and is never an error.
- An answerer at an input takes the stream it is handed as the receiving end of a wire. A stream not taken so stays bytes.
- A message is a body of up to 1,048,576 bytes and its hops. It is framed as a text head line, `message <hops> <length>`, one line per hop, and the body. Each crossing adds one hop, the output it left by and the input it reached; the receiving end checks the last hop against the proven opener and its own input; a message crosses at most 16 hops, so a loop of wires stops.
- A frame that is not one is refused with a reason (`malformed`, `hops`, `size`, `route`). Finishing a wire waits for the receiving end's `done`, so a finish that succeeds says every message was read. A cut wire is said at both ends.
- The exit test: the same two cells pass the same test on the memory body in one process and on the network body across a link.
- `scripts/check` and the hosted checks cover the new crate, including its builds for `wasm32-unknown-unknown` and `wasm32-wasip2` and the check that its dependency tree holds no network library.

The Python reference is not touched.

## Capabilities

### New Capabilities

- `wire`: an output wired by its plug to another cell's input; messages framed on one stream, each with its hops; the last hop checked, a limit of 16 hops, refusals with a reason, a finish that says every message was read, a cut said at both ends; the same on both link bodies and on native and WebAssembly targets.

### Modified Capabilities

- `plug`: an `out` entry holds `plug` and `default` as a slot's entry does; plug, unplug and replug apply to outputs; the plugs of a description list outputs and slots.

## Impact

- **Code:** new `rust/crates/conky-wire/`, one line in `rust/Cargo.toml`. In `rust/crates/conky-plug/`: `plugs.rs` (outputs read, `plug` and `default` refused on an `in` entry only), `rewire.rs` (outputs accepted), `open.rs` (the default's one line names the port, output or slot), `error.rs`, tests and README. No change to `conky-port`, `conky-cell` or `conky-link`, and no Python file changes.
- **Dependencies:** none from outside the workspace. `conky-wire` uses `conky-plug`, `conky-port`, `conky-cell`, `conky-link` (default features off) and, only if a wake signal is needed, `tokio` 1.54.1 with `sync`, already in the workspace's lock file.
- **Checks:** `scripts/check` gains `conky-wire` in its dependency-tree check and its two WebAssembly checks. The hosted Rust job runs the same. `python -m pytest -q tests/test_house.py` passes with the new words listed once each.
- **Docs:** a decision record (an output is wired by its plug; a message is a framed body with its hops), the vocabulary, a page at `docs/primitives/wire.md`, the plug's page, the roadmap's built-so-far line, `docs/project/status.md`, the changelog.
- **Out of scope, said plainly.** Walls, rooms and meters are layers 5 to 7 and none of them is here. A hop never crosses a wall: every hop runs from a port that faces out on one cell to an input of another at the same level. One output is wired to one input; fan-out is a cell with several outputs. Messages flow one way, from the output to the input; a reply is a wire the other way, or a slot's stream. Earlier hops are the sender's claim and only the last is checked: hops are not signed. A message is not acknowledged one by one; a finish confirms them all. A wire does not open again by itself after a cut. Two wires to the same cell use two connections. A type is a label, and a message's body is not checked against it. Whether an input answers with bytes or as a wire is chosen by its answerer in code: an input answered with bytes that is reached by a wire reads frames as bytes. Nothing is counted against a budget, and no message is kept in a history.
- **Unbuilt, target by target.** Host: everything in this change builds and is tested, on the memory body and on the network body on loopback. `wasm32-unknown-unknown` (the browser): the crate builds; wires run on the memory body with the memory home; the suite is not run inside a browser. `wasm32-wasip2` (a component): the crate builds; the link's network body does not build there, so a component reaches a wired cell only when the room's layer adds a body the host hands in; no test runs the crate as a component.
