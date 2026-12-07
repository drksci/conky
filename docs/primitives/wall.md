---
kind: primitive
title: The wall
status: current
date: 2026-12-07
source: maintainers
---

# The wall

> [!NOTE]
> Layer 5 of the Rust core ([decision 0086](../decisions/0086-a-cell-holds-cells-and-a-socket-in-its-wall-is-a-port.md)), standing on [the wire](wire.md), [the plug](plug.md), [the port](port.md), [the cell](cell.md) and [the link](link.md). It lives in `rust/crates/conky-wall/`, beside the Python reference, which does not use it. It is specified in `openspec/specs/wall/spec.md`.

## Overview

A hotel keeps its guests' rooms behind a front desk. A letter for a guest goes to the desk, the clerk checks the sender against the list for that desk, and a porter carries it up. A guest who writes to the street gives the letter to the desk first. Nobody walks the corridors without the clerk, and the clerk's list is pinned on the clerk's own wall.

A cell holds cells by the field `holds` on its own description. A held cell admits and dials only its holder, the cells beside it and the cells it holds, so it cannot be reached or reach out except through a socket on the holder's board. A socket is a port of the kind `wall`, opened as an input and opened from as an output. Its `plug` says where a crossing goes on, and its `admit` says who may cross.

```text
---
cell: 1
identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
name: hall
ports:
- name: door
  kind: wall
  type: text/plain
  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'
  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025
- name: post
  kind: wall
  type: text/plain
  plug: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025/take
  admit: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c'
holds:
- identity: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c'
---
```

`door` leads in to the held cell's input `take` and lets one outside cell through. `post` leads out to an outside cell's input and lets the held cell through. `cat description.md` shows who holds whom and who may cross where.

## Admission on the page

Every `in` and `wall` entry carries `admit`: identities separated by one space. No `admit` admits nobody. The cell's link admission is the union of those lists, plus what the wall adds, and the caller's link settings carry none: a start whose settings admit an identity is refused. A port refuses an opener its list does not hold with the reason `admit`, naming the identities it admits, before `ok`, so an identity admitted at one socket opens no other. A change to `admit` or `plug` takes effect at the next crossing. A held cell's narrowing to the inside is read when it starts, so a cell held while the holder runs is admitted after both start again.

The link gains a dial list, the outward twin of `admit`. A held cell's endpoint dials only the inside set, so a plug straight out falls to its default and says why.

## A crossing

`start` takes the cell, the holder's description when the cell is held, the settings, the caller's answerers, the settings and deadlines for wires on, and a report. Every wall port of the cell is answered by the wall. For each stream:

| Step | What happens |
|---|---|
| The list | The port layer refuses an opener the entry does not list, with `admit`, before `ok`; nothing is dialled on |
| Open onward | The wall opens a wire on the same wall port. If that gives the default (no plug, or a plug that cannot be opened), the wall refuses the opener with `wall` before reading and reports |
| Each message | The wall sends it on with its hops and one more, from the wall port to the plug. A send that fails refuses the opener with `wall` or `hops` |
| The end | The wall finishes the wire on. Only when that succeeds does it write `done` to its opener; otherwise it refuses with `wall` and reports |

The last hop is checked at each socket against the identity the link proved, unchanged from the wire. A crossing is two wires, each opened with the port layer's first line, and the frame is unchanged. A refusal goes no further than the socket that gave it. The holder's report is handed a `Refusal` naming the socket, the opener, the plug tried and why, in one line that says what to do.

Because `done` is held back, an opener's finish through a wall port succeeds only if every wall on the way finished onward. It says that each wall read every message and finished, not that the cell beyond acted on them. A holder may itself be held: a crossing two walls deep passes a socket on each board, judged by each list, one hop added at each.

The exit test is the same crossing on the memory body in one process and on the network body on loopback.

## Targets

| Target | The wall |
|---|---|
| Host | Builds; the suite runs on the memory body and on the network body on loopback |
| `wasm32-unknown-unknown` (browser) | Builds, with no feature; the suite is not run in a browser |
| `wasm32-wasip2` (component) | Builds, with no feature; the link's network body does not build there; no test runs it as a component |

The crate uses no file, clock, randomness or runtime of its own, and `scripts/check` fails if its dependency tree holds `iroh` or a `tokio` feature beyond `sync`. The deadlines of its opens and finishes come from a function the caller gives; with none, a deadline never comes.

## What is left to later layers

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| 6 Room | A held cell's program runs as a component whose only body of the link is one its holder hands in; a type checked by its interface | A held cell's code is unconfined; code that holds a cell's secret can still open an endpoint with any settings |
| 7 Meter | Messages, bytes and time counted against a budget | Nothing is counted; a stalled cell can hold a wall open |
| 10 Rule | A rule that names a group in place of a list of identities | A list on a page, at most 4096 bytes for the whole description, about forty identities |
| 19 Supervisor | A held cell restarted when its holder's page changes | `holds` is read at start |

## What is not built

A held cell's code is not confined. The narrowing of a held cell is read when it starts. A failure further in after the last finish is not carried back, and `done` from a wall port says the wall read every message and finished onward. Nothing is counted. Held cells are started where the holder's description is in hand, so a held cell on another machine waits for later layers. Refusals are reported to the caller and kept nowhere. The suite is not run inside a browser or as a component.
