# wall Specification

## Purpose

Layer 5 of the Rust core: a cell holds cells, and every crossing of its wall is a port of kind `wall` on its board, where the proven opener is checked against the entry's `admit` list written on the page and the message is wired on with one hop added; a held cell admits and dials only its holder, its siblings and what it holds.

## Requirements

### Requirement: A holder names the cells it holds in its description

The cells a cell holds SHALL be written in its description, in the field `holds`: a block sequence with one entry for each held cell, holding the key `identity` once, its value a cell's identity written by the description's rule for a value. A key of an entry the wall does not know SHALL be skipped. No identity SHALL be held twice, and a cell SHALL NOT hold itself. A cell with no `holds` field SHALL hold nothing.

#### Scenario: A holder in its description

- **WHEN** a cell named `hall` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and the board `door` (`wall`, `text/plain`), then holds `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c`, `door` is plugged to the port `take` of that cell, and `door` admits `fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: hall`, `ports:`, `- name: door`, `  kind: wall`, `  type: text/plain`, `  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'`, `  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`, `holds:`, `- identity: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c'`, `---`

#### Scenario: A holds field that is not one

- **WHEN** the wall is read from a description whose `holds` field is a single value, has an entry with no `identity`, has an `identity` that is not an identity, holds one identity twice, or holds the cell's own identity
- **THEN** no wall is given, and the error says which of these was wrong and that `holds` is a list of entries, each with the identity of another cell, once

#### Scenario: A key from a later layer in a held entry

- **WHEN** the wall is read from a description whose one `holds` entry also holds the key `signers` with any text
- **THEN** the cell is read as holding that identity, and no error is returned

### Requirement: Holding rewrites the description

Holding a cell SHALL add its entry as the last entry of `holds`, adding the field as the last field when there is none; letting it go SHALL remove its entry, and the field with its last entry. Each SHALL be a rewrite through the cell, kept in its home, and every other byte SHALL stay.

#### Scenario: Held and let go

- **WHEN** a cell that holds nothing holds one cell and then lets it go
- **THEN** after the hold its description has one more field, `holds`, as its last, and after letting go the text form is exactly what it was before the hold

#### Scenario: Holding what is not a cell to hold

- **WHEN** a cell holds its own identity, or an identity it already holds
- **THEN** nothing is rewritten, and the error says which and what to do instead

### Requirement: A cell inside cannot be reached except through its holder

A held cell, started through the wall with its holder's description, SHALL admit at the link exactly its holder, the other cells its holder holds and the cells it holds itself, and SHALL dial only those, whatever its own `admit` lists name. Its `admit` lists SHALL still decide each port. A start SHALL be refused when the holder's `holds` does not list the cell. A cell outside SHALL reach a held cell only through a socket on the holder's board.

#### Scenario: A cell outside cannot open a held cell's port

- **WHEN** `hall` holds `room`, `room` is started through the wall with an answerer at `take`, `take` admits `hall` and `out`, and `out` opens `take` of `room` directly
- **THEN** no connection is made, the answerer is handed nothing, and `out`'s error is the link's refusal by `room`

#### Scenario: A cell outside cannot ask a held cell

- **WHEN** `room`'s `admit` field lists `out`, and `out` asks the held `room` to describe itself
- **THEN** no description is given, and the error is the link's refusal by `room`

#### Scenario: A held cell reaches its holder and the cells beside it

- **WHEN** `hall` holds `room` and `nook`, both started through the wall, and `room` asks `hall` and then `nook` to describe themselves
- **THEN** both descriptions are given

#### Scenario: A held cell cannot wire straight out

- **WHEN** the held `room`'s output `news` is plugged straight to `<identity of out>/take`, `take` admits `room`, and `room` opens a wire on `news`
- **THEN** the result is the default `none`, with the plug and the link's error that `room` may dial only the identities its caller listed

#### Scenario: A cell its holder does not hold

- **WHEN** a cell is started through the wall with the description of a holder whose `holds` does not list it
- **THEN** the start is refused, the cell is stopped, and the error names the holder and says to hold the cell there first

### Requirement: A holder admits the cells it holds

A cell started through the wall SHALL admit at the link, beside what its `admit` lists give, the cells its `holds` lists, read from its description as it is at each connection, so that a cell it holds can reach it. Which of its ports a held cell may open SHALL still be decided by each port's `admit`.

#### Scenario: A held cell opens a wall port of its holder

- **WHEN** `hall`'s only `admit` list is on its wall port `post` and names `room`, `hall` holds `room`, both are started through the wall, and `room` opens `post` naming its type
- **THEN** the stream is answered by the wall at `post`

#### Scenario: A held cell at a port that does not admit it

- **WHEN** `hall` holds `room`, and `room` opens `hall`'s input `greet`, whose `admit` does not list it
- **THEN** the stream is refused with the reason `admit`

