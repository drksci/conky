# Design

## Context

- The layers are built from the mesh up ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)): the link, the cell, then how a cell joins (port, plug, wire, wall), then the room and the meter, then what a cell holds. This is layer 3, the plug. It stands on the port, the cell and the link, and is tested with nothing above it.
- The port ([decision 0083](../../../docs/decisions/0083-a-cell-declares-its-ports-in-its-description.md), `openspec/specs/port/spec.md`) gives a board declared in the `ports` field of the cell's description, a document in the form of a page; three kinds, `in`, `out` and `slot`; one label, `conky/port/1`, whose first line names a port and a type; and a reader that skips a key of an entry it does not know. A slot is declared and listed, refused with `kind` when opened, and filled by nothing.
- 0083 made a forecast to test its own cut: the plug layer names what fills a slot in the same document, by a key added to a port's entry or by a field of its own, and changes neither the form of the `ports` field nor the first line of a stream. This design adds two keys to a slot's entry and changes neither, so the forecast holds.
- The cell ([decision 0082](../../../docs/decisions/0082-a-cell-is-a-key-with-a-name-kept-at-home.md) as amended by 0083, `openspec/specs/cell/spec.md`) keeps its description in its home, gives it on `conky/cell/1`, and keeps every field it does not know byte for byte through the one frontmatter module, `conky_cell::frontmatter`. Its description is fixed when it is made. 0082 and 0083 said changing it is a write and writes arrive with the page. The plan's table of documents (principle 11, "everything is a document") says of this layer: "Reads and writes what fills each slot and its default: a key on the slot's entry in `ports` or a `plugs` field of the same document. Re-plugging rewrites that line." So a rewrite of the description, before writes with history exist, is the one new thing the cell must give.
- [Decision 0052](../../../docs/decisions/0052-wires-attach-to-port-boards-and-parents-broker-crossings.md): every connection ends on a socket of a board. [Decision 0059](../../../docs/decisions/0059-ports-are-bright-labelled-blocks-on-paired-boards.md): every port is shown, plugged in or not. [Decision 0026](../../../docs/decisions/0026-it-always-works.md): every optional part has a default that needs nothing, tried last in a stated order, and a missing part lowers the result and says so.
- The owner's frame, from the plan: "plug, unplug, replug: every connection is a name on a page, so whoever may write the page may rewire it". The reference's design notes add the trial: the middleman, put between a source and a consumer by two writes and taken out again, with nothing else changing. They also name the failure: "any connection the runtime makes for itself and does not write down as a name on a page".

## The idea, walked

The nine steps of `CLAUDE.md`, a line each.

1. **The image.** A telephone switchboard: each line ends in a jack on the board, and the operator connects a call by moving one cord from one jack to another. Neither caller rewires a telephone. A jack with no cord gives the dial tone, which needs nothing.
2. **The general case.** Late binding by name: the user of a thing names a need, and a record kept outside the user says what answers it, so changing the record changes the answer. A symbolic link, a DNS record and a service selector are cases of it.
3. **Existing words.** Cell, description, port, slot, type, identity, answerer, admit and default are in the vocabulary. One new thing is left over: the plug, an identity and a port written on a slot's entry. Rewriting a description is the cell's, as the layers below already said it would be.
4. **The natural gesture.** Write the name of who answers beside the socket, on the card that already lists the sockets; to re-point, cross it out and write another. `ln -sf` is the same gesture.
5. **Par.** Kubernetes re-points a Service by a write to its selector, and the WebAssembly component model fills a component's imports from outside it. Both are stood on below.
6. **Who does it.** A character could, once it can write its own page: plugging is a rewrite of a document and nothing more, so the runtime gives the rewrite and the reading, and nothing that decides what to plug.
7. **The trial.** The exit test: the middleman, put in by two plugs and taken out by a replug and an unplug, with neither end's code changed. And one forecast for the next layer: the wire binds an output, and frames messages with their hops, on what the plug already wrote, adding keys to an entry and changing neither the `plug` key nor the first line of a stream. If it has to change either, this cut was wrong.
8. **How it is seen.** `cat description.md` shows each slot and the line that says what fills it. In two terminals: plug a slot, and the next stream from that cell arrives at the new place; unplug it, and the cell says its slot is empty and gives the default.
9. **The smallest step.** This change. It must not close off: an output bound by the same gesture (layer 4), a crossing through a holder's wall to a slot inside it (layer 5), a component's import filled by a plug (layer 6), a plug that names a peer's name in place of an identity (layer 13), a provider or a store behind a slot (layers 16 and 20), and the rewrite becoming a signed write judged by rules (layers 8 to 10).

