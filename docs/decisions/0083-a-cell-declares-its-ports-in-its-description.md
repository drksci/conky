---
kind: decision
title: A cell declares its ports in its description
status: accepted
date: 2026-12-07
source: maintainers
arch:
  covers:
  - part.core.rust
  items:
  - kind: unplaced
    name: a cell declares its ports in its description
    text: The port, layer 2 of the Rust core, is a name, a kind and a type; a cell's board of ports is declared in the `ports` field of its description, which is a document in the form of a page, and held at the cell's edge.
---

# 0083 A cell declares its ports in its description

## Context

- [Decision 0081](0081-the-core-is-rebuilt-in-rust-layer-by-layer.md) says nothing enters or leaves a cell except through a port. [Decision 0082](0082-a-cell-is-a-key-with-a-name-kept-at-home.md) gave the cell one fixed question and a description of three lines of `field: value`.
- Every actor in conky is a page, and a page is how a thing describes and configures itself. The line form of 0082 was the one self-description in the runtime that was not a document. A board written in a second small format beside it would lose the idea at the lowest layer that has anything to say.
- [Decisions 0052](0052-wires-attach-to-port-boards-and-parents-broker-crossings.md) and [0059](0059-ports-are-bright-labelled-blocks-on-paired-boards.md) draw a cell's sockets as one board in a standard order with short names. Here the board becomes something the runtime holds.

## Decision

- **The description is a document in the form of a page**: `---`, frontmatter whose first field is `cell: 1` and that holds `identity` and `name`, `---`, and a Markdown body ended by a line feed, in at most 4096 bytes. A field the cell does not know is kept as written, so reading and writing again gives the same bytes. The folder home's file is `description.md`. The line form is removed, not kept beside the new one.
- **One module reads and writes frontmatter**, `conky_cell::frontmatter`, with a narrow set of calls. Reading is YAML 1.2 by `saphyr` 0.4.1, taken with the owner's approval on 7 December 2026 (MIT or Apache-2.0; its tree is `saphyr-parser`, `hashlink`, `ordered-float`, `thiserror` and `arraydeque`), and it builds for the host, `wasm32-unknown-unknown` and `wasm32-wasip2`. A line scanner of the project's own runs first and fixes the form a description keeps (a block mapping of `name: value` lines with the lines under each), so that every byte is kept; `saphyr` then reads what the scanner let through, so that nothing in a description is invalid YAML. Writing is the project's own and narrower than YAML: a value is plain when it starts with a letter, holds only letters, digits, spaces and `_ - . / +`, does not end in a space and is not `true`, `false` or `null`; otherwise it is between single quotes with each quote doubled. The module's calls hide the reader, so a different one replaces it with no caller changed.
- **A port is a name, a kind and a type.** The name is 1 to 32 characters of lowercase letters, digits and hyphens, starting with a letter. The kind is `in`, `out` or `slot`. The type is a label of 1 to 64 printable ASCII characters with no space, compared for equality, and the bytes on a stream are not checked against it.
- **A board is a cell's ports in the standard order**, inputs, then outputs, then slots, each kind in declared order, with no name twice. A port's short name is the prefix of its kind and its index among that kind from 0. It is declared in the `ports` field, a block sequence of entries with the keys `name`, `kind` and `type`, and is fixed when the cell is made. A key of an entry that a reader does not know is skipped.
- **Listing is the description.** There is no second listing: an asker reads the board from the description the cell already gives on `conky/cell/1`.
- **One label, `conky/port/1`.** A stream begins with one line, a name, a space, a type and a line feed, at most 98 bytes. The cell answers `ok` and hands the stream to the answerer for that port, or writes `refused: ` with a reason (`malformed`, `unknown`, `kind`, `type` or `unanswered`, the first that holds), then its description, and finishes. The opener is thereby told which ports exist. A cell started with its board accepts `conky/cell/1` and `conky/port/1` and no other label, and a running cell opens a port only from one of its own outputs.
- **In the cell:** further labels that a layer above registers, each with an answerer driven in the cell's life and counted among its 32 connections; the endpoint the cell lends for a layer above to dial from; and a stop that arrives while a cell is starting, which is honoured and no longer dropped.

## Prior art

ALPN (RFC 7301) is the link's label, used for one label here, since labels are fixed when an endpoint is opened and a board that grew by a write would need the endpoint opened again. libp2p multistream-select gave the first line, the answer line and sending without waiting; its varint lengths, its `ls` and its bare `na` are not taken. The shape of iroh's protocol router (a label and what answers it) is taken for further labels, without its type, which needs the iroh body and a runtime. The WebAssembly component model's worlds, LV2's port documents and D-Bus introspection are the same idea: a thing's complete typed list of openings, declared in its own document. Cap'n Proto interfaces and Erlang ports were weighed and are not used. `saphyr` was weighed against a reader of the project's own for a closed subset of YAML; the owner chose `saphyr`.

## Consequences

- A description written by the line form of layer 1 is not read. Nothing is released and no such home exists outside a test, so no alias is kept.
- Slots hold nothing, an output is bound to nothing, a stream is bytes and a type is not checked. Admission is for the whole cell. An answerer is Rust code that nothing confines. These are the plug, wire, wall, room and meter layers.
- A description is a valid page but not always in the reference's normal form, because the writing rule quotes some values that PyYAML leaves plain. The page's layer either normalises a description when it becomes a page of a record or widens the rule.
- The forecast that tests this cut: the plug layer names what fills a slot in the same document, by a key added to a port's entry or by a field of its own, and changes neither the form of the `ports` field nor the first line of a stream. If it must, this layer is opened again first.
