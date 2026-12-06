# Design

## Context

- The layers are built from the mesh up ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)): the link, then the cell on it, then how a cell joins (ports, plugs, wires, walls), then the room and the meter, then what a cell holds (the record, pages, reflexes, spaces). This is layer 1. It stands on the link and is tested with nothing above it.
- The link ([the link](../../../docs/primitives/link.md), `openspec/specs/link/spec.md`) gives: an identity that is an ed25519 public key, an endpoint opened from 32 secret bytes, admission by identity, protocol labels, ordered streams, and failures that are said. It leaves two things to this layer by name: where a key is kept, and reading and writing one stream at once (its split halves).
- 0081 also decides that every entity is a cell with one contract and the lightest body that holds it. This layer is the contract's first clause: what every cell is before it has ports, a record or a room. At this layer a cell's body is a task or a process.
- [Decision 0020](../../../docs/decisions/0020-everything-is-somebody.md): everything is somebody. A cell has a name as well as a key, and what it says of itself reads as written by somebody.
- [Decision 0026](../../../docs/decisions/0026-it-always-works.md): every part has a default that needs nothing. Here that is the memory home on the link's memory body.
- The reference keeps private keys in a folder outside the vault (`--keys`, by default `~/.conky/keys`, `docs/reference/cli.md`), so that a vault travels alone and holds no private key. The home carries that law down: the secret is in the local half and never in what travels.

## The idea, walked

The nine steps of `CLAUDE.md`, a line each.

1. **The image.** A lodger with a name on the door. Knock and be told who lives there. The door key stays in the lodger's pocket. The lodger goes out and comes back, and is the same lodger.
2. **The general case.** A thing with a stable identity across runs that can say what it is: a host with a host key and a banner, a registered process, a service with a well-known description.
3. **Existing words.** Identity, secret, endpoint, connection, protocol label and admit are the link's. One new thing is left over, the cell, with a word for each of its halves: the description (what it is) and the home (where it is kept).
4. **The natural gesture.** Ask "who are you" and be told. Keep the key in a drawer and the name on a card: a folder with two small text files a person can read with `cat`.
5. **Par.** OpenSSH keeps a host's private key in a file only its owner can read and proves the host by it; Erlang gives every process an identifier and lets a name stand for it. Both are stood on below.
6. **Who does it.** Nobody above can: until pages exist no character can write anything, and a key must be kept before a cell can speak. This is the runtime's. What a character can do later (rename itself, say more of itself) is left room for and not built.
7. **The trial.** The exit test of this layer, and one forecast written before the next: layer 2 adds its ports under a protocol label of its own and changes neither the description's form nor `conky/cell/1`. If it has to change either, this cut was wrong.
8. **How it is seen.** Two terminals, each a cell, each printing the other's description; and the home, read with `cat`.
9. **The smallest step.** This change. It must not close off: other protocol labels on the cell's endpoint (layer 2), a link body a host hands to a component (layer 6), the description being shown by a page (layer 9), and the same key signing a history (layer 8).

In one sentence: a cell is a key with a name, kept at home, that says what it is to those it admits and is the same cell every time it is started.

## Goals / Non-Goals

**Goals:**

- One unit, generic over the link's bodies, with an identity and a name that survive a stop and a start.
- A home with a body that needs nothing and a body a person can read.
- One question over the link, and an asker that does not trust the answer beyond what the link proved.
- The secret never leaves the home and the endpoint.
- The crate builds for the three targets with no network library, and its suite runs in under five seconds warm.

**Non-Goals:**

- Ports, plugs, wires, walls, rooms and meters (layers 2 to 7). A cell has no board, no slots, no typed messages, no cells inside it, no program half and no budget.
- A second question. What else a cell can be asked is the port layer's.
- Finding a cell by its name, a registry, or names that are unique. The caller gives identity and addresses, as at the link.
- Restarting a cell that stopped or failed, and deciding which cells run. That is the supervisor's layer.
- Renaming, key rotation, signing, and any history of what a cell was.
- A guard against two processes starting one folder's cell at the same time.
- Running the suite inside a browser or a component. This layer proves that those targets build.

## Prior art

Read on 6 December 2026 unless said otherwise. Versions are the newest stable on crates.io that day.

