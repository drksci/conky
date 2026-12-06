# Design

## Context

- The layers are built from the mesh up ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)): the link, the cell, then how a cell joins (port, plug, wire, wall), then the room and the meter, then what a cell holds. This is layer 4, the wire. It stands on the plug, the port and the link (and the cell under them), and is tested with nothing above it.
- The plan's row for this layer: "A connection from a port on one cell to a port on another, as a list of hops, the same whether the two are in one process or across a link. Send and receive typed messages between plugged ports; every message can say which hops it took." Exit test: "The same two cells pass the same test wired in one process and wired across the iroh link. A wire whose link is cut says so at both ends." Its line in the table of documents (principle 11, everything is a document): "Reads the `ports` and plugs of both ends; writes none. A wire is what those two documents say, and a message's hops are data in the message."
- The plug ([decision 0084](../../../docs/decisions/0084-what-fills-a-slot-is-a-name-on-its-entry.md), `openspec/specs/plug/spec.md`) writes `plug: <identity>/<port>` on a slot's entry, opens a slot where that name points with no destination in the call, and gives the default `none` with the reason when it cannot. It left this layer four things: an output bound as a slot is; a connection as a list of hops; messages framed in a stream, on one connection reused; one test in process and across a link. It also left a forecast: "the wire binds an output, and frames messages with their hops, on what the plug already wrote, adding keys to an entry and changing neither the `plug` key nor the first line of a stream. If it has to change either, this cut was wrong."
- The port ([decision 0083](../../../docs/decisions/0083-a-cell-declares-its-ports-in-its-description.md)) gives the board in the `ports` field, the three kinds, the label `conky/port/1` with its first line `<port> <type>` answered `ok` or `refused: <reason>`, and `open_from`, by which a running cell opens another cell's input from one of its outputs or slots with that port's type.
- [Decision 0052](../../../docs/decisions/0052-wires-attach-to-port-boards-and-parents-broker-crossings.md), from the Python reference's drawn trials: every connection is a list of hops, each hop ends on a socket of a board, and a hop that crosses a wall ends at a socket on the holder's board. [Decision 0059](../../../docs/decisions/0059-ports-are-bright-labelled-blocks-on-paired-boards.md): every port is shown, wired or not, by its short name. [Decision 0026](../../../docs/decisions/0026-it-always-works.md): a default that needs nothing, tried last.
- A reviewer of the plug noted that `Settings.addresses` is a synchronous function and asked that it be made asynchronous here if the wire needs it. It does not; see "Settings stay as they are" below.

## The idea, walked

The nine steps of `CLAUDE.md`, a line each.

