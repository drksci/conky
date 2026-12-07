# Design

## Context

- The layers are built from the mesh up ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)): the link, the cell, how a cell joins (port, plug, wire, wall), then the room and the meter, then what a cell holds. This is layer 6, the room. It stands on the wall, the wire, the plug, the port, the cell and the link, and is tested with nothing above it.
- The plan's row for this layer: "The wall made real for a program: a cell's program half runs as a WebAssembly component and can reach only its ports. Start, call and stop a component as a cell; the kind of room used is said." Exit test: "A component that tries to read a file or open a socket is stopped. A guest written in a language other than Rust answers at its ports like any cell." It carries over the probe order of the Python reference's `model.py` as the fallback for native programs, "said to be unconfined when nothing holds them". Its line in the table of documents: "Reads, on the cell's document, which component is its program half and the interface it answers; reads the machine's local document for the kind of room."
- [Decision 0029](../../../docs/decisions/0029-autonomy-inside-limits-that-hold.md): reach only narrows down a space, and the runtime, not the actor, enforces it. The property this layer makes true for code: an actor reaches only what its page says it can reach. The Python reference starts a command provider in an empty temporary folder (`_run` in `src/conky/model.py`) and probes for the rooms `bwrap`, `docker` and `podman`, in that order (`PROBE.rooms`); it says nothing of confinement in the record.
- [Decision 0086](../../../docs/decisions/0086-a-cell-holds-cells-and-a-socket-in-its-wall-is-a-port.md) (the wall): "Code that holds a cell's secret can still open an endpoint with any settings, and an answerer is unconfined code. The room (layer 6) is where a held cell gets no other body than the one its holder hands in." Its forecast for this layer: "the room runs a held cell's program half as a component whose only body of the link is one its holder hands in, and changes neither `holds`, `admit`, the kind `wall`, the frame nor the first line of a stream." It is checked below.
- [Decision 0085](../../../docs/decisions/0085-an-output-is-wired-by-its-plug-and-a-message-carries-its-hops.md) (the wire): "rooms (layer 6) check a type"; "The type is the agreement, and the room checks the interface it names." Read below.
- [Decision 0083](../../../docs/decisions/0083-a-cell-declares-its-ports-in-its-description.md) weighed `wit-bindgen` for the port's types and did not take it: a port's type stays a label. [Decision 0082](../../../docs/decisions/0082-a-cell-is-a-key-with-a-name-kept-at-home.md): a description holds what a cell is and travels; where it runs (its secret, its addresses, whether it runs) stays on the machine.
- The plan, "What runs when nobody asks": the clock is a cell behind a port, in a room, and time arrives only as a write. "Already held. No ambient authority: a room reaches only its ports (layer 6)." Layer 11's exit test runs the kernel as one component in a room. Layers 16 and 22 put store drivers and connectors, userland in any language, in rooms.

## The idea, walked

The nine steps of `CLAUDE.md`, a line each.