#### Scenario: Held after the start

- **WHEN** a running `hall` comes to hold `nook`, `post` is set to admit `nook`, `nook` is started through the wall, and `nook` opens `post`
- **THEN** the stream is answered by the wall at `post`, with no restart of `hall`

### Requirement: A crossing ends at a socket on the holder's board and goes on from it

What answers at each wall port of a cell started through the wall SHALL be the wall: for each stream the port layer let through, it opens a wire on the same wall port to where its `plug` names, takes the stream as a wire, and sends on every message received, in order, hops kept and one added from the wall port. The direction SHALL be where the plug points: in to a held cell, or out past the wall. The caller SHALL NOT give an answerer for a wall port.

#### Scenario: Through the wall inward

- **WHEN** `hall` holds `room`, `hall.door` admits `out` and is plugged to `<identity of room>/take`, `room.take` admits `hall`, `out.news` is plugged to `<identity of hall>/door`, and `out` sends `a`
- **THEN** `room` receives `a` with two hops: from `<identity of out>/news` to `<identity of hall>/door`, then from `<identity of hall>/door` to `<identity of room>/take`

#### Scenario: Through the wall outward

- **WHEN** `hall` holds `room`, `room.news` is plugged to `<identity of hall>/post`, `hall.post` admits `room` and is plugged to `<identity of out>/take`, `out.take` admits `hall`, and `room` sends `a`
- **THEN** `out` receives `a` with two hops: from `<identity of room>/news` to `<identity of hall>/post`, then from `<identity of hall>/post` to `<identity of out>/take`

#### Scenario: Messages cross in order

- **WHEN** `out` sends `a`, an empty body and `c` through `hall.door` and finishes
- **THEN** `room` receives the three bodies in that order and then the end, and `out`'s finish succeeds

#### Scenario: An answerer offered for a wall port

- **WHEN** `hall` is started through the wall with an answerer for its wall port `door`
- **THEN** the start is refused, the cell is stopped, and the error names `door` and says that a wall port is answered by the wall

### Requirement: A crossing is judged at the socket by its list

A crossing SHALL be judged at the wall port by its `admit` list, by the port layer, before `ok` and before the wall dials on: an opener the list does not hold SHALL be refused there with the reason `admit`, nothing SHALL be handed to the wall, and nothing SHALL be dialled on. A change to `admit` or `plug` SHALL take effect at the next crossing, with no restart.

#### Scenario: An opener the wall does not admit

- **WHEN** `hall.greet` admits `other`, `hall.door` admits `out` only, and `other`, whose output is plugged to `<identity of hall>/door`, opens a wire on it
- **THEN** the wire gives the default `none` with the port layer's refusal `admit` naming `out` as the one `door` admits, `room` is handed no stream, and `hall` dials nothing on from `door`

#### Scenario: Admitted at one socket only

- **WHEN** `hall.door` admits `out` and `hall.back`, another wall port plugged to `room`, admits nobody, and `out` opens a wire through `back`
- **THEN** `room` is handed nothing, and the wire gives the default with the refusal `admit`

#### Scenario: Admitted while running

- **WHEN** `other` is refused at `hall.door`, `door` is then set to admit `other` while `hall` runs, and `other` opens a new wire and sends `b`
- **THEN** `room` receives `b`

### Requirement: A crossing that cannot go on is refused at the socket

When a wall port holds no plug, or its plug cannot be opened, the wall SHALL refuse the opener's stream with the reason `wall` before reading any message. When a message cannot be sent on (the wire on fails, or the message has crossed 16 hops), the wall SHALL refuse the opener's stream with `wall` or `hops` and read no more.

#### Scenario: A wall port with no plug

- **WHEN** `hall.door` admits `out` and holds no plug, and `out` sends `a` and finishes
- **THEN** nothing is dialled on, and `out`'s finish gives the reason `wall`

#### Scenario: A held cell that is not running

- **WHEN** `hall.door` admits `out` and is plugged to `room`, which is stopped, and `out` sends `a` and finishes
- **THEN** `out`'s finish gives the reason `wall`

### Requirement: A refused crossing is reported at the wall that refused it

Each crossing refused at a holder's wall port, by its `admit` list or because it cannot go on, SHALL be handed as it is refused to the report the holder's caller gave when starting it: the port, the opener's identity, the plug tried if any, and why, in one line that also says what to do. A refused crossing SHALL go no further than the wall that refused it: no hop past it and nothing dialled on.

#### Scenario: The report of an opener not admitted

- **WHEN** `other` is refused at `hall.door` because `door` does not admit it
- **THEN** `hall`'s report is given one refusal that names `door`, the identity of `other` and the reason `admit`, and says to add `other` to the `admit` of `door` to let it cross