In one sentence: what answers at a slot is a name written on the slot's line of the cell's own page, so moving that name is the whole of rewiring, and a slot with no name gives a default that needs nothing.

## Goals / Non-Goals

**Goals:**

- A plug that is a name in the cell's document, and nothing in code.
- Plug, unplug and replug as rewrites of one line, kept in the home, made while the cell runs.
- A slot opened with no destination in the call, so the document is the only place its destination is said.
- A default for every slot that needs nothing, and a plug that fails lowering the result to the default and saying so.
- The middleman, on both bodies.
- Three targets with no network library, a suite under five seconds warm, and no dependency from outside the workspace.
- The many arguments of the port's `open` and `open_from` folded into one value, as a reviewer asked.

**Non-Goals:**

- Binding an output, messages, hops, reusing a connection, one test for in-process and across a link (layer 4).
- Plugging into a cell inside another, and allowing a crossing per socket (layer 5).
- Confining what answers, and checking bytes against a type (layer 6).
- Counting what a plugged stream spends (layer 7).
- History of a rewrite, a signed write, and rules on who may rewrite (layers 8 to 10).
- Finding a cell by a name a person chose, and finding its addresses by itself (layer 13).
- Many cells behind one slot, or a choice among them.
- A default other than `none`.

## Prior art

Read from the projects' own documentation as known on 7 December 2026; none of it was fetched again for this change, and none is a dependency. A design decision that turns on one of them is to be checked against its primary source by the session that decides.

| What | What it does that is close | Used, and why |
|---|---|---|
| Dependency injection containers (Spring's application context, Guice modules, .NET's `IServiceCollection`) | A component declares what it needs; configuration outside it says what fills each need; the component's code does not change when the filling does. | The split is taken: the slot is the declared need, the plug is the configuration, and it lives outside the code. Not taken: filling a need by searching for something of the right type. That is a connection the runtime would make for itself and write down nowhere, which the design notes name as the one thing that breaks rewiring. A plug names exactly one cell, in the document. |
| Erlang/OTP: supervisor child specifications and registered names | A child specification is data (`id`, `start`, `restart`, `type`) naming what to start; a process is reached by a registered name, so a restarted process is reached at the same name. | The idea of reaching by a stable name rather than by where a thing runs is taken: a plug names an identity, never an address. Restart and supervision are not here; they are the supervisor's layer (19). |
| systemd socket activation (`systemd.socket`) | A socket unit, a document, holds the listening end; the service behind it is started, stopped or replaced and clients keep the same address. | The property is taken: the connection point is declared in a document and outlives the thing behind it. File descriptors handed to a service and starting on demand are not taken; starting is the supervisor's. |
| The WebAssembly component model: imports, and composition with tools such as `wac` | A component declares imports by interface; the host or a composition links each import to another component's export; the component cannot reach what it does not import. | The mapping is the same one: a slot is an import, a plug links it to another cell's input. Not taken: linking only when a component is instantiated, with structural types. Here a slot is re-pointed while the cell runs, and a type is a label until the room (layer 6) can check an interface named by the same label. |
| Kubernetes Service selectors | A Service names its backends by a label selector; a write to the Service re-points traffic; clients address the Service and do not change. | Taken: re-pointing is a write to a declared object, and the consumer is not touched. Not taken: a selector that matches many backends and balances among them. One plug names one cell; a selector is a pattern a character could build later from plugs. |
| Unix symbolic links and `/dev/null` | `ln -sf` re-points a name with one write; `/dev/null` is a sink that needs nothing. | The gesture and the default: a plug is re-pointed by rewriting one line, and the default `none` is the sink that needs nothing. |
| The Python reference: `provider` on a page, the `post` connector's carrier, the order models are tried | A page names its provider by a field, so the provider is re-pointed by a write; the carrier is "a plug" whose default driver, `local`, needs nothing; providers are tried in an order that ends in a plain sentence. | Carried over: a connection is a field of a page; a plug has a default that needs nothing; a failure falls along a stated order and says so. The reference's order of providers lives in code, which the design notes list as a seam; here the order is stated in the spec and its last step needs nothing. |

