# Proposal

## Why

The link (layer 0) is solid: bytes pass between two endpoints that are each named by a key and proven to each other. Nothing yet stands on it. An endpoint has no name, no life beyond one opening, and nowhere to keep its key: the link takes 32 bytes from its caller and says that keeping them is the business of the layer above. This change is that layer, the cell: the one unit every later entity is a case of ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)). A cell is one keyed, named thing with a life of its own. It is made once, started, stopped and started again as the same one, and any cell that reaches it over a link can ask what it is.

## What Changes

This change belongs to layer 1, the cell. Nothing above it is touched, and nothing of the link changes.

- A new crate, `rust/crates/conky-cell`, in the existing workspace. It depends on `conky-link` with its network body left out, and is generic over the link's `Endpoint`, so one cell runs on either body.
- A cell has two halves. What it is, its description (its identity and its name), travels and is given to whoever is admitted and asks. Where it runs (its secret, its addresses, whether it is running) stays on the machine.
- A home keeps a cell between runs: its secret and its description. Two bodies behind one contract: a memory home that needs nothing, and a folder home of two small text files.
- A life: make, open, start, stop, start again. The identity and the name are the same after every stop and start.
- One question over the link, on the protocol label `conky/cell/1`: describe yourself. The asker checks that the description names the identity the link proved.
- The secret goes from the home to the link's endpoint and nowhere else: not into the description, an error, a debug form or any byte sent.
- `scripts/check` and the hosted checks cover the new crate, including its builds for `wasm32-unknown-unknown` and `wasm32-wasip2`.

Nothing is removed and no existing behaviour changes. The Python reference is not touched.

## Capabilities

### New Capabilities

- `cell`: one keyed, named thing with a life of its own. A description that travels, a home that keeps the secret on the machine, start and stop as the same one, and describing itself over a link to an admitted asker, on native and WebAssembly targets.

### Modified Capabilities

None.

## Impact

- **Code:** new `rust/crates/conky-cell/`, one line in `rust/Cargo.toml`. No change to `conky-link` and no Python file changes.
- **Dependencies:** no new crate. `conky-link` (default features off) and `tokio` 1.54.1 with its `sync` part, both already in the workspace's lock file. The tests use `tokio`'s runtime and `conky-link` with its `iroh` feature as development dependencies, as the link's own tests do.
- **Checks:** `scripts/check` already formats, lints and tests the whole workspace. It gains the two WebAssembly checks for `conky-cell` and a check that the crate's own dependency tree holds no network library. The hosted Rust job gains the same.
- **Docs:** a decision record, the vocabulary, a page under `docs/primitives/`, the roadmap's built-so-far line, `docs/project/status.md` and the changelog.
- **Out of scope, said plainly.** Ports, plugs, wires, walls, rooms and meters are layers 2 to 7 and none of them is here: a cell answers one fixed question and has no board of sockets, no slots, no typed messages, no cells inside it, no program half and no budget. A cell is not found by its name; the caller gives the identity and the addresses, as at the link. A name is fixed when the cell is made. Nothing restarts a cell that stops. Nothing prevents two processes from starting the same folder's cell at once. Keys are not rotated and nothing is signed.
- **Unbuilt, target by target.** Host: everything in this change builds and is tested. `wasm32-unknown-unknown` (the browser): the cell and the memory home build; the folder home is not built, since a browser has no file system, and the memory home stands in; the suite is not run inside a browser. `wasm32-wasip2` (a component): the cell and both homes build; the folder home works only where the host hands the component a folder, and that is not proven by a run at this layer; the link's network body does not build there, so a cell as a component runs on the memory body until the layer that runs components adds a body the host hands in.
