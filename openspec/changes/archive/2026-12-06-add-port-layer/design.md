# Design

## Context

- The layers are built from the mesh up ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)): the link, the cell on it, then how a cell joins (ports, plugs, wires, walls), then the room and the meter, then what a cell holds. This is layer 2, the port. It stands on the cell and the link and is tested with nothing above it.
- The cell ([decision 0082](../../../docs/decisions/0082-a-cell-is-a-key-with-a-name-kept-at-home.md), `openspec/specs/cell/spec.md`) gives: a description that travels, a home, a life the caller drives, one question on `conky/cell/1`, and admission that is the link's. Its life closes every connection that is not on `conky/cell/1`, and its accept loop was written so that further labels could be added from above.
- The reference draws ports and does not know them. [Decision 0052](../../../docs/decisions/0052-wires-attach-to-port-boards-and-parents-broker-crossings.md): a cell's sockets are one list, its board, in a standard order, and every connection ends on a socket. [Decision 0059](../../../docs/decisions/0059-ports-are-bright-labelled-blocks-on-paired-boards.md): inputs on the first board of a pair and outputs and slots on the second; a port's short name is a fixed prefix for its kind and its index from 0 in the standard order; every port a cell has is shown, plugged in or not. Here the board becomes something the runtime holds and enforces.
- Every actor in conky is a page: frontmatter between two `---` lines, then a Markdown body ([vault format, Pages](../../../docs/reference/vault.md#pages)). A page is how a thing describes and configures itself. The cell's description of layer 1 was three lines of `field: value` and not a page, with the page named as where it was headed. A board is the first thing a layer above adds to what a cell says of itself, so the form is settled now, before a second layer writes into it.
- [Decision 0026](../../../docs/decisions/0026-it-always-works.md): every part has a default that needs nothing. Here that is the empty board, and an input with no answerer, which is listed and refuses.
- 0082 made a forecast to test its own cut: layer 2 would add its ports under a label of its own and change neither the description's form nor `conky/cell/1`. The label holds. The form does not, so the cell's spec is opened again in this change, as 0082 said it would be.

## The idea, walked

The nine steps of `CLAUDE.md`, a line each.

1. **The image.** The back of a home router: a row of labelled sockets, each for one kind of plug, and a printed label on the case that lists them. A plug pushed at the bare case goes nowhere. Someone who tries the wrong socket is shown the label.
2. **The general case.** A thing that publishes the complete list of what may be said to it and enforces that list at its edge: a service contract, an interface, a patch bay.
3. **Existing words.** Cell, description, identity, admit, protocol label, stream and answer are in the vocabulary. The reference's drawing has board, socket, slot and short name. One new thing is left over: the port, with its kind and its type. The board is the list of them.
4. **The natural gesture.** Write the sockets on the card that already says who the cell is. Someone who asks for the card sees the sockets with no second question.
5. **Par.** A plugin standard such as LV2 declares each port's index, symbol, direction and type in a document beside the code. D-Bus lets a caller ask an object for a document that lists its interfaces. Both are stood on below.
6. **Who does it.** A character cannot yet: there are no writes below the page. The runtime keeps the board at the cell's edge. What is left room for is a character declaring its own ports by writing its page, which changes nothing here because the board is already read from a document.
7. **The trial.** The exit test of this layer, and one forecast written before the next: the plug layer names what fills a slot in the same document, by a key added to a port's entry or by a field of its own, and changes neither the form of the `ports` field nor the first line of a stream. If it has to change either, this cut was wrong.
8. **How it is seen.** `cat description.md` in a cell's home shows its ports. Two terminals: one cell prints the other's board; a stream to a port that is not there prints the board back.
9. **The smallest step.** This change. It must not close off: a slot being filled (layer 3), a stream framed into messages with its hops (layer 4), a holder allowing a crossing per socket (layer 5), a component answering at a port (layer 6), a count of what a port spends (layer 7), and a reflex or a model as an answerer, the ports that act (layers 10 and 20).

In one sentence: a cell writes its sockets on the page that says who it is, and at its edge a stream either reaches the input it named, with the type it named, or is sent back with that page.

## Goals / Non-Goals

**Goals:**

- A board that is complete, ordered and typed, declared in the cell's own document and read from it.
- The description as a document in the form of a page, with its frontmatter read by one module and no second format.
- One listing: the description. One way in: a first line naming a port and a type.
- A refusal that teaches: the caller is told which ports exist.
- Three targets with no network library, and a suite under five seconds warm.

**Non-Goals:**

- Filling a slot, a default for one, re-pointing (layer 3).
- Binding an output to a destination, reusing a connection, framing messages, hops (layer 4).
- Cells inside a cell, and admission per port or per crossing (layer 5).
- Confining what answers at a port, and checking bytes against a type (layer 6, where a typed interface can be checked).
- Budgets (layer 7). Two fixed limits stand in.
- Changing a board after the cell is made. That is a write (layer 9).
- Running the suite inside a browser or a component.

## Prior art

Read on 6 December 2026 unless said otherwise. Versions are the newest stable on crates.io that day.

| What | What it does that is close | Used, and why |
|---|---|---|
| ALPN (RFC 7301), as the link's protocol label | One label for each connection, chosen in the handshake; an endpoint accepts only labels it was told. | Used through the link, for one label, `conky/port/1`. Not one label for each port: labels are fixed when an endpoint is opened, a refused label can say nothing but its own name, and a board that grew by a write would need the endpoint opened again. |
| libp2p multistream-select (the README of `multiformats/multistream-select`) | Negotiation on each stream: the opener names a protocol in one line, the other end echoes it or answers `na`; an optional `ls` lists what is spoken; the opener may send on without waiting. | The mechanism is taken: a first line on each stream, an answer line, and optimistic sending. Not taken: its varint length prefixes (a line needs none), `ls` as a second listing (the description is the listing), and `na` with nothing after it (a refusal here carries the board). |
| iroh's protocol router (`iroh::protocol`, docs.rs, iroh 1.6.0) | `Router::builder(endpoint).accept(label, handler).spawn()`: an accept loop that hands each connection to the handler registered for its label. | The shape is taken for the cell's further labels: a label and what answers it. The type is not used: it exists only on the iroh body, it spawns on Tokio's runtime, and the cell is generic over the link's bodies and starts no runtime. |
| WebAssembly component model: worlds, imports and exports in WIT (from the Explainer and `WIT.md`, not read again that day) | A world is the complete, typed list of what a component exports and imports; nothing else crosses its edge; types are structural and checked. | The idea is the same one: `in` is an export, `slot` an import, the board a world. The mechanism is not taken at this layer: `wit-bindgen` 0.64.0 is not added, and a type here is a label. A WIT interface name such as `wasi:http/handler@0.2.0` is a valid type label, so the room's layer can check the bytes behind the same name without a change to the board. |
| Erlang ports (the reference manual, "Ports and Port Drivers", not read again that day) | An outside program appears to the system as one port owned by one process; bytes go in and out only through it. | Not used. It is the room's and the connector's concern: how an outside program is held. What is shared is the property that an edge has named openings and nothing passes elsewhere. |
| Cap'n Proto interfaces (the language and RPC pages, not read again that day) | An interface has a 64-bit id and typed methods; a call to an interface an object lacks is answered `unimplemented`. | Not used. A schema language and a message format are more than a name, a kind and a type need, and typed calls are layers 4 and 6. Its refusal carries no list of what the object does implement, which is the part this layer wants. |
| LV2 plugin ports (the LV2 core specification, not read again that day) | Each port of a plugin is declared in a document beside the code: an index, a short stable symbol, a direction and a type. A host reads the document, not the code. | The form is taken: ports declared in the thing's own document, a direction and a type for each, a short stable name. Its RDF vocabulary is not. |
| D-Bus introspection (`org.freedesktop.DBus.Introspectable`, from the specification, not read again that day) | A caller asks an object for a document that lists its interfaces. | The idea is taken: the listing is a document the thing gives of itself. No second question is added for it, since the cell already answers one. |
| The reference's port boards (decisions 0052 and 0059, `src/conky/tokens.json`) | One board for each cell in a standard order; inputs first, then outputs and slots; a short name that is a prefix for the kind and an index from 0; every port shown, plugged in or not. | Carried over: the board, the order, the short names, and every port listed. The reference's nine socket kinds (`heard`, `wrote`, `asks` and the rest, with prefixes such as `hr` and `wr`) name what pages, reflexes and characters do, and they arrive with those layers. Each is an input, an output or a slot, and this layer holds only those three. |
| `saphyr` 0.4.1 (YAML 1.2, MIT or Apache-2.0; crates.io) | Reads all of YAML. | Taken, with the owner's approval of 7 December 2026, for reading frontmatter in one module; see "One frontmatter module" below. |

Nothing found does this layer's job on the link and the cell as they are. One crate is taken, `saphyr`, for reading frontmatter.

## Decisions

### The contract

In outline. Names are settled in the code and the vocabulary.

| Call | Gives |
|---|---|
| `Port::new(name, kind, type)`, `Kind::{In, Out, Slot}` | A port, or what was wrong with it |
| `Board::new(ports)`, `board.ports()`, `board.short_name(port)` | A board in the standard order, and each port's short name |
| `Board::of(description)` | The board a description declares |
| `make(home, name, secret, board, body)` | A stopped cell whose description declares the board |
| `Answerers::new().at(port, answerer)` | What answers at each input |
| `start(cell, settings, open, answerers)` | The cell's life, with `conky/port/1` answered |
| `ports_of(endpoint, identity, addresses, within, deadline)` | The board of another cell, from any endpoint |
| `open(endpoint, identity, addresses, port, type, within, deadline)` | From a bare endpoint: an answered stream to an input, or a refusal with the board |
| `open_from(cell, output, identity, addresses, port, within, deadline)` | The same from a running cell, through one of its outputs |

The crate adds no type that wraps the cell. A cell with a board is a cell whose description has a `ports` field, made and started through this crate's functions. Everything returned is `Send` and `'static`, as at the layers below.

### The description becomes a document

The description takes the form of a page: `---`, frontmatter, `---`, body.

```text
---
cell: 1
identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
name: ada
ports:
- name: greet
  kind: in
  type: text/plain
---
I keep the door.
```

- **It is a page already.** The text is valid YAML frontmatter and a Markdown body, and the reference's page reader reads it. `cell`, `identity`, `name` and `ports` are in alphabetical order, which is the order the reference's normal form gives fields, and a list under a field is written as PyYAML's block style writes it. When the page's layer arrives, a cell's description can be a page of a record with no change of shape.
- **The frontmatter is what the cell is, and the body is what it says of itself.** The body is carried and not read at this layer. It is where a person, and later a character, writes.
- **Unknown fields are kept, not skipped.** Layer 1 skipped a field it did not know, which was enough while nothing above wrote one. A board has to survive being kept in a home and sent to an asker, so the cell keeps the document's bytes: reading a description and writing it again gives the same bytes, and two descriptions are equal when their text is.
- **One writing rule for values.** A value is plain when it starts with a letter and holds only letters, digits, spaces and `_ - . / +`, and is not `true`, `false` or `null`. Anything else is in single quotes with `'` doubled. The rule is narrower than YAML's plain scalars on purpose: it can be stated in one sentence, tested exhaustively, and every reader of YAML 1.2 and the reference's reader read the result as the same text. It quotes some values PyYAML would leave plain (`wasi:http/handler@0.2.0`), so a description is a valid page but not always in the reference's normal form. Normal form is the page layer's requirement, and the fallback is named under Risks. `cell: 1` is the number one and is the single value the rule does not write.
- **The limit stays 4096 bytes** for the whole document, body included. It still bounds what an asker reads from a stranger.
- **The version and the label stay** `cell: 1` and `conky/cell/1`. The form on the wire changes, which would ordinarily change both. Nothing has been released, no home or peer of the old form exists outside a test, and the project keeps no alias for a thing that is gone. A home written by the layer 1 code is refused with `page does not start with frontmatter` and is made again.
- **The folder home's file is `description.md`.** It is a Markdown document and is named as one, as pages are.

Alternatives weighed. Keeping the line form and adding a `ports:` line with a format of its own inside the value: two small formats, neither a page. A second document for the board beside the description: two things to keep in step, and a second question to ask. JSON or a binary form: weighed and not taken at layer 1 for reasons that still hold.

### One frontmatter module, read by `saphyr`

Approved by the owner on 7 December 2026, replacing the closed hand-written reader this design first proposed. All reading and writing of frontmatter is behind one small module, `conky_cell::frontmatter`, with a narrow set of calls: `split` (a page into frontmatter and body), `fields` (the fields of a frontmatter with the lines under each, as slices), `validate`, `read_value` and `write_value` (one value), and `read_entries` and `write_entries` (a block sequence of mappings). No caller reads or writes a frontmatter line itself, no `saphyr` type leaves the module, and a different reader replaces its body with no caller changed.

- **Reading** is `saphyr` 0.4.1 (YAML 1.2; MIT or Apache-2.0; default features off, which brings `saphyr-parser`, `hashlink`, `ordered-float`, `thiserror` and `arraydeque`). It was built for the host, `wasm32-unknown-unknown` and `wasm32-wasip2` before anything stood on it. A line scanner of the project's own runs first and fixes the form a description keeps: field lines `name: value` and the lines under a field. It exists so that every byte read is kept and written back as it was, which a parsed tree does not give. `saphyr` then reads what the scanner let through, so nothing a description holds is invalid YAML, and it reads a quoted value and the entries of the `ports` field.
- **Writing** is the project's own and narrower than YAML, by the one rule for a value below.
- **What it costs:** a wider reader than a closed subset reads what a stranger sends within the 4096 bytes. The scanner narrows the shape (no comment line, no blank line, no tab) before the parser runs, and `saphyr` does not expand an alias beyond its own limit. An entry of the `ports` field is read as any YAML mapping, so a flow mapping is accepted there.

### The board

- **Three kinds.** `in`: the cell takes something in. `out`: the cell gives something out. `slot`: something else must fill it. They are the reference's inputs, outputs and slots.
- **The standard order** is inputs, outputs, slots, each in declared order, after the reference's pair of boards (inputs on the first, outputs and slots on the second). The field is written in that order, and a document written by hand in another order is read into it.
- **Short names** are `in0`, `out0`, `slot0`: the kind's prefix and the index from 0. They are derived, not written in the document, and are for showing a board: in an error, a listing, later a drawing. A stream names a port by its name, which does not move when a port is added before it.
- **A type is a label**, compared for equality. Media types (`text/plain`), the project's own labels (`conky/instant/1`) and WIT interface names all fit in 64 printable characters. Nothing at this layer could check bytes against a structural type, and a check that is not made is not claimed.
- **The board is fixed when the cell is made**, as the name is. It is read from the description each time the cell is opened and each time it is started, so a home edited between runs is honoured or refused, never ignored.
- **Code supplies answerers, not ports.** An answerer for a port the document does not declare as an input refuses the start. A declared input without an answerer is still listed and refuses with `unanswered`: a missing part lowers the result and says so.

### Listing is the description

A cell lists its ports by answering the question it already answers. `ports_of` asks on `conky/cell/1`, lets the cell layer check the size, the form and the identity, and reads the board from the `ports` field. There is no second listing to keep in step with the first, and a cell of layer 1 that has no ports gives the empty board.

### The port protocol

One label, `conky/port/1`, registered with the cell as a further label. On each stream:

```text
opener:  greet text/plain\n      then its bytes
cell:    ok\n                    then the answerer's bytes
   or:   refused: unknown\n      then the description, then the end
```

- The first line is at most 98 bytes: a name of up to 32, a space, a type of up to 64, a line feed. The cell reads it one byte at a time until the line feed, so no byte past it is taken from the stream before the answerer has it, and no buffered reader is needed.
- The checks run in a fixed order, and the first that fails is the reason: `malformed`, `unknown`, `kind`, `type`, `unanswered`.
- After `ok` the stream is the answerer's. The cell adds nothing and frames nothing. One stream is one exchange, ended by each side finishing. Messages within a stream are the wire's.
- A refusal carries the description, the same bytes the cell gives on `conky/cell/1`, so the opener reads the board from it with the checks an asker makes. A refusal therefore costs the cell at most 4096 bytes and no second format.
- The opener reads at most 32 bytes for the answer line and at most 4096 for a description, and reads one byte past each limit to tell a longer answer from a full one, as the asker does.
- The opener is the one who closes the connection, after it has read, as with `ask`. Each `open` is a dial of its own at this layer. Reusing a connection is the wire's concern; the cell's side already answers many streams on one connection, which the test shows with the link alone.

### Through a port, in and out

- **In.** The cell accepts two labels and no other. The link refuses the rest before a connection exists. On `conky/port/1` nothing reaches an answerer before `ok`.
- **Out.** A running cell opens another cell's port with `open_from`, which names one of its own outputs and sends that output's declared type. The check is made before a dial. The destination is given by the caller each time: an output is not bound to anything here.
- **What this holds and what it does not.** It holds for the endpoint the cell owns: this crate gives no other way to use it. It does not confine the answerer, which is Rust code in the caller's process and can do whatever the process can. Confinement is the room's layer, and the spec does not claim it.

### What changes in the cell

Four things, each held by requirements of the `cell` delta.

1. **The description's form**, above.
2. **Further labels.** `start` takes labels with answerers from a layer above. The accept loop hands a connection to the answerer for its label, as a future held in the same poll list and counted in the same 32. The cell refuses `conky/cell/1` and a label given twice. This is the addition the layer 1 design left room for; the loop is not rewritten.
3. **A lent endpoint.** A running cell dials for a layer above, from its own endpoint. Without it the port layer would have to open a second endpoint from the secret, which would break "the secret goes to the endpoint the cell opens and nowhere else".
4. **A stop during a start.** Today the cell is `Starting` while its endpoint opens, and a stop in that window returns having done nothing, so the caller believes the cell stopped and it then runs. The stop is now remembered: when the opening returns, the endpoint is closed, the start returns an error that says the cell was stopped while starting, and the cell is stopped. It is fixed in this change because the cell's start and stop are already open here, and a layer that registers answerers makes a cell that runs against its caller's wish more costly than it was.

The cell's poll list (boxed futures polled in turn, in safe code) is used again by the port layer for the streams of one connection, at most 32 at once. It is exposed from `conky-cell` to the crate above and not written twice.

### Three targets, stated per part

| Target | `conky-port` | What stands under it |
|---|---|---|
| Host (Linux, macOS, Windows) | Builds; the suite runs on the memory body and on the network body on loopback | Both homes, both link bodies |
| `wasm32-unknown-unknown` (browser) | Builds whole, with no feature; runs where a caller drives the life | The memory home and the memory body. The folder home is not built there (the cell's spec) |
| `wasm32-wasip2` (component) | Builds whole, with no feature; runs where a caller drives the life; no test runs it as a component | Both homes build; the memory body. The network body does not build there (the link's spec), so a component reaches other cells when the room's layer adds a body the host hands in |

Nothing in the crate is left out for a target: it uses no file, clock, randomness or runtime of its own.

The checks: `cargo check -p conky-port --target wasm32-unknown-unknown`, `cargo check -p conky-port --target wasm32-wasip2`, and `cargo tree -p conky-port -e features,normal` holding no `iroh` and no `tokio` feature beyond `sync`.

### Dependencies

One new crate, approved by the owner on 7 December 2026.

| Crate | Version | Licence | Where | Why |
|---|---|---|---|---|
| `saphyr` | 0.4.1, default features off | MIT or Apache-2.0 | dependency of `conky-cell` | Reads frontmatter as YAML 1.2 in one module. Built and checked for the host and both WebAssembly targets |
| `conky-cell` | workspace | MIT or Apache-2.0 | dependency | The layer below |
| `conky-link` | workspace, default features off | MIT or Apache-2.0 | dependency | The `Endpoint`, `Connection` and `Stream` contracts |
| `tokio` | 1.54.1, `sync` | MIT | dependency, only if the stream list needs a wake signal | Already built for the layers below with exactly this feature |
| `conky-link` with `iroh`, `tokio` with its runtime | workspace, 1.54.1 | as above | development only | The suite on the network body, as in the cell's tests |

Weighed and not taken: a closed reader of the project's own (the first form of this design, replaced on the owner's word); `wit-bindgen` 0.64.0 (Apache-2.0 with the LLVM exception, or Apache-2.0, or MIT), which would matter only if types were structural here; `serde` with a YAML or JSON format crate for the `ports` field (three keys); `futures-util` for a stream combinator (the cell's poll list is used).

### Where the code and the tests live

`rust/crates/conky-port/`, added to the workspace's members. One suite is written over the link's `Endpoint` and run on both bodies, as the cell's is. The lying endpoints (a refusal that names another identity, an answer that is neither) are written with the link alone. The two-process scenarios start the test binary again as a child. The crate's README has the table of which test holds which scenario.

## What is left to layers 3 to 7

| Layer | What it adds on this board | What this layer does in its place |
|---|---|---|
| 3 Plug | What fills a slot, a default for an empty one, re-pointing | A slot is declared and listed; a stream to it is refused with `kind` |
| 4 Wire | An output bound to an input as a list of hops; messages in a stream; one test for in-process and across a link | The caller names the destination each time; a stream is bytes; each open dials |
| 5 Wall | Cells inside a cell; a crossing allowed or refused at a named socket | No nesting; admission is by identity for the whole cell |
| 6 Room | A component as what answers at a port, able to reach only its ports; a type that can be checked | An answerer is unconfined Rust code; a type is a label |
| 7 Meter | A budget on a cell and its ports | Two constants: 32 connections for each cell, 32 streams for each connection |

A port that acts, where what answers is a reflex or a model, is the same answerer contract filled by layers 10 and 20.

## Risks / Trade-offs

- **The contract is drawn before a plug or a wire uses it.** The forecast in step 7 is the tripwire. Fallback: the version in `conky/port/1`, and a key added to a port's entry, which readers skip.
- **Three kinds may be too few.** The reference draws nine socket kinds, and the space layer is to show a page's ports equal to those drawings. The forecast is that each is one of three directions with a type or a further key saying which. Fallback: a `prefix` key on a port's entry, added by the layer that needs it.
- **A scanner narrower than YAML.** A hand-edited document can be valid YAML and still refused, for a comment, a tab or a flow-form field. The error says the form. Fallback: widen the scanner inside the one module.
- **Quoting is wider than the reference's.** A description is a valid page but not always byte for byte in normal form. Fallback: the page's layer either normalises a description when it becomes a page of a record or widens the plain rule to PyYAML's, as a change to the cell's spec with its own scenarios.
- **The cell's form changes with no version change.** Safe only because nothing is released. Fallback: none is needed before a release; after one, any change of form changes `cell:` and the label.
- **A refusal sends the description to any admitted opener.** It sends nothing an admitted asker could not ask for.
- **A type is not checked.** Two cells can agree on a label and disagree on the bytes. Stated on the layer's page. Fallback: the answerer checks what it reads, until the room's layer can.
- **An admitted opener can hold streams open.** Thirty-two on a connection and thirty-two connections stop a cell answering anyone else. Admission is the guard here and the meter is the real one. Fallback: stop and start the cell.
- **One byte at a time for the first line.** At most 98 small reads for each stream. If it shows in a measurement, a reader that hands its remainder to the answerer replaces it with no change to the spec.
- **The answerer is unconfined.** "Nothing enters or leaves except through a port" is true of the cell's endpoint, not of the process. Stated in the spec and on the layer's page. Fallback: none before the room.
- **The cell is opened again after it was solid.** Its suite changes in step with its spec, and the landing runs both crates' suites and one full check.