Nothing found does this layer's job on the cell and the port as they are. No crate is taken.

## Decisions

### The contract

In outline. Names are settled in the code and the vocabulary.

| Call | Gives |
|---|---|
| `Plug::new(identity, port)`, `Plug::from_text(text)`, `plug.to_text()` | A plug, or what was wrong with it, and its written form |
| `Plugs::of(description)` | Each slot in the standard order: its port, short name, plug or empty, and default |
| `plug(cell, slot, plug)` | The slot plugged, or re-plugged if it was; kept in the home |
| `unplug(cell, slot)` | The slot empty; nothing is rewritten if it was |
| `Settings { addresses, within }`, `Settings::default()` | How a plugged cell is reached: a function from an identity to addresses, and the time a dial may take. The default gives no address and allows 5 seconds |
| `open_slot(cell, slot, settings, deadline)` | `Filled::Plugged { opened, plug }`, or `Filled::Default { default, why }` where `why` is that the slot is empty or the plug tried and its error |

Errors are returned only for what the caller is to fix: a port that is not a slot, a plug that is not one, a cell that is not running, a description that would not fit, a home that cannot be written, a `ports` field the plugs cannot be read from. A plug that does not answer is not an error: it is the default, with the reason.

The crate adds no type that wraps the cell, as the port did not. Everything returned is `Send` and `'static`.

### The document

```text
---
cell: 1
identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
name: ada
ports:
- name: greet
  kind: in
  type: text/plain
- name: clock
  kind: slot
  type: conky/instant/1
  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/tick'
  default: none
---
```

- **A key on the slot's entry, not a field of its own.** The plan allowed either. A key keeps what fills a slot on the same lines as the slot, so `cat` shows a socket and its cord together, a slot cannot be plugged that the board does not have, and removing a port removes its plug. A `plugs` field beside `ports` would repeat each slot's name and have to be kept in step.
- **`<identity>/<port>`, one value.** One line for one cord, so a replug is one line rewritten. The identity is the cell's own name at this layer: a cell is not found by the name a person gave it until the reach (layer 13), which may let a plug name a peer and is then its own change. An identity that starts with a digit is quoted by the description's rule for a value, as in the example.
- **`default`, one value, `none`.** The `default` line above is shown as a person may write it; the plug layer reads it and never writes it. The document says what a slot gives when nothing answers, so a reader does not have to know a rule from code. `none` is the only default that needs nothing: nothing answers, and the open says so. The key is kept for later values (a component in a room, a local answerer) that each arrive with the layer that can give them. An entry with no `default` key has `none`, so a cell made by the port layer needs no rewrite to be read.
- **Every other key is left alone.** The port reads `name`, `kind` and `type` and skips the rest; the plug reads `plug` and `default` and skips the rest; a layer above may add its own. The plug writes only the `plug` line.
- **No address is written.** A description travels and says what a cell is, not where it runs ("a cell has two halves"). Addresses for an identity come from the caller's settings at each open, and the reach (layer 13) is where they will come from pages.

### A rewrite is the cell's

A plug is a rewrite of the description, and a rewrite is general: a layer above that declares a field must be able to change it. So the cell gives it, and the plug uses it.

