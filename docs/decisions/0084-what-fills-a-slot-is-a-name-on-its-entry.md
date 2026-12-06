---
kind: decision
title: What fills a slot is a name on its entry
status: accepted
date: 2026-12-07
source: maintainers
arch:
  covers:
  - part.core.rust
  items:
  - kind: unplaced
    name: what fills a slot is a name on its entry
    text: The plug, layer 3 of the Rust core, is a cell's identity and one of its ports, written as the key `plug` on a slot's entry in the cell's own description; a description is rewritten through its cell and kept whole in its home.
---

# 0084 What fills a slot is a name on its entry

## Context

- [Decision 0083](0083-a-cell-declares-its-ports-in-its-description.md) gave a cell a board in its description, with three kinds of port. A slot was declared and listed and nothing filled it, so every destination was still named by the caller in code, each time.
- [Decision 0081](0081-the-core-is-rebuilt-in-rust-layer-by-layer.md) puts the plug third: "plug, unplug, replug: every connection is a name on a page, so whoever may write the page may rewire it". [Decision 0026](0026-it-always-works.md) asks that every optional part have a default that needs nothing.
- Changing a description was left to the page layer, since a change is a write. Before writes with history exist, the plug needs one narrow thing from the cell: to rewrite its description.

## Decision

- **A plug is an identity and a port**, written `<identity>/<port>`: 64 lowercase hexadecimal characters, `/`, and a port's name by the port layer's rule. It names no address and no name a person chose.
- **What fills a slot is the key `plug` on the slot's entry** in the `ports` field, beside the key `default`, whose one value is `none`: nothing answers. An entry with no `plug` is an empty slot, and with no `default` it has `none`. Only a slot's entry holds a `plug`, once. The form of the `ports` field and the first line of a stream do not change.
- **Plug, unplug and replug rewrite one line.** An existing `plug` line is replaced in place, and otherwise the line is added as the last line of the entry; unplugging removes it. Every other byte stays, and the board is checked equal before the rewrite is kept. Unplugging an empty slot rewrites nothing.
- **A description is rewritten through its cell.** `Cell::rewrite` takes a change from the current description to the text of a new one, one at a time under the cell's lock, and refuses a new description that changes `cell: 1`, the identity or the name, lacks the form, or is over 4096 bytes. The home replaces the description whole before the rewrite returns: the folder home writes `description.md.new` and renames it over `description.md`. The cell then gives the new description to every asker and to the port layer's refusals, through a handle that reads the current one. `Cell::description` gives the description by value.
- **A cell opens from an output or a slot**, and sends that port's type. `Dial { identity, addresses, within }` replaces the three arguments that said whom to dial, in `ask`, `Cell::ask`, `Cell::dial`, `ports_of`, `open` and `open_from`.
- **A slot is opened where its plug names, with no destination in the call.** `open_slot` reads the plug from the cell's current description at each open, takes the addresses for that identity from the caller's settings (by default none, and 5 seconds), and opens from the slot. The order tried is the plug, then the default. An empty slot, or a plug that cannot be opened, gives the default with the plug and the reason, and is never an error. A replug takes effect at the next open, and a stream already open goes on to its end.

## Prior art

Read from the projects' own documentation as known on 7 December 2026; none is a dependency. Dependency injection containers (Spring, Guice, .NET) separate the declared need from the configuration that fills it; the split is taken, and filling a need by searching for a type is not, since that is a connection the runtime makes and writes nowhere. Erlang/OTP reaches a process by a stable registered name, as a plug reaches an identity. systemd socket activation declares a connection point in a document that outlives what is behind it. The WebAssembly component model links an import to another component's export from outside the component; a slot is an import and a plug is the link, and re-pointing while the cell runs is the difference. Kubernetes re-points a Service by a write to its selector, without touching clients, and a selector that matches many backends is not taken. `ln -sf` and `/dev/null` give the gesture and the default. No crate is added: a YAML writer would not keep the other bytes, and the frontmatter module already reads through `saphyr`.

## Consequences

- The forecast of decision 0083 held: this layer added two keys to a slot's entry and changed neither the form of the `ports` field nor the first line of a stream. A change that must do either opens this layer again first.
- A rewrite is not a signed event, keeps no history and is judged by no rule: whoever holds the cell in code may rewrite any further field. A hand edit of `description.md` while the cell runs is read when the cell is next opened. Two processes rewriting one folder home could lose one rewrite. A rename is not synced to disk, so a power cut may lose the last rewrite.
- A plug names an identity, not a name a person reads, and addresses come from the caller. An output is still bound to nothing, and a stream through a slot is bytes with no hops. A caller of the port crate can open from a slot by hand. A plug that fails gives the default, and a caller that does not look at the reason carries on with nothing.
- The cell and the port were opened again after they were solid, and their suites changed with their specs.
