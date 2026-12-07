---
kind: primitive
title: The plug
status: current
date: 2026-12-07
source: maintainers
---

# The plug

> [!NOTE]
> Layer 3 of the Rust core ([decision 0084](../decisions/0084-what-fills-a-slot-is-a-name-on-its-entry.md), widened to outputs by [decision 0085](../decisions/0085-an-output-is-wired-by-its-plug-and-a-message-carries-its-hops.md)), standing on [the port](port.md), [the cell](cell.md) and [the link](link.md). It lives in `rust/crates/conky-plug/`, beside the Python reference, which does not use it. It is specified in `openspec/specs/plug/spec.md`.

## Overview

A telephone switchboard has a jack for each line, and the operator connects a call by moving one cord from one jack to another. Neither caller rewires a telephone, and a jack with no cord gives the dial tone, which needs nothing. A slot is the jack, a plug is the cord, and the cell's own description is the board the cord is written on.

A **plug** is a cell's identity and one of its ports, written `<identity>/<port>`: 64 lowercase hexadecimal characters, `/`, and a port's name. It is kept as the key `plug` on the entry of a slot, or of an output, in the `ports` field, beside the key `default`, whose one value is `none`: nothing answers. On a slot the plug names what fills it; on an output it names where the output is wired, and [the wire](wire.md) opens it.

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

A slot or an output with no `plug` is empty, and one with no `default` has `none`. Only the entry of an output or a slot holds a plug or a default, once, and an `in` entry holds neither. The form of the `ports` field and the first line of a stream are as the port layer made them. `Plugs::of` reads every output and every slot of a description as plugged or empty, outputs first, from the description alone, so whoever holds a cell or is given its description over a link knows where each output leads and what fills each slot.

## Plug, unplug, replug

Each is a rewrite of the description that changes one line. `plug` replaces the `plug` line of a slot or an output in place, or adds it as the last line of the entry; `unplug` removes it, and an empty port is left alone. Every other byte stays, and the board is checked equal before the rewrite is kept. The rewrite is `Cell::rewrite`: one at a time under the cell's lock, refused if it changes `cell: 1`, the identity or the name, or is over 4096 bytes, and kept in the cell's home before it returns. The folder home writes `description.md.new` and renames it over `description.md`, so a reader finds the old description or the new one. A cell may be stopped or running, and a running cell gives the rewritten description to the next asker.

## Opening a slot

`open_slot` takes the cell, the slot's name, the caller's settings and a deadline, and no destination. It opens slots only; an output is opened by the wire layer, on the same plug and the same settings. It reads the plug from the cell's current description, asks the settings for that identity's addresses, and opens the plugged port with the port layer's `open_from`, from the slot: the type sent is the slot's, and the dial is made from the cell's own endpoint. The order tried is the plug, then the default.

| What happens | What is given |
|---|---|
| The plug answers | `Filled::Plugged`: the stream and the plug that answered |
| The slot holds no plug | `Filled::Default`, no dial made, the reason that the slot is empty |
| No address, nothing listening, not admitted, refused for any reason, or no answer before the deadline | `Filled::Default` with the plug that was tried and the error it gave |
| The port is not a slot (an output is not opened here), or the cell is not running | An error |

A default is said in one line that names the slot, the plug and why it was not used, and what to do next. A replug takes effect at the next open; a stream opened before it goes on to its end. A plug names no address: the addresses for an identity come from the caller's `Settings`, which by default give none and allow 5 seconds. A plug is also the key of a wall port, where it says where a crossing goes on ([the wall](wall.md)). Admission is the page's: a plugged cell answers only an opener its own `admit` lists hold.

The exit test is the middleman: a cell put between a source and a consumer by two plugs, and taken out again by one replug and one unplug, with the consumer's description the same bytes throughout and the source's differing only in its `plug` line, on the memory body and across the link on loopback.

## Targets

| Target | The plug |
|---|---|
| Host | Builds; the suite runs on the memory body and on the network body on loopback |
| `wasm32-unknown-unknown` (browser) | Builds, with no feature; plugging, rewriting and opening a slot run on the memory body with the memory home; the suite is not run in a browser |
| `wasm32-wasip2` (component) | Builds, with no feature; both homes rewrite; the link's network body does not build there, so a component reaches a plugged cell when the room's layer adds a body the host hands in; no test runs it as a component |

The crate uses no file, clock, randomness or runtime of its own, and `scripts/check` fails if its dependency tree holds `iroh` or a `tokio` feature beyond `sync`.

## What is left to layers 5 to 7

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| Wall | Built ([the wall](wall.md)): a cell holds cells and a socket in its wall is a port, whose `plug` says where a crossing goes on and whose `admit` says who may cross | A slot is not a wall port; a held cell fills a slot only through its holder's sockets |
| Room | A component's import filled by a plug; a type checked by its interface; a slot opened only by the document | An answerer is unconfined Rust code; a type is a label; a caller of the port crate can open from a slot by hand |
| Meter | A budget on what a plugged stream spends | Nothing is counted |

## What is not built

A rewrite is not a signed event, keeps no history and is judged by no rule: until rules exist, whoever holds the cell in code may rewrite any further field. A hand edit of `description.md` while the cell runs is read when the cell is next opened. The one default is `none`. A plug names an identity and not a name a person chose, and the addresses come from the caller. One plug names one cell: there is no choice among many. A type is not checked against the bytes. Two processes rewriting one folder home could lose one rewrite, and the rename is not synced to disk, so a power cut may lose the last one. The suite is not run inside a browser or as a component.