1. **The image.** A pneumatic tube in an old department store: a counter's tube runs to one office, and each canister carries a slip that every station it passes stamps. The office reads the last stamp to know the counter it came from, and a canister that has been stamped too often has gone round in circles.
2. **The general case.** A message channel bound by name: a sender writes to its own named output, a binding kept outside the sender says where that leads, and each message carries its route. Unix pipes, flow-based programming's connections and Node-RED's wires are cases of it.
3. **Existing words.** Cell, port, output, input, board, plug, default, stream, opener, answerer, identity are in the vocabulary. Three things are left over: the wire (an output's plug, opened), the message (a framed body) and the hop (two plugs, a crossing). The first is a plug on an output, so it is not a new mechanism; the hop is two plugs; the message is the one new form.
4. **The natural gesture.** Write on the output's line where it goes, exactly as on a slot's line; on each envelope, write where it was posted and where it arrived, under the lines already there.
5. **Par.** Flow-based programming connects named output ports to named input ports outside the components; NATS frames each message as a text line with a byte count and then the bytes; email and HTTP add a line per relay. All are stood on below.
6. **Who does it.** A character could wire its own output once it can write its own page: the wire is a plug on an output and nothing more. Fan-out, a reply channel, a buffer: each is a cell a character can put on a wire. The runtime gives the binding, the frame and the hop, and nothing that routes.
7. **The trial.** The exit test: the same two cells, the same messages and hops, on the memory body and across the iroh link, and a cut said at both ends. The forecast for the next layer: the wall adds a hop at each socket a message crosses, ending on the holder's board, with neither the frame's form nor the first line of a stream changed. If it must change either, this cut was wrong.
8. **How it is seen.** `cat description.md` shows each output and the line that says where it is wired. A stream's bytes can be read by eye: `message 1 5`, the hop line naming both ends, `hello`. In two terminals, a re-plug sends the next wire somewhere else, and the receiving end prints each message with the hops it took.
9. **The smallest step.** This change. It must not close off: a hop that ends at a socket on a holder's board (layer 5), a component's output wired by its document and opened by the host (layer 6), messages and bytes counted against a budget (layer 7), messages kept as events of a record (layer 8), a hop signed by the cell that made it (with the record's keys), and a plug that names a peer by its name (layer 13).

In one sentence: an output is wired by the same one line that plugs a slot, and what travels along it is messages that each carry the hops they took.

## Goals / Non-Goals

**Goals:**

- An output wired by a line of the cell's document, the same line that plugs a slot, and nothing in code.
- One stream per wire carrying many messages, each framed with its hops, readable by eye.
- The last hop checked against what the link proved, and a hop limit that stops a loop.
- A finish that says every message was read, and a cut said at both ends.
- The exit test on both bodies.
- Three targets with no network library, a suite under five seconds warm, no dependency from outside the workspace, no change to the port, the cell or the link.

**Non-Goals:**

- A hop through a holder's wall, and who may cross (layer 5).
- A component's output opened only by its document, and a body checked against a type (layer 6).
- Counting messages or bytes (layer 7).
- Keeping messages in a history, and hops signed by their cells (layer 8 and above).
- Fan-out from one output, replies on the same wire, acknowledging each message, opening again after a cut, sharing one connection among wires.
- Messages on a slot: a slot's stream stays bytes both ways.

## Prior art

Read from the projects' own documentation as known on 7 December 2026; none of it was fetched again for this change, and none is a dependency. A design decision that turns on one of them is to be checked against its primary source by the session that decides.

| What | What it does that is close | Used, and why |
|---|---|---|
| Length-prefixed framing: `tokio-util`'s `LengthDelimitedCodec` (a fixed-width big-endian length before each frame, 4 bytes by default) | Splits a byte stream into frames by a length before each. | The idea is taken: a length before the body, so the body may hold any bytes. The crate is not taken: it frames over `tokio`'s I/O traits, which the link's streams do not implement, and a binary length cannot be read by eye. |
| Varint framing: Protocol Buffers' delimited messages and the unsigned varint of multiformats used by libp2p | A length in base-128 varint before each message, a byte or two for small ones. | Not taken: it saves a few bytes per message and costs a form nobody can read in a dump. A decimal length in a text line does the same job and matches the port's first line. |
| NATS's client protocol (`PUB <subject> <#bytes>` then the payload; `HPUB` with headers) and netstrings (`5:hello,`) | A text line that names the message and its byte count, then exactly that many bytes. | Taken: the head line `message <hops> <length>` and the body after it. Not taken: NATS's subjects and its server, which route a message by a pattern to whoever subscribed. That is a connection made by a broker and written in no cell's document; here a plug names exactly one input, written on the output's line. |
| Erlang message passing (`Pid ! Msg`; links and monitors) | Asynchronous send, ordered between one pair of processes, no delivery receipt; a link or a monitor tells a process that the other died. | Taken: a send does not wait for the receiver, messages between one pair stay in order, and a failure is told to both ends. Not taken: a mailbox with selective receive, and reaching a process by where it runs; a wire reaches an identity named by a plug. |
| Flow-based programming (J. Paul Morrison): named ports, connections defined outside components, bounded connections | Each output port is connected to one input; many outputs may feed one input; the network is defined outside the components; a full connection makes the sender wait. | Taken: one input per output, many outputs into one input, the binding outside the component's code, and back-pressure from the stream's own flow control. Not taken: a network definition apart from the components, packet ownership and brackets. The binding is on the source's own document, so whoever may write that page may rewire it. |
| Node-RED's flows (`wires` on each node, one list per output; `msg` objects) | A node lists, per output, the nodes it sends to; messages are objects with a payload. | Taken: the binding lives on the sending side, per output. Not taken: several destinations in one output's list (fan-out is a cell with several outputs), and messages as language objects in one process; a message here is bytes on a stream. |
| Email `Received:` lines, HTTP `Via`, IP's time to live and HTTP's `Max-Forwards` | Each relay adds a line saying where it passed; a counter stops a message that goes round. | Taken: each crossing adds one hop below the others, and 16 hops is the limit. Not taken: counting down a field; the count of hops is the counter. |
| The Python reference: decision 0052's hops in `graph.json` | Every connection is a list of hops, each between two sockets; a crossing ends on the holder's board. | Carried over: a hop runs between two sockets, named by plugs. A wall's socket is layer 5, and the frame leaves room for it. |

Nothing found does this layer's job on the plug and the port as they are. No crate is taken.

## Decisions

### The contract

In outline. Names are settled in the code and the vocabulary.

| Call | Gives |
|---|---|
| `Message::new(body)`, `message.body()`, `message.hops()` | A message with no hops; its body; its hops, first first |
| `Hop { from, to }` | Two plugs: the port that faces out the message left by, and the input it reached |
| `open(cell, output, settings, deadline)` | `Wired::Open(sender, plug)`, or `Wired::Default(defaulted)` with the reason, as the plug gives for a slot |
| `sender.send(message)` | The message framed and written with one hop added; an error for a body over the limit, 16 hops, or the link |
| `sender.finish(deadline)` | Success on `done`; the refusal with its reason; the link's error; the connection closed |
| `Receiver::new(incoming, identity)` | The receiving end of a wire, from what the port hands an answerer |
| `receiver.receive()` | The next message, or the end after a whole message, or an error with the reason it wrote |

The plug's `Settings` say where a plugged identity is reached, and the plug's `Defaulted` says why a wire gave its default. Errors are returned only for what the caller is to fix: a port that is not an output, a cell that is not running, a body too long, a message with 16 hops, a frame refused, a link that failed. Everything returned is `Send` and `'static`.

### The document

```text
---
cell: 1
identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
name: ada
ports:
- name: take
  kind: in
  type: text/plain
- name: news
  kind: out
  type: text/plain
  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'
---
```

- **An output is wired by `plug`, not by a new key.** One word for one cord: `plug` on a slot names what fills it, `plug` on an output names where it leads. The form is the plug's, the gesture is the plug's, and the plug's `plug`, `unplug` and `replug` already rewrite exactly one line. A new key (`wire`, `to`) was weighed and not taken: it would be a second word and a second written form for the same thing, and a second set of calls to rewrite it.
- **The wire layer writes nothing.** The plan's line for this layer says so. A wire is the output's `plug` line on one document and the input on the other's board; the wire opens what they say and adds nothing to either.
- **The forecast of 0084, checked.** The form of the `plug` key does not change and the first line of a stream does not change. One sentence of the plug's spec does: "only a slot's entry holds a `plug` key" becomes "only an output's or a slot's entry". That is a widening of where the key may stand, made as a delta to the plug in this change and said in the decision record. It is the cheapest change that keeps one word for one cord.
- **`default` too.** An output's default is `none`, as a slot's is, and may be written as a slot's is, so the two kinds that face out read the same. An `in` entry holds neither key.
- **No key says whether an input takes bytes or messages.** An input's answerer chooses in code. A key for it was weighed (`carries: messages` on the entry) and not taken: nothing at this layer could enforce it, since the answerer is unconfined code; the room (layer 6) checks an interface named by the type, and the type is where it belongs. The risk is below.

### The frame

```text
message 2 5
3a…/news 9c…/take
9c…/news 3d…/take
hello
```

(The identities are cut short here; on the stream each is 64 characters, and the body ends the frame with no line feed of its own.)

- **A text head line with a byte count, then the body.** `message <hops> <length>`: the hop count and the body length in decimal, no sign, no leading zero. The body is any bytes. The head is at most 32 bytes and a hop line at most 196 (two plugs of up to 97 bytes, a space, a line feed), so a receiver reads a bounded line and never scans a body for a delimiter.
- **One line per hop, first first.** A hop is two plugs in their written form, so a hop line is read by the plug's own reader and says, by eye, which output of which cell sent it into which input of which cell.
- **Limits.** A body of at most 1,048,576 bytes: larger things are a slot's stream, which is bytes. At most 16 hops: a loop of wires stops at the 16th crossing, and the sender is told. Both are fixed at this layer; the meter (layer 7) is where a budget a document sets would narrow them.
- **The first line of the stream is the port's.** A wire is opened by `open_from` from the output, so the port layer's first line, `take text/plain`, and its `ok` or `refused:` are unchanged. A wire adds nothing before `ok`. A new label (`conky/wire/1`) was weighed and not taken: the cell accepts two labels only, and a third would reopen the port.

### Hops

- **Added by the sender.** A send appends one hop: the sending cell's identity and output, and the wire's plug. A message a caller makes has no hops, and a message received keeps the ones it came with, so passing a message on adds one and keeps the rest. No call lets a caller write a hop.
- **The last checked, the rest carried.** The receiving end accepts a message only if its last hop runs from the identity the link proved for the opener to its own identity and the input the stream reached. The opener's port name in that hop is the opener's word; the identity is proven. Earlier hops are the sender's claim: they are given as written and checked by nobody at this layer. Signing a hop needs the record's keys and is not here.
- **No hop for a wall.** Every hop runs between two cells at the same level. The wall (layer 5) adds a hop that ends on a socket of the holder's board; the frame's form already holds it, since a hop is any two plugs.

### Finishing and the answer back

- **One way.** Messages flow from the output to the input. The stream's other direction carries one line at the end: `done`, once the receiving end has given the end of the stream, or `refused: <reason>` when it refused a frame. The receiving end then finishes its side.
- **A finish that says everything was read.** `finish` finishes the opener's side and waits, until the caller's deadline, for that line, reading at most 32 bytes. `done` is success: every message was taken off the stream by the receiving end. A refusal gives its reason. Anything else, a cut, a close or the deadline, is the link's error. The connection is closed when `finish` returns, as the port says the opener closes it.
- **No receipt per message.** As in Erlang, a send does not wait. A caller that must know a message arrived finishes the wire, or sends on a wire the other way.

### A cut, and a replug

- **A cut is said at both ends.** The receiving end's next receive gives the link's error, never the end; the opener's next send or its finish gives the link's error. A stream that ends inside a message is refused as `malformed`, never read as a clean end, as the link's law asks.
- **No opening again by itself.** A wire that failed is over; the caller opens the output again, and the plug is read again then. A wire that reconnects without being asked would be a connection the runtime makes for itself.
- **A replug takes effect at the next open.** The plug is read at each open, as for a slot. An open wire goes on to the cell it reached until it is finished.

### Settings stay as they are

The plug's `Settings` give the addresses for an identity from a synchronous function. The wire takes addresses exactly as a slot does, from the caller, who knows them before the open: in the tests, from the endpoints it made. Nothing at this layer finds an address by asking someone, so nothing consumes an asynchronous lookup, and "build nothing before something consumes it" keeps it as it is. The reach (layer 13), which finds a peer's addresses from its page or over the network, is where a lookup may have to wait; it changes `Settings` then, in its own delta, and the change is local to one type.

### The delta to the plug

1. `plug` and `default` may stand on an `out` entry, in the same form, once each; an `in` entry holding either is refused.
2. `Plugs::of` gives every output and every slot in the standard order, outputs first, each with its kind and short name.
3. `plug` and `unplug` accept an output as they accept a slot; an error lists the outputs and slots.
4. `open_slot` still opens slots only. The default's one line names the port, output or slot, so the wire gives the same line for an output.

Existing scenarios keep their names, and so their tests; the tests of `conky-plug` gain the scenarios the delta adds.

### Three targets, stated per part

| Target | `conky-wire` | What stands under it |
|---|---|---|
| Host (Linux, macOS, Windows) | Builds; the suite runs on the memory body and on the network body on loopback | Both homes; both link bodies |
| `wasm32-unknown-unknown` (browser) | Builds whole, with no feature; wires run where a caller drives the life | The memory home and the memory body |
| `wasm32-wasip2` (component) | Builds whole, with no feature; runs where a caller drives the life; no test runs it as a component | Both homes; the memory body. The network body does not build there (the link's spec), so a component reaches a wired cell when the room's layer adds a body the host hands in |

Nothing in the crate is left out for a target: it uses no file, clock, randomness or runtime of its own. Deadlines are futures the caller gives, as in the layers below.

The checks: `cargo check -p conky-wire --target wasm32-unknown-unknown`, `cargo check -p conky-wire --target wasm32-wasip2`, and `cargo tree -p conky-wire -e features,normal` holding no `iroh` and no `tokio` feature beyond `sync`, each added to `scripts/check` beside the plug's.

### Dependencies

No crate from outside the workspace. One new crate of the workspace, the layer's own, as every layer has.

| Crate | Version | Licence | Where | Why |
|---|---|---|---|---|
| `conky-plug` | workspace | MIT or Apache-2.0 | dependency | The output's plug, `Settings`, the default and its reason |
| `conky-port` | workspace | MIT or Apache-2.0 | dependency | `open_from`, `Incoming`, the board |
| `conky-cell` | workspace | MIT or Apache-2.0 | dependency | The cell and its current description |
| `conky-link` | workspace, default features off | MIT or Apache-2.0 | dependency | `Identity`, the stream traits, the link's errors |
| `tokio` | 1.54.1, `sync` | MIT | dependency, only if a wake signal is needed | Already built for the layers below with exactly this feature |
| `conky-link` with `iroh`, `tokio` with its runtime | workspace, 1.54.1 | as above | development only | The suite on the network body, as in the plug's tests |

Weighed and not taken: `tokio-util` for its length-delimited codec (it needs `tokio`'s I/O traits and brings a binary form); a varint crate (a form nobody reads by eye); putting the wire inside `conky-plug` (one crate fewer, but each layer has its own crate so that each is built, checked and proven alone).

### Where the code and the tests live

`rust/crates/conky-wire/`, added to the workspace's members. One suite over the link's `Endpoint`, run on both bodies, as the plug's is. Raw frames for the refusal scenarios are written from a bare endpoint with the port's `open`. The crate's README has the table of which test holds which scenario.

## What is left to layers 5 to 7

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| 5 Wall | A cell holds cells; a hop that crosses a wall ends at a socket on the holder's board, where the holder allows or refuses it by a list on its document; a refused message stops at that wall and is reported there | No nesting; every hop runs between two cells at the same level; admission is the link's, for the whole cell, set by the caller |
| 6 Room | A component's outputs wired by its document and opened by the host, so the component reaches only its ports; a type checked by its interface | An answerer is unconfined Rust code; a type is a label; code holding a cell may open from an output by hand with the port's `open_from` |
| 7 Meter | Messages, bytes and time counted against a budget on a document, narrowed by each holder | Two fixed limits only: a body of 1,048,576 bytes and 16 hops |

## Risks / Trade-offs

- **An input answered with bytes, reached by a wire, reads frames as bytes.** Nothing in either document says which an input expects. Fallback: the type is the agreement, as at the port layer; the receiving end refuses a stream that is not frames, and the room (layer 6) checks the interface the type names.
- **Earlier hops can be forged.** Only the last hop is proven. Fallback: none before the record's keys; the layer's page and the status say so, and nothing at this layer decides anything on an earlier hop.
- **The plug opened again after it was solid.** Its spec widens in three requirements and its suite changes. Fallback: the delta keeps every scenario name, and the landing runs the plug's and the wire's suites and one full check.
- **The forecast of 0084 held only in part.** The key's form and the first line held; where the key may stand did not. Said in the decision record, so the next forecast is read with it.
- **A wire left open holds a connection.** Each wire is one connection and one stream until it is finished or cut. Fallback: the caller finishes it; sharing a connection among wires is a later change with no change to the frame.
- **A receiving end that stops reading stalls the sender.** The stream's flow control makes a send wait. Fallback: the caller races a send against its own deadline; `finish` takes a deadline.
- **16 hops is a guess.** No wiring in hand comes near it. Fallback: the limit is one constant, and the meter can narrow it per document.
- **A finish with no `done` cannot say how many messages arrived.** Fallback: a caller that needs it sends a count in its own messages, or waits for a reply on a wire the other way.