#### Scenario: The report of a crossing that cannot go on

- **WHEN** `out` is refused at `hall.door` because `room`, where `door` is plugged, is stopped
- **THEN** `hall`'s report is given one refusal that names `door`, `out`, the plug `<identity of room>/take`, and the link's error

### Requirement: A cell two walls deep is reached through each wall in turn

A holder SHALL itself be able to be held. A crossing to a cell two walls deep SHALL pass through a socket on the outer holder's board and then one on the inner holder's board, each judging it by its own list, one hop added at each. A crossing refused at the inner wall SHALL stop there and be reported by the inner holder; the outer wall SHALL refuse its opener with `wall` and report that its wire on was refused.

#### Scenario: Two walls deep

- **WHEN** `hall` holds `wing`, `wing` holds `room`, `hall.door` admits `out` and is plugged to `<identity of wing>/door`, `wing.door` admits `hall` and is plugged to `<identity of room>/take`, `room.take` admits `wing`, and `out` sends `a` through `hall.door`
- **THEN** `room` receives `a` with three hops: `out.news` to `hall.door`, `hall.door` to `wing.door`, `wing.door` to `room.take`

#### Scenario: Refused at the inner wall

- **WHEN** the same, except that `wing.door` admits nobody, and `out` sends `a` and finishes
- **THEN** `room` is handed nothing, `wing`'s report names `door`, the identity of `hall` and the reason `admit`, `hall`'s report names `door` and the refusal by `wing`, and `out`'s finish gives the reason `wall`

#### Scenario: The inner holder cannot be skipped

- **WHEN** `hall` opens a wire on a wall port plugged straight to `<identity of room>/take`, and `take` admits `hall`
- **THEN** the crossing cannot go on: `hall`'s dial is refused by `room` at the link, since `room` admits only `wing` and the cells beside it

### Requirement: The same wall in one process and across a link

The wall SHALL behave the same on the link's memory body, between cells in one process, and on its network body, between cells across a link: the same crossings, hops, refusals and reports.

#### Scenario: The exit test

- **WHEN** `hall` holds `room`, `hall.door` admits `out` and is plugged to `<identity of room>/take`, `hall.greet` admits `other`, `room.take` admits `hall` and `out`, and the steps run on the memory body and on the network body on loopback: `out` opens `room.take` directly; `out` sends `a` through `hall.door`; `other` opens a wire through `hall.door`
- **THEN** in both runs the direct open is refused by `room` at the link, `room` receives `a` with the two hops through `hall.door`, `other`'s wire gives the default with the refusal `admit`, and `hall`'s report holds one refusal, of `other` at `door`

### Requirement: The wall builds natively, for the browser and as a component

The crate SHALL build for the host, for `wasm32-unknown-unknown` and for `wasm32-wasip2`, with no feature to set, and every part of this capability SHALL be built for all three. It SHALL need nothing a target lacks: no file system of its own, no clock, no randomness and no runtime. The crate SHALL NOT make a caller build the link's network body.

#### Scenario: The browser target

- **WHEN** the crate is checked for `wasm32-unknown-unknown`
- **THEN** the check succeeds

#### Scenario: The component target

- **WHEN** the crate is checked for `wasm32-wasip2`
- **THEN** the check succeeds

#### Scenario: No network library is brought in

- **WHEN** the dependencies the crate builds for a caller are listed
- **THEN** `iroh` is not among them, and `tokio`, if it is there, has its `sync` part only

### Requirement: Every error says what to do next

Every error this layer returns SHALL say what was wrong and what the caller is to do about it, in one line. An error about a wall port SHALL name the port and list the wall ports the board declares. An error about a held cell SHALL name its identity and the holder.

#### Scenario: An error about a wall port

- **WHEN** a cell is started through the wall with an answerer for `dor`, which its board does not declare as a wall port
- **THEN** the error is one line that names `dor`, lists the inputs and wall ports of the board with their short names, and says that the wall answers its wall ports and an answerer is given only for an input

### Requirement: A finish holds through every wall

A wall SHALL write `done` to its opener only after its own finish on the wire onward has succeeded. If that finish fails, the wall SHALL refuse its opener with `wall` and report. An opener's finish through a wall port SHALL therefore succeed only if every wall on the way finished onward. It says that each wall read every message and finished, not that the cell beyond acted on them.

#### Scenario: A finish through two walls

- **WHEN** `out` sends `a` through `hall.door` and `wing.door` to `room.take` and finishes
- **THEN** the finish succeeds, and `room` receives `a` with three hops

#### Scenario: A finish refused further in

- **WHEN** `wing.door` admits nobody, and `out` sends `a` through `hall.door` and finishes
- **THEN** `out`'s finish gives the reason `wall`, and `hall` reports the refusal by `wing`