| What | What it does that is close | Used, and why |
|---|---|---|
| Erlang processes (the reference manual, "Processes") | Every process has an identifier; a name may be registered for it; a restarted process is a new process with a new identifier, and the name is what stays. | The mechanism is taken in part: a name is a label beside the identity. The opposite choice is made on purpose for restarts: here the identity is a key, so a cell started again is the same cell. No dependency. |
| Akka actor references and paths (the "Actor References, Paths and Addresses" page) | An actor re-created at the same path is a new incarnation, and old references do not reach it. | Not used. It states the problem this layer avoids: an address is where a thing sits, so the cell's addresses are kept out of what it is, and the key is the reference. |
| `ractor` 0.16.6, `kameo` 0.22.2, `actix` 0.13.6, `xtra` 0.6.0 (READMEs of the first two; crates.io for all) | Actors as tasks with typed mailboxes, supervision trees, registries; `ractor_cluster` and kameo add their own distribution. | Not taken. Each brings mailboxes, typed messages and supervision, which are the port, wire and supervisor layers and are to be specified there; each fixes Tokio's runtime inside the library, which this crate must not start; none names an actor by a key or keeps an identity across processes; their clustering would stand beside the link, not on it. What is taken is ractor's stated point that an actor needs no system to be spawned first: a cell is a value. |
| WebAssembly component model, resources and handles (the Explainer, "Importing resource types") | A resource is reached only through an `own` or `borrow` handle; what it is stays behind an interface. | Not used here, and not closed off. It is the room's contract (layer 6) and may be the port layer's types. A handle is valid inside one component instance, and a cell must be the same cell across processes, so the identity cannot be a handle. |
| Cap'n Proto RPC (the RPC page, levels 1 and 2) | A reference to an object is a capability; level 2 saves a capability as a token and restores it on a new connection. | Not used. The restore-on-a-new-connection idea is what the key already gives: an identity is dialled again after a restart with no token to keep. Its schema language and message format are more than one fixed question needs, and typed calls belong to the port layer. |
| OpenSSH host keys (from the manual pages, not read again that day) | A private key in a file readable by its owner only; the public key is what others hold. | The convention is taken for the folder home: mode `0600` on the secret. Its key file format is not, since reading it needs a crate (`ssh-key`, accepted for the record's layer), and 64 hexadecimal characters are the link's own text form for 32 bytes. |

Nothing found does this layer's job on the link as it is, and the layer is small: no new crate is taken.

## Decisions

### The contract

In outline. Names are settled in the code and the vocabulary.

| Call | Gives |
|---|---|
| `Description::from_text`, `description.to_text()`, `.identity()`, `.name()` | A description and its text form |
| `Cell::make(home, name, secret)` | A stopped cell, kept in the home |
| `Cell::open(home)` | The stopped cell a home holds |
| `cell.identity()`, `cell.name()`, `cell.description()` | What it is |
| `cell.start(settings, open)` | The cell's life, a future the caller drives. `open` is how the caller opens an endpoint of the body it chose from the secret and the settings |
| `cell.addresses()`, `cell.is_running()` | Where it runs |
| `cell.ask(identity, addresses, within, deadline)` | From a running cell: the description of another |
| `ask(endpoint, identity, addresses, within, deadline)` | The same from any endpoint of the link |
| `cell.stop()` | The endpoint closed, the life ended |
| `MemoryHome::new()`, `FolderHome::at(path)` | The two homes |

A cell is generic over the link's `Endpoint`, so the memory body and the network body are used through one code path, and a body written later (one a host hands to a component) needs no change here. The body is chosen by the caller in `open`, as it is chosen by type at the link. The link's `Settings` are passed through: the cell adds the label `conky/cell/1` and changes nothing else, so admission is the link's own and "nobody by default" is inherited, not written again.

Everything the contract returns is `Send` and `'static`, as at the link, so a caller can spawn a cell's life on a multi-thread runtime or await it as the whole of a process. That is what "its body is a task or a process" means at this layer: the cell is the same value, and the caller decides what drives it.

### Two halves

What a cell is, is its description: the identity and the name. It is the half that travels. Where it runs is the local half: the secret, the addresses, running or stopped. Addresses are kept out of the description on purpose. A thing is what it carries, not where it sits, and a description that held an address would change every time the cell was started.

The name is a label for people and characters. It is not unique and is not used to find a cell. It is fixed when the cell is made, because a change to what a cell is will be a write judged by rules and kept in a history, and neither exists below layer 8.

### The description's form

Lines of `field: value`, the first being `cell: 1`:

```text
cell: 1
identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
name: ada
```

It is the form a person would write on a card, it is read and written with the standard library alone, and a reader skips fields it does not know, so a later layer adds a line without a new version. The number after `cell` changes only if the meaning of an existing field does. The limit of 4096 bytes bounds what an asker reads from a stranger.

Alternatives weighed. JSON: needs a parser crate or a hand-written one with escaping, for two fields. A binary form (CBOR, the component model's canonical ABI, a Cap'n Proto message): not readable in the home with `cat`, and each needs a crate. The frontmatter of a page: it is where this is headed, and the line form is chosen so that a page can show it later, but page grammar is layer 9 and nothing here claims to be YAML.

### The home

A contract of three calls: whether a cell is kept, keep one (refusing to overwrite), and give back the one kept. Two bodies.

- **Memory home.** A value. It needs nothing and builds everywhere. A cell made in it lives as long as the value does, which is enough to stop and start it as the same one inside a process and is the body for the browser.
- **Folder home.** A folder the caller names, holding `secret` and `description`. The secret is written first, with `create_new` so that an existing one is never overwritten, and on Unix with mode `0600` through the standard library's `OpenOptionsExt`. The description is written last, so a making that was interrupted leaves a home that opens to an error naming the missing file, never to a cell with the wrong name. On other systems the file takes the folder's permissions, and the page for this layer says so.

The home is not the store of layer 16 and takes nothing from it: it keeps 32 bytes and a card, and has no notion of paths, versions or data.

Opening checks that the description's identity is the secret's. The two files are redundant on purpose: the description is what travels and can be read by a person, and the check catches a folder put together from two cells.

### The question

The protocol label is the question. A connection for `conky/cell/1` asks nothing else, so there is no request to parse: the asker opens a stream and finishes it without writing (the link announces a stream by its first write or by finishing it), and the cell writes its description to that stream and finishes. The cell then waits on the connection for another stream or for its close, so an asker may ask again on the same connection, and the asker is the one who closes, after it has read, so that a close is never mistaken for a loss.

The asker checks three things before it returns a description: the size, the form, and that the identity written is the identity the link proved. The last is the one that matters. The link has already proven who answered; the description is only believed about the name.

`within` is the link's time allowed to a dial. `deadline` is a future the caller supplies, as with the link's `read_within`, and the whole ask is raced against it, so the cell needs no clock and a cell whose life nobody drives is reported as time running out. The link's errors keep their meaning: `Refused` (not admitted), `NothingAnswered`, `WrongEndpoint`, `ProtocolRefused` (reported as "not a cell that speaks `conky/cell/1`"), `LinkLost`, `TimedOut`.

The cell's life is the only place connections arrive on its endpoint. At this layer it knows one label. How further labels are answered is the port layer's to add, and the accept loop is written so that adding one is an addition there and not a change here.

### One asker does not hold up another, without a runtime

The life is one future. Inside it, each admitted connection is answered by its own small future, and the life polls them together with the accept: a list of boxed futures polled in turn, in safe code, with no crate (`futures` is not taken for one combinator, and `tokio`'s task set needs its runtime). At most 32 connections are held at once; a caller past that waits unaccepted at the link until one closes. The number is a constant of this layer and is held by a unit test. Bounding what a cell spends is the meter's layer, and the constant is the stand-in until then.

Stopping is a signal the life hears between polls (`tokio::sync::Notify`, already in the tree): it closes the endpoint, which ends every held connection, and the life returns.

### The secret

The secret is read from the home when the cell starts, handed to `open` by reference to make the endpoint, and dropped. The cell has no call that returns it. The test for "never sent" wraps the memory body in a test-only body that records every byte written to any stream and searches the record for the 32 bytes and for their hexadecimal text. The same search is run over every error and debug form the suite produces.

### Three targets, stated per part

| Target | The cell and the memory home | The folder home | Link body under it |
|---|---|---|---|
| Host (Linux, macOS, Windows) | Build and run the suite | Builds and runs the suite; mode `0600` on Unix only | Memory, and the network body on loopback in the tests |
| `wasm32-unknown-unknown` (browser) | Build; run where a caller drives them | Not built: no file system. The memory home stands in | Memory. The network body builds there and reaches nobody without a relay, as the link states |
| `wasm32-wasip2` (component) | Build; run where a caller drives them | Builds; works where the host hands the component a folder; not proven by a run here | Memory, until the room's layer adds a body the host hands in |

A fresh secret is the link's `Secret::generate`, native only. On the WebAssembly targets the caller supplies the 32 bytes, as at the link.

The checks: `cargo check -p conky-cell --target wasm32-unknown-unknown` and `cargo check -p conky-cell --target wasm32-wasip2`, with no feature flag, and `cargo tree -p conky-cell -e features,normal` holding no `iroh` and no `tokio` feature beyond `sync`.

### Dependencies

No new crate. For the record, what the crate uses:

| Crate | Version | Licence | Where | Why |
|---|---|---|---|---|
| `conky-link` | workspace, default features off | MIT or Apache-2.0 | dependency | The contract the cell stands on. With its default features off it does not build `iroh` |
| `tokio` | 1.54.1, `sync` | MIT | dependency | The stop signal. Already built for `conky-link` with exactly this feature |
| `conky-link` with `iroh` | workspace | MIT or Apache-2.0 | development only | The two-process test runs on the network body |
| `tokio` | 1.54.1, with `rt`, `rt-multi-thread`, `macros`, `time` | MIT | development only | The test runtime, as in the link's tests |

Weighed and not taken: an actor crate (see prior art); `futures` 0.3 for `FuturesUnordered` (one combinator, written in about fifty lines instead); `serde` and a format crate for the description (two fields); `tempfile` for the folder tests (the standard library's temporary folder and the test's own name are enough). If the hand-written poll list proves wrong or slow under review, `futures-util` is the fallback, and taking it is a new part that waits for the maintainer's approval.

### Where the code and the tests live

`rust/crates/conky-cell/`, added to the workspace's members. One suite is written over the link's `Endpoint` trait and run against the memory body and the network body, as the link's is. The two-process scenarios start the test binary again as a child, as the link's `addresses_are_handed_to_a_second_process` does. The network body's tests are skipped with one line where loopback cannot be bound. The crate's README has the table of which test holds which scenario.

## Risks / Trade-offs

- **The contract is drawn before anything uses it.** No fixture exists for this layer and the port layer is not specified. The forecast in step 7 is the tripwire: if layer 2 must change the description's form or the label, this layer's spec is opened again before layer 2 is built. Fallback: the version number in `cell: 1` and in the label.
- **A line format of the project's own.** Small, and one more thing to keep. Fallback: when pages arrive, the description is shown by a page and this form remains only as what crosses the link.
- **Two processes can start one folder's cell.** Both would hold the same identity, and a dial would reach whichever answered. Not prevented here. Fallback when it matters, before the supervisor's layer: a lock on the folder with the standard library's `File::try_lock`, added as a requirement with its own scenario.
- **An admitted asker can hold a connection open.** Thirty-two of them stop a cell answering anyone else. Admission is the guard at this layer and the meter is the real one. Fallback: the caller stops and starts the cell, which closes every connection.
- **A life that is dropped without a stop.** The cell still reads as running until `stop` is called, and `stop` then closes the endpoint. Stated on the layer's page. Fallback: none is needed for correctness; a start is refused until the stop.
- **Mode `0600` is Unix only.** On Windows the secret takes the folder's permissions. Stated on the layer's page. Fallback: the caller names a folder only its user can read.
- **The folder home as a component is unproven.** It builds for `wasm32-wasip2` and no test runs it there. Fallback: the memory home, which needs nothing.
- **Development dependencies may leak into the WebAssembly checks.** `conky-link` with `iroh` is a development dependency, and `iroh` does not build for `wasm32-wasip2`. Cargo's resolver keeps development features out of a plain `cargo check -p`, and the first task proves that by hand before anything is built. Fallback: the two-process test moves to a test crate of its own.
- **The asynchronous contract carries up.** Everything that touches a running cell is asynchronous. The pure layers (the record, pages, rules) do not depend on this crate and are not affected.
