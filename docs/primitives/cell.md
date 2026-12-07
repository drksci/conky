---
kind: primitive
title: The cell
status: current
date: 2026-12-07
source: maintainers
---

# The cell

> [!NOTE]
> Layer 1 of the Rust core ([decision 0082](../decisions/0082-a-cell-is-a-key-with-a-name-kept-at-home.md)), standing on [the link](link.md). It lives in `rust/crates/conky-cell/`, beside the Python reference, which does not use it. It is specified in `openspec/specs/cell/spec.md`.

## Overview

A cell is a key with a name, kept at home. It is made once, started, stopped and started again as the same cell, and any cell that reaches it over a link and is admitted can ask what it is. Everything above this layer (ports, rooms, records, pages) is a case of a cell.

A cell has two halves. What it is, its **description**, is its identity and its name, what the layers above declare of it, and what it says of itself, and travels. Where it runs, its secret, its addresses and whether it is running, stays on the machine, and none of it appears in the description.

The description is a document in the form of a page: frontmatter between two `---` lines, then a Markdown body.

```text
---
cell: 1
identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
name: ada
---
I keep the door.
```

The text form is at most 4096 bytes, body included. A layer above declares a field of its own, such as `ports` ([the port](port.md)), and the cell keeps it as written: reading a description and writing it again gives the same bytes. A value is written plain when it starts with a letter and holds only letters, digits, spaces and `_ - . / +`, and is not `true`, `false` or `null`; otherwise it is written between single quotes. A name is 1 to 64 characters with no control character and no space at either end. It is a label, not unique, and fixed when the cell is made.

All reading and writing of frontmatter goes through one module, `conky_cell::frontmatter`. Reading is `saphyr` 0.4.1 (YAML 1.2), behind a narrow set of calls, so a caller never sees its types.

## The home

A home keeps a cell between runs: its secret and its description, and nothing else. It has two bodies.

| Home | What it is | Needs |
|---|---|---|
| Memory home | A value the caller holds. A cell made in it lives as long as the value does | Nothing, and builds on every target |
| Folder home | A folder the caller names with two files: `secret`, 64 lowercase hexadecimal characters and a line feed, and `description.md` | A file system |

The secret is written first, never over an existing file, and on Unix with mode `0600`. The description is written last, so a making cut short opens to an error that names the missing file. On Windows the secret takes the folder's permissions. Opening checks that the description names the identity of the secret beside it.

## Life and the one question

`Cell::start` opens an endpoint of the body the caller chose from the secret, adds the label `conky/cell/1` to the caller's settings and changes nothing else, so a cell answers only the identities its description admits and nobody by default: the cell's link admission is the union of the `admit` lists of its `in` and `wall` entries (and what a wall adds), read from the page at each connection, and the caller's settings carry none. A start whose settings admit an identity or carry a decision is refused, so no second place says the same thing. It returns the cell's `Life`, a future the caller drives as a task or as a whole process. The cell starts no thread, runtime or program.

The question is the label. The asker opens a stream and finishes it without writing. The cell writes its description and finishes. The asker checks that the answer is well formed, within 4096 bytes, and names the identity the link proved. A cell holds at most 32 connections at once, each answered by a future of its own.

A layer above registers further protocol labels with `Cell::start_with`, each with an answerer that is handed every admitted connection made for that label, and the cell starts no label that was not registered. A running cell lends its endpoint with `Cell::dial`, so that a layer above dials from the cell's own identity. A stop that arrives while the cell is starting is honoured: the endpoint is closed and the start is refused.

`ask`, `Cell::ask` and `Cell::dial` take a `Dial`: the identity to reach, the addresses to try and the time a dial may take, as one value.

## Rewriting the description

`Cell::rewrite` changes the description of a stopped or running cell. The caller's change is given the description as it is and returns the text of the new one; rewrites of one cell are made one at a time, each from what the last left. The new description must keep `cell: 1`, the identity and the name, have the form of a description and be at most 4096 bytes, or the rewrite is refused and the home and the cell are as they were. The home keeps the new description before the rewrite returns and replaces the old one whole: the memory home replaces its value, and the folder home writes `description.md.new` and renames it over `description.md`, so the folder still holds two files. From then on the cell gives the new description to every asker and, through a `Current` handle, to a layer above. `Cell::description` gives the description by value. A rewrite keeps no history and no rule judges it; a hand edit of `description.md` while the cell runs is read when the cell is next opened.

## Targets

| Target | The cell and the memory home | The folder home |
|---|---|---|
| Host | Build and run the suite, on both link bodies | Builds and runs the suite |
| `wasm32-unknown-unknown` (browser) | Build; the suite is not run in a browser | Not built, since a browser has no file system |
| `wasm32-wasip2` (component) | Build, on the link's memory body | Builds; works where the host hands the component a folder, not proven by a run |

The crate does not make a caller build the link's network body or any `tokio` feature beyond `sync`; `scripts/check` fails if its dependency tree says otherwise.

## What is not built

Rooms and meters; ports ([the port](port.md)) and plugs ([the plug](plug.md)) stand on this layer. A cell answers one fixed question of its own. It is not found by its name, and a name is not changed. Nothing restarts a cell that stops, nothing prevents two processes from starting one folder's cell at once, and keys are not rotated or used to sign. An admitted asker that never closes holds one of the 32 places.
