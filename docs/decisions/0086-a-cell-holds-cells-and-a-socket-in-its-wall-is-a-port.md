---
kind: decision
title: A cell holds cells and a socket in its wall is a port
status: accepted
date: 2026-12-07
source: maintainers
arch:
  covers:
  - part.core.rust
  items:
  - kind: unplaced
    name: a cell holds cells and a socket in its wall is a port
    text: The wall, layer 5 of the Rust core, is the field `holds` on a holder's page and the port kind `wall`, a socket opened as an input and opened from as an output, with admission written as `admit` on each `in` and `wall` entry; a crossing passes on at a socket with one more hop, is refused with `wall` and reported when it cannot go on, and its `done` is held back until the wall has finished onward.
---

# 0086 A cell holds cells and a socket in its wall is a port

## Context

- [Decision 0081](0081-the-core-is-rebuilt-in-rust-layer-by-layer.md) puts the wall fifth, after the wire. [Decision 0052](0052-wires-attach-to-port-boards-and-parents-broker-crossings.md) drew a crossing as two hops that end on one socket of a board, with nothing past a refusal.
- [Decision 0085](0085-an-output-is-wired-by-its-plug-and-a-message-carries-its-hops.md) forecast that the wall would add a hop at each socket a message crosses, with neither the form of the frame nor the first line of a stream changed.
- Until now the caller's link settings said who a cell admits, in code, apart from the cell's page.

## Decision

- **A cell holds cells by the field `holds`** on its own page: a block sequence, each entry an `identity`. The holder decides, so the list is on its page and nowhere else. Holding and letting go rewrite that one field.
- **A socket in the wall is a port of the kind `wall`** (prefix `wall`). It is opened as an input and opened from as an output, and its `plug` says where a crossing goes on. The port layer needs to know nothing of holding.
- **Admission is written on the page** (decided 7 December, under the owner's paradigm that everything is a document). Every `in` and `wall` entry carries `admit`, identities separated by one space; no `admit` admits nobody. The cell's link admission is the union of those lists with the caller's admission removed: a start whose settings admit an identity is refused. The port layer refuses an opener its entry does not list, with the port reason `admit`.
- **A held cell admits and dials only its holder and the cells beside it** (and the cells it holds). Inward this is the link's admission, proven by key. Outward the link gains a dial list on an endpoint, the twin of `admit`, so a held cell cannot wire straight out.
- **The crossing.** At a wall port the wall opens a wire on, takes the stream as a wire's receiving end, and sends each message on with one more hop. A crossing that cannot go on is refused with the wire reason `wall` before any message is read, or after one, and a `Refusal` naming the socket, the opener, the plug tried and why is handed to the holder's report.
- **`done` is held back.** The receiving end at a wall port holds `done` (`Receiver::holding_done`) and writes it (`Receiver::done`) only after the wall's own finish onward has succeeded; otherwise the wall refuses with `wall` and reports. An opener's finish succeeds only if every wall on the way finished onward. The first design wrote `done` at the end of the stream, and on the network body the opener closed its connection on `done` while the wall still had bytes in flight, so a crossing two walls deep lost its message. `done` from a wall port says that the wall read every message and finished onward, not that the cell beyond acted on them.

## Prior art

Read from the primary sources on 7 December 2026; none is a dependency. Object-capability membranes (Cap'n Proto's `membrane.h`) send every crossing through one place in both directions. Kubernetes network policies give default deny with a list per direction. Container networks reach the inside only through a published port, which a wall port's `plug` is. The component model lets a parent decide what a child can reach. Plan 9 name spaces narrow what a child sees at its start. No crate is added. The full table is in the change's design.

## Consequences

- The forecast of 0085 held for the frame and the first line of a stream: a crossing is two wires, each opened with the port layer's first line, and the wall adds one hop at each socket. What it did not name changed: a wire may begin and end at a wall port, a receiving end may refuse its stream with a reason, `wall` is a new wire reason, and a receiving end may hold `done` back. All are deltas to the wire that modify none of its existing scenarios.
- Code that holds a cell's secret can still open an endpoint with any settings, and an answerer is unconfined code. The room (layer 6) is where a held cell gets no other body than the one its holder hands in.
- A held cell's narrowing is read when it starts, so a cell held while the holder runs is admitted after both start again. Nothing is counted (budgets, layer 7), and no rule names a group in place of a list (rules, layer 10). Refusals are reported to the caller and kept nowhere.
- The next forecast: the room runs a held cell's program half as a component whose only body of the link is one its holder hands in, and changes neither `holds`, `admit`, the kind `wall`, the frame nor the first line of a stream. If it must change any of them, this cut was wrong.