- **`Cell::rewrite(change)`.** `change` is given the current description and returns the new one. The cell holds a lock across the whole change, so rewrites of one cell are made one at a time, each from what the last left, and two plugs made at once are both kept. The new description is refused unless it keeps `cell: 1`, the identity and the name, has the form, and is within 4096 bytes.
- **Kept before it returns.** The home's contract gains a rewrite. The memory home replaces its value. The folder home writes `description.md.new` and renames it over `description.md`, which replaces the file whole on the host and on `wasm32-wasip2`; on success the folder holds its two files. If the rename fails the new file is removed, the error names the file, and the cell keeps what it had.
- **Given after.** The cell keeps its current description where its life can read it; the life answers `conky/cell/1` with whatever is current when a stream is answered. `Cell::description` gives the description by value, at most 4096 bytes, since a reference into a description that can be replaced cannot be handed out. A layer above that answers its own label is lent a handle that reads the current description.
- **One line rewritten.** The frontmatter module gains one call: set or remove one key of one entry of a block sequence, leaving every other byte as it was. The description gains one call: the same description with one further field's lines replaced. No caller reads or writes a frontmatter line itself, as before.
- **What a rewrite is not.** It is not a signed event and keeps no history: the old document is gone. It is not judged by any rule: whoever holds the cell in code may rewrite any further field. Both are said on the layer's page and in the status. From the record and the page (layers 8 and 9) the same change is a write, with its history and its rules, and the plug's calls do not change.
- **A hand edit.** A person who edits `description.md` while the cell runs is read when the cell is next opened. The running cell does not watch its home.

### Opening a slot

- **No destination in the call.** `open_slot` takes the cell, the slot's name, the settings and a deadline. It reads the plug from the cell's current description, asks the settings for that identity's addresses, and opens the plugged port through the port layer's `open_from`, from the slot, so the type sent is the slot's type and the dial is made from the cell's own endpoint. The document is the only place a slot's destination is said.
- **The order tried.** The plug, then the default. An empty slot makes no dial. A plug that cannot be opened (no address, nothing listening, not admitted, refused for any reason, the deadline first) gives the default with the plug and the error. The default needs nothing, so the open always gives a result, as 0026 asks.
- **A replug and an open stream.** The plug is read at each open. A stream already open is the port layer's and goes on to its end; the next open goes where the slot now points.
- **Admission is unchanged.** A plugged cell answers only an opener its own caller admitted. In the middleman, the consumer admits the middle from its start. Admission written on a document is the wall's (layer 5).

### Two changes to the port

1. **A cell opens from a slot as from an output.** The port's rule becomes: a running cell opens another cell's port only from one of its own ports that faces out, an `out` or a `slot`, and sends that port's type. The plug layer is what gives a slot its destination. A caller of the port crate can still open from a slot to a destination it names, as it can already dial anything with `Cell::dial`; at this layer an edge is held by the crates' calls, not by confinement, and the room (layer 6) is where a component reaches only its ports and the host opens its slots by the document.
2. **A refusal carries the current description.** The port's answerer read the description once, at start. It now reads it through the cell's handle when it refuses, so a refusal and an ask agree after a rewrite. The board the port enforces is still the one read at start, and the plug changes no port.

### One value for a dial

A reviewer of the port layer noted that `open` and `open_from` take many arguments, and the plug would add more. The three that say whom to dial and how long a dial may take are folded into one value of the cell crate, `Dial { identity, addresses, within }`, used by `ask`, `Cell::ask`, `Cell::dial` and the port's `ports_of`, `open` and `open_from`. `open` then takes an endpoint, a `Dial`, a port, a type and a deadline; `open_from` a cell, the port it opens from, a `Dial`, a port and a deadline. The deadline stays apart because it is a future of the caller's type. The plug's `Settings` builds a `Dial` for a plug's identity. No behaviour changes, and the two `too_many_arguments` allowances are removed.

### Three targets, stated per part

