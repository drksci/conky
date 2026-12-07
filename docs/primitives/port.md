---
kind: primitive
title: The port
status: current
date: 2026-12-07
source: maintainers
---

# The port

> [!NOTE]
> Layer 2 of the Rust core ([decision 0083](../decisions/0083-a-cell-declares-its-ports-in-its-description.md)), standing on [the cell](cell.md) and [the link](link.md). It lives in `rust/crates/conky-port/`, beside the Python reference, which does not use it. It is specified in `openspec/specs/port/spec.md`.

## Overview

The back of a home router has a row of labelled sockets, each for one kind of plug, and a printed label on the case that lists them. A plug pushed at the bare case goes nowhere, and someone who tries the wrong socket is shown the label. A cell's board is that case: the complete list of what may be said to it and what it gives out, written on the page that says who the cell is, and held at its edge.

A **port** is a name, a kind and a type. The kind is `in` (the cell takes something in there), `out` (the cell gives something out there) or `slot` (something else must fill it). The type is a label such as `text/plain`, equal to another only when it is the same characters. A **board** is a cell's ports in the standard order, inputs then outputs then slots, each with a short name: `in0`, `out0`, `slot0`.

## Declared in the description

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

The board is the `ports` field of the cell's description. It is read from the description when the cell is started. A cell with no field has the empty board. A reader skips a key of an entry it does not know. Whoever may ask a cell to describe itself learns its board from the same answer: there is no second listing.

## One protocol, one first line

A cell started with its board accepts `conky/cell/1` and `conky/port/1` and no other label. A stream on `conky/port/1` begins with one line, a port's name, a space, the type sent and a line feed, at most 98 bytes. The opener may write on without waiting.

```text
opener:  greet text/plain\n      then its bytes
cell:    ok\n                    then the answerer's bytes
   or:   refused: unknown\n      then the description, then the end
```

The cell checks in a fixed order and the first failure is the reason: `malformed`, `unknown`, `kind`, `type`, `admit`, `unanswered`. The reason `admit` is given to an opener that the port's own `admit` list does not hold, and the refusal names the identities the entry admits. A refusal carries the description, so the opener is told which ports exist. After `ok` the stream is the answerer's, and the cell adds nothing and frames nothing. No byte reaches an answerer before `ok`.

A running cell opens a port of another cell only from one of its own outputs or slots, and sends that port's declared type. A bare endpoint of the link, which has no board, names the type itself. `ports_of`, `open` and `open_from` take a `Dial`, the identity, addresses and time of a dial as one value. A refusal carries the cell's description as it is when the stream is refused, the same bytes an asker on `conky/cell/1` then receives, and not a copy taken when the cell was started; the board the cell enforces is still the one read when it started.

## Targets

| Target | The port |
|---|---|
| Host | Builds; the suite runs on the memory body and on the network body on loopback |
| `wasm32-unknown-unknown` (browser) | Builds, with no feature; runs where a caller drives the life, on the memory body and the memory home; the suite is not run in a browser |
| `wasm32-wasip2` (component) | Builds, with no feature; runs where a caller drives the life; the link's network body does not build there, so a component reaches other cells when the room's layer adds a body the host hands in; no test runs it as a component |

The crate uses no file, clock, randomness or runtime of its own, and `scripts/check` fails if its dependency tree holds `iroh` or a `tokio` feature beyond `sync`.

## What is left to the layers above

| Layer | What it adds on this board | What this layer does in its place |
|---|---|---|
| Plug ([the plug](plug.md), built) | What fills a slot, a default for an empty one, re-pointing | A slot is filled by a `plug` key on its entry, and a running cell opens it with `open_slot` |
| Wire | An output bound to an input as a list of hops; messages in a stream | Built ([the wire](wire.md)) |
| Wall | Built ([the wall](wall.md)) | A wall port is the fourth kind of port; admission is the `admit` line of each entry |
| Room | A component as what answers at a port, able to reach only its ports; a type that can be checked | An answerer is unconfined Rust code; a type is a label |
| Meter | A budget on a cell and its ports | Two constants: 32 connections for each cell, 32 streams for each connection |

## What is not built

A slot is filled only by the plug layer's key; a stream opened to a slot is still refused with `kind`. An output is wired by the plug layer's key and opened by [the wire](wire.md); at this layer a stream is bytes, not framed into messages, and carries no hops. A type is a name: the bytes on a stream are not checked against it. Admission is written on the page: each `in` and `wall` entry carries its own `admit` line, and an identity admitted at one port opens no other. An entry with no `admit` admits nobody. A fourth kind, `wall`, is a socket in a holder's wall, opened as an input and opened from as an output ([the wall](wall.md)). The cell's link admission is the union of the lists. "Nothing enters or leaves a cell except through a port" is true of the cell's endpoint, not of the process: an answerer is Rust code the caller gives, and nothing confines it. The board is read when the cell starts: a rewrite that changes the `ports` field is not enforced until the cell is started again, and the plug layer rewrites only `plug` lines. An admitted opener can hold streams open, and thirty-two on a connection and thirty-two connections stop a cell answering anyone else.
