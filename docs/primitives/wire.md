---
kind: primitive
title: The wire
status: current
date: 2026-12-07
source: maintainers
---

# The wire

> [!NOTE]
> Layer 4 of the Rust core ([decision 0085](../decisions/0085-an-output-is-wired-by-its-plug-and-a-message-carries-its-hops.md)), standing on [the plug](plug.md), [the port](port.md), [the cell](cell.md) and [the link](link.md). It lives in `rust/crates/conky-wire/`, beside the Python reference, which does not use it. It is specified in `openspec/specs/wire/spec.md`.

## Overview

A pneumatic tube in an old department store runs from a counter to one office. Each canister carries a slip, and every station it passes stamps the slip. The office reads the last stamp to know which counter the canister came from, and a canister stamped too often has gone round in circles.

An output is wired by the same line that plugs a slot: the key `plug` on its entry in the `ports` field of the cell's own description, whose value names a cell and one of its inputs. The wire layer reads that line and the input on the board of the cell it names, and writes neither.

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

`cat description.md` shows each output and the line that says where it is wired. A re-plug sends the next wire somewhere else.

## Opening a wire

`open` takes the running cell, the output's name, the caller's plug settings and a deadline, and no destination. It reads the plug from the cell's current description, asks the settings for that identity's addresses, and opens the plugged input with the port layer's `open_from`, from the output: one stream on `conky/port/1`, whose first line is the port layer's, unchanged. The order tried is the plug, then the default.

| What happens | What is given |
|---|---|
| The plug answers | `Wired::Open`: the sending end and the plug that answered |
| The output holds no plug | `Wired::Default`, no dial made, the reason that the output is empty |
| No address, nothing listening, not admitted, refused for any reason, or no answer before the deadline | `Wired::Default` with the plug that was tried and the error it gave |
| The port is not an output, or the cell is not running | An error |

An answerer at an input takes the stream it is handed as the receiving end of a wire with `Receiver::new`. A stream not taken so stays bytes. Whether an input takes bytes or messages is chosen by its answerer in code, and nothing in either document says which.

## Messages

A message is a body of 0 to 1,048,576 bytes and the list of hops it took. A caller makes one with no hops; the wire adds them. It is framed on the one stream as a text head line with the hop count and the length in decimal, one line per hop, first first, and exactly the body.

```text
message 2 5
3a…/news 9c…/take
9c…/news 3d…/take
hello
```

The identities are cut short here; on the stream each is 64 characters, and the body ends the frame with no line feed of its own. A head line is at most 32 bytes and a hop line at most 196, so a receiving end reads a bounded line and never scans a body for a delimiter.

| Rule | What it means |
|---|---|
| Each crossing adds one hop | The sending cell's identity and output, then the wire's plug. A message passed on keeps its earlier hops and gains one |
| The last hop is checked | It must run from the identity the link proved for the opener to the receiving cell's own identity and the input the stream reached. Earlier hops are the sender's claim and are not checked |
| At most 16 hops | The sender is told at the 16th, so a loop of wires stops |
| A frame that is not one is refused | `refused: <reason>` with the first of `malformed`, `hops`, `size` and `route` that holds; the receiving end finishes and reads no more |
| Order is kept | Messages arrive in the order sent, each with its body unchanged |

## Finishing, a cut and a replug

`finish` finishes the opener's side and waits, until the caller's deadline, for the receiving end's answer. The receiving end writes `done` once it has given the end of the stream, so a finish that succeeds says every message was read. A receiving end may hold `done` back (`Receiver::holding_done`) and write it later (`Receiver::done`), or refuse the stream instead with a reason (`refuse_with`), so that the opener's finish says what it decided after passing every message on; the wall does this. `refused: <reason>` is an error with the reason, and anything else is an error. The connection is closed when `finish` returns. No message is acknowledged on its own, and a send does not wait for the receiver.

A cut is said at both ends. The receiving end gives the link's error and never the end, the opener's next send or finish gives the link's error, and a stream that ends inside a message is refused as `malformed`. A wire that failed is over: the caller opens the output again, and the plug is read again then. A replug takes effect at the next open, and an open wire carries messages to the cell it reached until it is finished.

The exit test is the same two cells and the same three bodies, run once on the memory body in one process and once on the network body on loopback: the same hop, the end, and a finish that succeeds.

## Targets

| Target | The wire |
|---|---|
| Host | Builds; the suite runs on the memory body and on the network body on loopback |
| `wasm32-unknown-unknown` (browser) | Builds, with no feature; wires run on the memory body with the memory home; the suite is not run in a browser |
| `wasm32-wasip2` (component) | Builds, with no feature; the link's network body does not build there, so a component reaches a wired cell when the room's layer adds a body the host hands in; no test runs it as a component |

The crate uses no file, clock, randomness or runtime of its own, and `scripts/check` fails if its dependency tree holds `iroh` or a `tokio` feature beyond `sync`.

## What is left to layers 5 to 7

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| Wall | Built ([the wall](wall.md)) | A wire also runs from a wall port and to one; a receiving end may refuse its stream with the reason `wall` and may hold `done` back |
| Room | Built ([the room](room.md)) | A receiving end may refuse its stream with the reason `room`, which says the program half of the receiving cell refused a message or was stopped, and the opener's finish says to read that cell's report. A type is still a label, and a body is not checked against it |
| Meter | Messages, bytes and time counted against a budget on a document | Two fixed limits only: a body of 1,048,576 bytes and 16 hops |

## What is not built

Earlier hops are the sender's claim: they are not checked and not signed. One output is wired to one input; fan-out is a cell with several outputs. Messages flow one way, from the output to the input, and a reply is a wire the other way. No message is acknowledged on its own. A wire does not open again by itself after a cut, and each wire is one connection. A type is a label, and a message's body is not checked against it. An input answered with bytes that is reached by a wire reads frames as bytes. The two limits are fixed and nothing is counted. No message is kept in a history. The suite is not run inside a browser or as a component.