| Target | `conky-plug` | What stands under it |
|---|---|---|
| Host (Linux, macOS, Windows) | Builds; the suite runs on the memory body and on the network body on loopback | Both homes rewrite; both link bodies |
| `wasm32-unknown-unknown` (browser) | Builds whole, with no feature; plugging and opening a slot run where a caller drives the life | The memory home and the memory body. The folder home is not built there (the cell's spec) |
| `wasm32-wasip2` (component) | Builds whole, with no feature; runs where a caller drives the life; no test runs it as a component | Both homes rewrite (the folder home by a rename WASI gives); the memory body. The network body does not build there (the link's spec), so a component reaches a plugged cell when the room's layer adds a body the host hands in |

Nothing in the crate is left out for a target: it uses no file, clock, randomness or runtime of its own.

The checks: `cargo check -p conky-plug --target wasm32-unknown-unknown`, `cargo check -p conky-plug --target wasm32-wasip2`, and `cargo tree -p conky-plug -e features,normal` holding no `iroh` and no `tokio` feature beyond `sync`, each added to `scripts/check` beside the cell's and the port's.

### Dependencies

No crate from outside the workspace. One new crate of the workspace, the layer's own, as every layer has (`rust/crates/<layer>/`, `CLAUDE.md`).

| Crate | Version | Licence | Where | Why |
|---|---|---|---|---|
| `conky-port` | workspace | MIT or Apache-2.0 | dependency | The layer below: the board, `open_from` |
| `conky-cell` | workspace | MIT or Apache-2.0 | dependency | The description, the rewrite, the frontmatter module |
| `conky-link` | workspace, default features off | MIT or Apache-2.0 | dependency | `Endpoint`, `Identity`, `Address` |
| `tokio` | 1.54.1, `sync` | MIT | dependency, only if a wake signal is needed | Already built for the layers below with exactly this feature |
| `conky-link` with `iroh`, `tokio` with its runtime | workspace, 1.54.1 | as above | development only | The suite on the network body, as in the port's tests |

Weighed and not taken: putting the plug inside `conky-port` (one crate fewer, but every layer has its own crate so that each is built, checked and proven alone); `serde` with a YAML crate to rewrite the `ports` field (it would not keep the other bytes, and the frontmatter module already reads YAML through `saphyr`).

### Where the code and the tests live

`rust/crates/conky-plug/`, added to the workspace's members. One suite over the link's `Endpoint`, run on both bodies, as the port's is. The middleman is one test on each body. The folder-home tests and the two-process test start the test binary again as a child, as the cell's do. The crate's README has the table of which test holds which scenario. The cell's and the port's suites gain the tests of their deltas.

## What is left to layers 4 to 7

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| 4 Wire | An output bound to an input as the plug binds a slot; a connection as a list of hops; messages framed in a stream; one connection reused; one test in process and across a link | An output still takes its destination from the caller; each open of a slot is a dial of its own and carries bytes |
| 5 Wall | A slot plugged to a cell inside another, reached through the holder's board; who may cross, written on the holder's document | No nesting; admission is the link's, for the whole cell, set by the caller |
| 6 Room | A component's import filled by a plug; a type checked by its interface; a slot opened only by the document | An answerer is unconfined Rust code; a type is a label; a caller of the port crate can open from a slot by hand |
| 7 Meter | A budget on what a plugged stream spends | Nothing is counted |

## Risks / Trade-offs

- **The contract is drawn before a wire uses it.** The forecast in step 7 is the tripwire. Fallback: further keys on an entry, which every reader skips.
- **A rewrite has no history.** A plug that was wrong is not undone by looking back; the document before it is gone. Fallback: none before the record. The layer's page and the status say so.
- **Anyone holding the cell may rewrite any further field.** Including `ports`, through `Cell::rewrite`, which would leave a running cell enforcing the board read at start while its description and its refusals show another. The plug crate rewrites only `plug` lines and checks the board is unchanged before it keeps a rewrite. Fallback: rules on writes (layer 10).
- **Falling to the default can hide a fault.** A plug refused for its type gives `none`, and a caller that does not look at the reason carries on with nothing. The reason is in the result and in its one line. Fallback: a caller that must not go on without its plug treats `Filled::Default` as its own failure.
- **A hand edit while running is not seen.** The cell answers from what it holds until it is opened again. Fallback: stop and open the cell; the page layer makes writes the only way in.
- **One process per home.** The lock is in the process; two processes rewriting one folder home could lose one rewrite. The cell's spec already has one cell opened from a home at a time. Fallback: a lock file in the home, if two processes are ever meant to share one.
- **A rename is not durable against a power cut on every file system.** The rename replaces the file whole; without a sync of the folder it may not survive a crash. Fallback: a sync of the file and the folder after the rename, inside the folder home, with no change to the spec.
- **`description()` by value.** Every call copies up to 4096 bytes. If it shows in a measurement, an `Arc` of the description replaces the copy with no change to the spec.
- **An identity is not a name a person reads.** A plug line is 97 characters of hexadecimal and a port. Fallback: the reach (layer 13) lets a plug name a peer; until then the short name and the cell's name are shown beside it in listings and errors.
- **The cell and the port are opened again after they were solid.** Their suites change with their specs, and the landing runs all three crates' suites and one full check.