1. **The image.** A sealed room with a hatch for each socket on the board, in a house whose porter already checks every door. The worker inside is handed each letter through its hatch and pushes replies out through another; there is no window, no telephone and no key to the front door, and a worker who tries the wall where a window would be is led out.
2. **The general case.** Running code you did not write against a stated interface, with every authority handed in and none lying about: an object-capability sandbox. A process in a seccomp jail, a browser tab, a plug-in host and a WebAssembly component are cases of it.
3. **Existing words.** Cell, port, board, input, output, plug, wire, message, hop, wall, description and default are in the vocabulary. Left over: the room itself, which is two fields on the description (`program`, `answers`), one field on the machine's local document (`rooms`), and one interface. Taking a message at an input and sending on an output are what an answerer and a wire already do; the room is what runs them.
4. **The natural gesture.** On the cell's page, write which program it runs and what that program answers; on the machine's own page, write which rooms it offers. Hand the program its letters and nothing else.
5. **Par.** The WebAssembly component model: a component reaches only what its imports name, and the host decides what fills each import. Wasmtime embeds it with typed bindings, fuel and per-store limits. Object-capability systems and the WASI design itself start every module with no ambient authority. All are stood on below.
6. **Who does it.** A character can choose a cell's program by writing its `program` line, once writes exist, and a machine's owner chooses its rooms by writing `rooms`. The runtime runs the room and decides nothing about what the program does.
7. **The trial.** The exit test on both bodies: a component that calls a filesystem or socket import is stopped and the report names the import; an echo component and a C guest built by the WASI SDK take a message and send it on with the right hops. The forecast for the next layer is at the end.
8. **How it is seen.** `cat description.md` shows which program a cell runs and what it answers. The starter's report says, per cell, `component`, `unconfined` or `none`, and one line for each refusal or stop, naming the import a stopped program reached for.
9. **The smallest step.** This change: the component room, its interface and its documents. It must not close off: budgets in fuel, memory and time (layer 7, with fuel already counted here); grants a page names for its program half, a folder, a host or a clock (a later layer, through `wasmtime-wasi`); native programs in the reference's probe order (the next change of this layer); the browser's own engine as a room (a later body); the kernel as one component (layer 11), which answers the same world; the program's bytes kept in a record or store (layers 8 and 16); the machine's local document as `marionette.md` (layer 17); a stopped cell restarted by reflex (layer 19).

In one sentence: a cell's page names its program by digest, the machine's page names its rooms, and the program runs in a component whose only imports are its own board.

## Goals / Non-Goals

**Goals:**

- Which component is a cell's program half, and what it answers, written in its description; which rooms a machine offers, written in the machine's local document.
- A program half reaches its board and nothing else, and one that reaches for anything else is stopped and named.
- Start, call and stop a component as a cell, through the wall, unchanged.
- The room used said for every start, and what cannot run here lowering the result without blocking it.
- A guest built by another language's own toolchain answering like any cell.
- The exit test on both link bodies; three targets; the engine behind a feature; a suite under five seconds warm.

**Non-Goals:**

- Budgets of fuel, memory or time (layer 7). A grant of a folder, a host, a clock or randomness to a program half. Native programs (the next change of this layer). The browser's own engine as a room. Caching compiled components. Storing a program's bytes (layers 8 and 16). Keeping the room used anywhere but the starter's report (layer 8).
- Checking a message's bytes against a port's type label: a type stays a label.

## Prior art

Read from the primary sources on 7 December 2026 where marked.

