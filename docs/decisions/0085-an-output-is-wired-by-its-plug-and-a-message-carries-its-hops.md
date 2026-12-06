---
kind: decision
title: An output is wired by its plug and a message carries its hops
status: accepted
date: 2026-12-07
source: maintainers
arch:
  covers:
  - part.core.rust
  items:
  - kind: unplaced
    name: an output is wired by its plug and a message carries its hops
    text: The wire, layer 4 of the Rust core, is the key `plug` on an output's entry, opened with no destination in the call; what flows along it is messages, a text head line with a hop count and a length, a line per hop and the body, each crossing adding one hop.
---

# 0085 An output is wired by its plug and a message carries its hops

## Context

- [Decision 0084](0084-what-fills-a-slot-is-a-name-on-its-entry.md) wrote what fills a slot as the key `plug` on the slot's entry, and left an output bound to nothing: its caller named a destination each time. Its forecast was that the wire would add keys to an entry and change neither the `plug` key nor the first line of a stream.
- [Decision 0081](0081-the-core-is-rebuilt-in-rust-layer-by-layer.md) puts the wire fourth: a connection as a list of hops, the same in one process and across a link, with typed messages between plugged ports. [Decision 0052](0052-wires-attach-to-port-boards-and-parents-broker-crossings.md) said every connection is a list of hops, each hop ending on a socket of a board.
- Every stream so far carries bytes with no shape, so a cell that passes something on cannot say where it came from, and nothing marks one message from the next.

## Decision

- **An output is wired by the key `plug` on its entry**, in the same written form as a slot's, and so is its `default`. One word names one cord: on a slot the plug names what fills it, on an output it names where the output leads. Plugging, unplugging and replugging an output rewrite one line, as for a slot. `Plugs::of` gives every output and every slot, outputs first; `open_slot` still opens slots only; an `in` entry holds neither key.
- **A wire is opened from an output with no destination in the call.** `open` reads the plug from the cell's current description, takes the addresses from the caller's plug settings, and opens one stream on `conky/port/1` from the output, so the first line is the port layer's, unchanged. An empty output, or a plug that cannot be opened, gives the output's default with the reason and is never an error. The wire layer writes no document.
- **A message is a body of up to 1,048,576 bytes and its hops, framed on one stream.** The frame is a text head line `message <hops> <length>` with decimal numbers, one line per hop, first first, each two plugs in written form, and then exactly the body. The head is at most 32 bytes and a hop line at most 196, so a receiving end reads bounded lines and never scans a body for a delimiter.
- **Each crossing adds one hop**: the sending cell's identity and output, then the wire's plug. The receiving end checks that the last hop runs from the identity the link proved for the opener to its own identity and the input the stream reached, and gives every earlier hop as written. A message crosses at most 16 hops, so a loop of wires stops, and the sender is told.
- **A frame that is not one is refused** with the first reason that holds, in the order `malformed`, `hops`, `size`, `route`: the receiving end writes `refused: <reason>`, finishes and reads no more. A stream that ends inside a message is `malformed`, never a clean end.
- **A finish says every message was read.** The receiving end writes `done` once it has given the end; `finish` finishes the opener's side and waits, until the caller's deadline, for that line. `done` is success, `refused: <reason>` is an error with the reason, and anything else is an error. A cut is the link's error at both ends.
- **The plug's `Settings` stay synchronous.** Nothing at this layer finds an address by asking someone, so nothing consumes an asynchronous lookup. The reach, where a peer's addresses are found, changes the type when it needs to.
- **Whether an input takes bytes or messages is chosen by its answerer in code.** `Receiver::new` takes the stream it is handed; a stream not taken so stays bytes.

## Prior art

Read from the projects' own documentation as known on 7 December 2026; none is a dependency. NATS frames a message as a text line with a byte count and then the bytes, which is the head line taken, without its subjects and broker. `tokio-util`'s length-delimited codec and Protocol Buffers' varint framing put a binary length before each frame; a length that cannot be read in a dump was not worth the few bytes saved, and the codec needs I/O traits the link's streams do not implement. Erlang sends without waiting, keeps order between one pair, and tells both ends of a failure, as a wire does. Flow-based programming binds a named output to one input outside the component's code, which an output's plug does from the cell's own page; Node-RED keeps the wires on the sending node. Email's `Received:` lines, HTTP's `Via` and a time to live add a mark at each relay and bound a loop, which is the hop and the limit of 16. No crate is added.

## Consequences

- The forecast of 0084 held for the form of the key and the first line of a stream, and did not hold for where the key may stand: the plug's spec widens from a slot's entry to an output's or a slot's. The plug was opened again after it was solid, as a delta, with every existing scenario keeping its name.
- Earlier hops are the sender's claim. Only the last is checked against what the link proved, and no hop is signed; nothing at this layer decides anything on an earlier hop.
- A wire is one connection and one stream until it is finished or cut, and it does not open again by itself. A receiving end that stops reading stalls the sender, so a caller races a send against its own deadline.
- Messages flow one way, none is acknowledged on its own, one output is wired to one input, and nothing is counted. Walls (layer 5) add a hop that ends on a socket of a holder's board without changing the frame; rooms (layer 6) check a type; meters (layer 7) can narrow the two limits.
- An input answered with bytes that is reached by a wire reads frames as bytes. The type is the agreement, and the room checks the interface it names.
- The next forecast: the wall adds a hop at each socket a message crosses, with neither the form of the frame nor the first line of a stream changed. If it must change either, this cut was wrong.