| What | What it does that is close | Used, and why |
|---|---|---|
| Wasmtime 51.0.1, `component::Linker` (docs.rs, read) | Defines host imports by name; `instantiate_pre` resolves and type-checks a component's imports before it runs; `define_unknown_imports_as_traps` "defines every import of the component that the linker lacks as a function that traps when called", and its source stubs an unknown resource type as a host resource with an empty destructor and names the fully qualified import in the trap's error. | Taken: `board` is the only import defined; every other import a component brings is a trap, so a component built by any toolchain instantiates and is stopped only if it calls what it was not given. The trap's error names the import for the report. |
| Wasmtime, `component::bindgen!` and `LinkerInstance::func_wrap_async` (docs.rs, read) | Typed bindings generated from a WIT folder; host imports may be Rust `async` functions, with the guest on a fiber, "suspended to block WebAssembly but not the host". `imports: { default: async }` and the same for `exports`. | Taken: `send` waits on a wire without blocking the caller's executor. The bindings are generated from `wit/room.wit`, so the file and the code cannot disagree. |
| Wasmtime, `Config::consume_fuel` and `Store::fuel_async_yield_interval` (docs.rs, read); "Interrupting Wasm" (docs.wasmtime.dev, read) | Fuel is "completely deterministic"; a store yields to its async caller every given number of fuel units. Epoch interruption is cheaper (about a 10% slowdown) but "based on wall-time", advanced by another thread. | Taken: fuel, with a yield every 10,000 units, so a stop reaches a component that never returns, with no clock and no thread. A new store starts with no fuel, so the room sets the most it holds; layer 7 sets budgets on the same counter. Epochs not taken: they need a clock the crate does not hold. |
| Wasmtime, `Store::limiter` and `ResourceLimiter` (docs.rs, read) | Bounds memories, tables and instances as they are created or grown. | Not used here: memory is layer 7's. The store is made in one place so the limiter is added there. |
| Wasmtime platform support (docs.wasmtime.dev, read) | Cranelift on x86_64, aarch64, s390x and riscv64; Pulley, an interpreter, "if you can compile Wasmtime for a Rust target"; no word on a browser host. | Cranelift taken for the host. Pulley not taken now: it is the fallback for a host with no Cranelift backend, and no such host is in the checks. Wasmtime is not built for either WebAssembly target. |
| `wasmtime-wasi` 51.0.1, `WasiCtxBuilder` (docs.rs, read) | WASI 0.2 for a component: by default no preopened folders, no environment and closed stdin, but the host's real wall and monotonic clocks, seeded randomness, and the socket interfaces present with each address checked. | Not taken by this change. Its defaults hand a component the clock and randomness, which the room does not give, and nothing here grants a folder or a host. Taken when a page first grants one, with each grant one interface linked. |
| The WebAssembly component model, explainer and WIT reference (read for the workspace's slots note of 23 November 2026) | A component "interacts only through" its imports and exports; a world is its contract. | Taken: the room's contract is one world, and the empty-but-for-`board` import list is the confinement. |
| `wasmi` (README, read) | A pure-Rust interpreter with fuel metering, `no_std`, and WASI preview 1. No component model is stated. | Not taken: without the component model the interface would be a hand-made ABI. A candidate body for a target where Wasmtime cannot build, if it gains components. |
| Wasmer (docs, read) | Capability sandboxes; a JavaScript SDK for the browser. No component model is stated for its Rust embedding. | Not taken, for the same reason; the browser's own engine is the browser's body. |
| The OCI image specification, descriptor digests (read) | `algorithm ":" encoded`; for `sha256`, `/[a-f0-9]{64}/`, upper case not allowed. | Taken: the form of `program`. A program is named by what it is, so a description travels and the bytes can come from anywhere and be checked. |
| The Python reference, `model.py` | `_run` starts a program in an empty folder; `PROBE.rooms` is `bwrap`, `docker`, `podman`. | Carried to the next change of this layer as the native order, ending in the empty folder said to be unconfined. Here, its gesture: the room used is said every time. |

## Decisions

### The contract

In outline. Names are settled in the code and the vocabulary.

| Call | Gives |
|---|---|
| `Program::of(description)` | The program a description names, its digest and the interface it answers, or none, or the error |
| `Program::digest_of(bytes)` | `sha256:` and the digest of the bytes |
| `name(cell, program)` | `program` and `answers` set, or removed for none, through `Cell::rewrite`, kept in the home |
| `Rooms::of(document)` | The rooms a machine's local document offers, in order, and the kinds skipped; `Rooms::default()` gives every kind this build has |
| `start(cell, holder, settings, open, answerers, onward, report, rooms, bytes)` | The cell started through the wall, every input answered by its program half when it runs; gives the life and the `Room` used |
| `Room { kind, line }` | `component`, `unconfined` or `none`, with one line that says it |
| `Said` | What the report is handed: the room used, a refusal at a wall (the wall's own `Refusal`), a message the program half refused, a program half stopped and why |

`holder`, `settings`, `open`, `onward` are the wall's, passed through unchanged, and `onward` also gives the plug settings and deadlines of the program half's sends. `start` refuses answerers for a cell that names a program, bytes that are not the program named, a component that does not answer the interface, and whatever the wall's start refuses. Everything returned is `Send` and `'static`. The crate starts no thread, runtime or program and holds no clock: the life the caller drives runs every call into the component.

### The documents

The cell `echo` below takes text at `take`, admitting one cell, and sends at `news`. Its program half is the component whose bytes have the digest shown (here the digest of no bytes, as in the spec's scenario).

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

The machine's local document, at this layer a document the starter reads from where it chooses and hands in as text; at layer 17, the machine's `marionette.md`, which enters no record:

```text
---
rooms:
- kind: component
---
```

What is added, and nothing else:

| Where | Key | Written form | Read by |
|---|---|---|---|
| cell description | `program` | `sha256:` and 64 lowercase hexadecimal characters, by the value rule (quoted, since it holds a colon). With `answers` and never without. No field: the program half is the starter's code. | The room, at start |
| cell description | `answers` | The interface the component answers, `conky:room/cell@0.1.0`, the only one at this layer, by the value rule (quoted). | The room, at start |
| machine's local document | `rooms` | A block sequence, one entry per kind in the order to try, each with `kind` once; no kind twice. Unknown keys of an entry are skipped, so a later kind can carry the program that makes it (a sandbox's path). A kind this layer does not build is skipped and said. No document or no field: every kind this build has. | The room, at start |

- **Named by what it is, not where it lies.** A path or a file name in the description would say where the program sits on one machine, which 0082 keeps out of a description. A digest says what the program is, travels with the description, and lets the bytes come from the starter now and from a record or a store later, each checked. Git's blob id was weighed: it is SHA-1, and the record layer's hashing is not built yet.
- **Two flat fields, not an entry.** The frontmatter module reads a field as a value or as a block sequence of entries. One program per cell is one value, and `answers` beside it is the second line a person reads. A program half made of several components is composition inside the component, not a list on the page.
- **`answers` though only one interface exists.** The interface is what a program and its cell agree on. Written down, a later version is chosen by a write, and a component built for another is refused at start by name rather than failing on its first message.
- **The room used is not written on the description.** It is where the cell runs, which differs per machine and per start, as addresses do. It is said to the starter, and written as an event from layer 8.
- **`rooms` on the machine's document, not the cell's.** The cell says what it needs (a component answering one interface); the machine says how it can meet that. A page that insists on a least room (the reference's slots note, "a page that insists wins") is a key a later change may add to the cell's description; nothing here closes it off.

### The interface

`rust/crates/conky-room/wit/room.wit`, the whole of it:

```wit
package conky:room@0.1.0;

/// What a program half reaches: its own cell's board, and nothing else.
interface board {
  /// One hop of a message, from one plug to the next, each written `<identity>/<port>`.
  record hop {
    from: string,
    to: string,
  }

  /// The cell's description as it is now, in its text form.
  describe: func() -> string;

  /// Sends `body` as one message on the output `port`, to where its plug names,
  /// and waits until the far end has read it.
  send: func(port: string, body: list<u8>) -> result<_, string>;
}

/// A cell's program half.
world cell {
  import board;
  use board.{hop};

  /// A message reached the input `port`, with the hops it took, first first.
  export take: func(port: string, body: list<u8>, hops: list<hop>) -> result<_, string>;
}
```

How a guest's ports map to the cell's board:

| Board | In the component | What the room does |
|---|---|---|
| An `in` port | `take(port, body, hops)`, `port` the input's name | Takes each stream the port layer lets through as a wire (`Receiver::holding_done`), calls `take` for each message in order, one call at a time for the cell, and writes `done` after the last succeeded. An error refuses the stream with `room`; a trap stops the cell. |
| An `out` port | `send(port, body)` | Opens a wire from the output with the plug settings in `onward`, sends one message, finishes, and gives success on `done`. The wire adds the hop from the output to its plug, as for any cell. The default and its reason come back as the error's text. |
| A `wall` port | nothing | Answered by the wall, as at layer 5. A guest neither takes nor sends there. |
| A `slot` | nothing at this layer | A slot is a byte stream opened where its plug names; no program half consumes one yet. |
| The description | `describe()` | The text form of the current description. This is how a program half reads the settings its cell's page holds. |

- **One message per `send`.** A wire per message costs a connection each time, and in return every send is answered (`done` or a reason), replugs take effect at the next send, and order holds because a send returns only after `done`. The meter or a later change may keep a wire open per output; the interface does not change.
- **Messages, not bytes.** A program half takes and sends whole messages with their hops, because the wire is the only way in or out of a cell that the layers below define for code, and a message is bounded (1,048,576 bytes), so a guest never has to stream.
- **No call at start, and no clock.** A program half is turned only by messages. Something that acts unasked, such as the clock, is a cell whose input is wired from a source of ticks; time arrives as a write, as the plan has it. A guest that needs to start work is sent a message.
- **`done` after `take`.** As a wall's `done` says the wall finished onward, a room's `done` says the program half took every message. A program half that sends to its own cell would wait on itself for ever, so `send` refuses a plug that names its own cell's identity at once. A cycle through other cells can still wait; the caller's deadline in `onward` bounds it, and layer 7's time budget bounds it properly.

### Nothing but the board

The linker defines `conky:room/board@0.1.0` and nothing else, then `define_unknown_imports_as_traps` for the component in hand. A component built by a real toolchain imports what its language's standard library may need (`wasi:cli/*`, `wasi:io/*`, `wasi:filesystem/*`, `wasi:random/*`, `wasi:clocks/*`); it still instantiates, and is stopped only if it calls one. The trap's error names the fully qualified import, and the room hands that to the report.

A program half therefore gets no file, socket, clock, randomness, environment, standard stream or endpoint, and holds no secret and no address. Its only way out is `send`, from its cell's endpoint, which the starter's `open` made and the wall narrowed. Calling a trapped import stops the whole cell rather than handing the guest an error, because the layer's exit test says such a component is stopped, and because layer 7 stops a cell past its budget in the same way: a stopped cell is one thing to supervise (layer 19).

### Starting, calling, stopping

1. `Program::of` reads the description. No program: the answerers handed in answer as at layer 5, and the room is `unconfined`.
2. A program: answerers handed in are refused. With no bytes, or no kind in `rooms` that this build runs, the room is `none`: the cell is started through the wall with no answerers, so its inputs are refused `unanswered` by the port layer, and the line says what is missing.
3. With bytes and the kind `component`: the digest is checked; an engine is made with the component model, async calls and fuel on; the component is compiled and pre-instantiated against the linker (a component that does not answer the world is refused here, naming what it lacks); a store is made with the most fuel it holds and a yield every 10,000 units; the instance is made.
4. The cell is started through `conky_wall::start` with an answerer at each `in` port that hands its messages to the instance, behind one asynchronous lock. The room is `component`.
5. Stop is the cell's own stop. Its life ends and drops what it was driving, including a call in progress, which yields at least every 10,000 units of fuel so the drop is reached; the instance and store go with it. A trap does the same from inside: the stream is refused with `room`, the report is handed the reason, and the cell is stopped. A cell started again gets a fresh instance.

### The forecast of 0086, checked

It held. The room starts a cell through `conky_wall::start` exactly as a caller of layer 5 does, so `holds`, `admit`, the kind `wall`, the frame and the first line of a stream are unchanged. The component holds no body of the link at all: it has no import that could open an endpoint, and its one way out is `send`, from the endpoint its holder's starter opened and the wall narrowed. "Only body of the link is one its holder hands in" is met more strictly than stated. What the forecast did not name changes: the wire gains the reason `room`, a delta that modifies none of its existing scenarios, as the wall's `wall` did.

### The type, read again

0085 said the room "checks the interface it names". It does: a component is checked against the world named by `answers` when it is pre-instantiated, and `send` and `take` are checked against the board's kinds. A port's type stays a label, compared for equality when a stream is opened and never checked against the bytes, as the port layer says. A typed body (a WIT type per port) was weighed: it would make the port's type a second schema language beside the page, which 0083 declined, and nothing consumes it yet.

### The deltas below

| Layer | What changes | Why it cannot be done here |
|---|---|---|
| Wire | A receiving end refuses its stream with the reason `room`; the opener's finish reads it back and its line says to read the receiving cell's report. | Only the wire writes and reads `refused: <reason>` on its stream. |

No other layer changes. The cell keeps fields from a layer above as written, so `program` and `answers` need nothing of it; the frontmatter module reads `rooms` with the calls it has.

### Three targets, stated per part

| Target | `conky-room` | The program half |
|---|---|---|
| Host, feature `wasmtime` | Builds whole; the suite runs on the memory body and on the network body on loopback | `component` when the machine offers it; `unconfined` for the starter's code; `none` with the reason otherwise |
| Host, no feature | Builds; the tests that need no engine run | `none` for a named program, saying to build with the feature; `unconfined` for the starter's code |
| `wasm32-unknown-unknown` (browser) | Builds with no feature; the engine is never built | `none` for a named program, saying this build has no room for components; `unconfined` for the starter's code. The browser's own engine (the WebAssembly JavaScript interface, with a component turned into a core module and its glue) is a later body behind the same contract. |
| `wasm32-wasip2` (component) | Builds with no feature | As in the browser. The crate is itself inside a room its host chose, which bounds the starter's code; the room it runs in is said by that host, not by this crate. |

The checks: `cargo check -p conky-room --target wasm32-unknown-unknown`, `cargo check -p conky-room --target wasm32-wasip2`, `cargo tree -p conky-room -e features,normal` holding no `wasmtime`, no `iroh` and no `tokio` feature beyond `sync`, `cargo test -p conky-room`, and `cargo test -p conky-room --features wasmtime`, added to `scripts/check` beside the wall's.

### Test components

- **WAT for every behaviour of the room.** Each test component is a few lines of the component text format, inline in the test, compiled by the `wat` crate 1.264 (a development dependency only; Wasmtime's own `wat` feature was not used, so the engine's dependency set stays as the feature `wasmtime` names it). Nothing binary is committed for them and each compiles in milliseconds. WAT is enough for these tests because the room sees only a component binary, and a WAT component exercises the canonical ABI (strings, lists, records, results, `cabi_realloc`) by hand, with no toolchain glue to hide a fault. A WAT test may declare a WASI-named import with the simplest type it likes: the trap is defined from the component's own declaration, so the name is what is tested.
- **One real toolchain, C.** WAT is not enough for the exit test's second half, because what differs in a real guest is what its toolchain adds: its allocator, its generated bindings, and the WASI imports it brings, which the room meets only as traps. The cheapest real one is C, with the component made by `wasm-tools` from a core module built by clang and `wasm-ld`: a few kilobytes, against megabytes for a Python or JavaScript guest, which carry an interpreter. The WASI SDK could not be fetched where this was built, so the guest uses no C library: it calls the WASI import `wasi:filesystem/preopens@0.2.0` `get-directories` directly, with bindings written by hand, which is the import a C library's `fopen` would meet first. The fixture (`tests/fixtures/echo-c.wasm`, 2,550 bytes, its digest recorded in the crate's README) is committed beside `echo.c` and `build.sh`, which names the tool versions it was built with and is run by hand where they are installed. Its `take` echoes on `news`, and its `file` calls the filesystem import, so the filesystem trap is met as a real guest meets it. A compiled Rust guest was weighed and is not the test: it is the language the host is written in.

### Dependencies

| Crate | Version | Licence | Where | Why | Weighed |
|---|---|---|---|---|---|
| `wasmtime` | 51.0.1, default features off; `runtime`, `cranelift`, `component-model`, `async` | Apache-2.0 WITH LLVM-exception | dependency, optional, feature `wasmtime`, host only | The component model with typed bindings, the unknown-imports trap, fuel and a yield interval, async host calls. The plan names it; nothing else found runs components. Its package count and cold build are measured in task 1.1 and recorded. | `wasmi` and Wasmer (no component model stated); Pulley in place of Cranelift (later, for hosts without a backend) |
| `wat` | 1.264.0 | Apache-2.0 WITH LLVM-exception | development only | Test components written as text | Committing binary fixtures for every test |
| `sha2` | 0.11.3, default features off | MIT or Apache-2.0 | dependency | The program's digest. Already in the lock file and in every layer's default tree through `ed25519-dalek`: no package is added. Approved by the owner on 7 December 2026, with `wasmtime`. | A digest of the project's own (a primitive written again); Git's SHA-1 blob id (weaker, and the record's hashing is unbuilt); `blake3`, in the lock file through `iroh` only, so not in the default tree |
| `conky-wall`, `conky-wire`, `conky-plug`, `conky-port`, `conky-cell` | workspace | MIT or Apache-2.0 | dependency | Starting through the wall, receiving and opening wires, the board, the description and its rewrite | |
| `conky-link` | workspace, default features off | MIT or Apache-2.0 | dependency | `Endpoint`, `Identity`, `Settings` | |
| `tokio` | none in the default tree | | | The lock that keeps one call at a time per cell is `src/component/engine/lock.rs`, a small lock of the standard library's `Mutex` and `Waker` that waits for a turn without a runtime. `tokio`'s `sync` was weighed and not taken: the lock is about a hundred lines, builds only with the feature `wasmtime`, and adds no feature to the tree. The wall below already brings `tokio` with `sync`, so the check on the tree is unchanged. | `tokio::sync::Mutex` |
| `conky-link` with `iroh`, `tokio` with its runtime | workspace, 1.54.1 | as above | development only | The suite on the network body, and deadlines in tests | |

Not taken: `wasmtime-wasi` 51.0.1, for the reason in the prior art (its defaults give a clock and randomness, and nothing here grants a folder or a host); it is taken with the first grant.

### Where the code and the tests live

`rust/crates/conky-room/`, added to the workspace's members, with `wit/room.wit`. One suite over the link's `Endpoint`, run on both bodies, as the wall's is, in `tests/common/suite.rs`, `tests/memory.rs` and `tests/network.rs`, which need the feature `wasmtime`. `tests/units.rs` holds the documents and needs no engine. `tests/no_engine.rs` holds the scenario of a build with no engine and is compiled only without the feature. The C fixture lives in `tests/fixtures/`. Each test carries the name of the scenario it holds; the crate's README has the table. The wire's new scenario is tested in `conky-wire`.

## What is left to later layers

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| 6, second change | Native programs in the reference's probe order: a kernel sandbox (`bwrap`), a container (`docker`, `podman`), and an empty folder said to be unconfined, as kinds in `rooms` | Skips those kinds and says so; a native program cannot be named |
| 7 Meter | Fuel, memory and time budgets on a room's store, narrowed by each holder | Fuel is counted from the most a store holds and only used to yield; memory grows to the engine's default limit; no time is counted |
| 8 Record | The room used, refusals and stops written as events; a program's bytes kept at a path | Said to the starter's report; bytes handed in by the starter |
| 11 Space | The kernel as one component in a room, answering `conky:room/cell` at its ports | The same world, used by test components |
| 16 Store | Store drivers in rooms, with a folder or a host granted by their page | No grant; `wasmtime-wasi` not taken |
| 17 Machine | `rooms` read from the machine's `marionette.md`, beside what else it offers | The starter hands in the local document's text |
| 19 Supervisor | A cell stopped by a trap restarted by reflex, within a budget | The cell stays stopped and the report says why |
| Later | The browser's own engine as a room; a cache of compiled components (derived data, keyed by digest); a page that insists on a least room | `none` in the browser; a compile per start; the first kind offered |

## Risks / Trade-offs

- **Wasmtime is heavy to build.** Fallback: it is built only with the feature `wasmtime`, never in the default tree or for a WebAssembly target; the hosted job caches it. Tripwire in task 1.1: if it does not build for the host with these features, or its cold build or package count is far beyond the plan's expectation, stop and report before anything is built on it.
- **An unknown resource type might not be stubbed for every import shape.** The source read stubs resources and nested instances; task 1.2 walks a resource-bearing WASI import by hand. Fallback: define the WASI resource types by name as host resources with no constructor.
- **A real toolchain's guest may call a WASI import at start.** It would be stopped at its first message, which the report names. Fallback: the C guest is built as a reactor that calls nothing at start (task 1.4); a guest that must call one waits for grants.
- **One message per `send` costs a connection.** Fallback: correct and answered now; a wire kept per output is a later change behind the same interface.
- **A cycle of program halves through other cells can wait for ever.** Fallback: the deadline source in `onward`; a send to its own cell refused at once; time budgets at layer 7.
- **A component can grow its memory to the engine's limit.** Fallback: none before layer 7; said in the status.
- **Fuel slows execution.** Measured as more costly than epochs; taken for determinism and because it needs no clock or thread. Fallback: the store is made in one place, so a later change can trade it for epochs advanced by the caller.
- **A stop drops a call in progress.** The instance and store are dropped with it and never reused. Fallback: a stopped cell gets a fresh instance at its next start.
- **The C fixture is a committed binary.** Fallback: its source, bindings and build script are beside it, its digest is in the README, it is under 2 MB, and every other test component is text.

## Decided under the owner's paradigms

Everything is a document, runs everywhere, mesh abstract, few parts.

1. **The program half is named by digest and interface on the cell's page, and the rooms by kind on the machine's local document.** Nothing about a room is set in code alone; what travels is what the program is, and where it can run stays on the machine.
2. **The engine is behind the feature `wasmtime`, off by default.** The default and WebAssembly builds bring in no engine; where no engine is built the contract holds with `none` or `unconfined`.
3. **Nothing but the board is given, and every other import traps.** No `wasmtime-wasi` until a page grants something.
4. **Fuel is on, with a yield interval, so stop works with no clock.** Layer 7 sets budgets on the same counter.
5. **Native programs are a second change of this layer.** They start an outside program, which the core does not do today, and they fail independently of the component room.
6. **Test components are WAT; one real guest is C.**

## Open questions for the maintainer

1. **`wasmtime` 51.0.1 behind the feature `wasmtime`.** Approved by the owner on 7 December 2026. Nothing is built without it beyond the documents and the `none` path.
2. **`sha2` 0.11.3 as a direct dependency** for the program's digest, approved by the owner on 7 December 2026. It adds no package: it is already built in every layer's tree. If declined, the alternative is a SHA-256 of the project's own, which this design does not recommend.
3. **Native programs in the core.** The second change of this layer starts `bwrap`, `docker` or `podman`, or a program in an empty folder, which the core's law ("the core starts no outside program") does not allow today. Either that law is narrowed by a decision (an outside program is started only inside a room the machine's document names, and an unconfined one is said), or native programs are a userland room behind the same contract. Recommendation: narrow the law, since the plan's row carries the probe order into this layer.

## The next forecast

The meter (layer 7) bounds a room's fuel, memory and time on its store, and a holder's budget narrows what it holds, and changes neither `program`, `answers`, `rooms`, the world `conky:room/cell@0.1.0`, nor how a stop ends a call. If it must change any of them, this cut was wrong.
