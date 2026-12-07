# Design

## Context

- The layers are built from the mesh up ([decision 0081](../../../docs/decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)): the link, the cell, then how a cell joins (port, plug, wire, wall), then the room and the meter, then what a cell holds. This is layer 5, the wall. It stands on the wire, the plug, the port, the cell and the link, and is tested with nothing above it.
- The plan's row for this layer: "Nesting: a cell holds cells, and a hop that crosses a cell's wall ends at a socket on its board, where the holder allows or refuses it, in both directions. A crossing is allowed or refused at a named socket; a cell two walls deep is reached through each wall in turn." At this layer the holder decides by a plain list; rules arrive at layer 10. Exit test: "A cell outside cannot reach a cell inside except through the holder's board. A refused crossing stops at the refusing wall and is reported there." Its line in the table of documents: "Reads, on the holder's document, the cells it holds and the plain list of who may cross at each socket."
- [Decision 0052](../../../docs/decisions/0052-wires-attach-to-port-boards-and-parents-broker-crossings.md), from the Python reference's drawn trials: a hop that crosses a space's wall ends at a socket on that space's board, and the next hop, a jumper, goes on from the inside of that socket; a write turned away ends at the board of the space that refused it and has no hop past it; a page two spaces deep is reached through two boards. Its prior art names a bulkhead connector, "which carries a cable through a wall with a socket on each face", and it drew a wall socket as "one port with the outer wire ending and the jumper starting on it". [Decision 0059](../../../docs/decisions/0059-ports-are-bright-labelled-blocks-on-paired-boards.md): "a port on a wall is an input where a connection enters the space and an output where it leaves".
- The wire ([decision 0085](../../../docs/decisions/0085-an-output-is-wired-by-its-plug-and-a-message-carries-its-hops.md), `openspec/specs/wire/spec.md`) frames messages with their hops, checks the last against the identity the link proved, and writes `done` or `refused: <reason>` back. Its forecast for this layer: "the wall adds a hop at each socket a message crosses, ending on the holder's board, with neither the frame's form nor the first line of a stream changed. If it must change either, this cut was wrong." It is checked below.
- The plug ([decision 0084](../../../docs/decisions/0084-what-fills-a-slot-is-a-name-on-its-entry.md)) writes one cord as `plug: <identity>/<port>` on an entry. The port ([decision 0083](../../../docs/decisions/0083-a-cell-declares-its-ports-in-its-description.md)) declares three kinds and the label `conky/port/1`. The cell ([decision 0082](../../../docs/decisions/0082-a-cell-is-a-key-with-a-name-kept-at-home.md)) hands the link its settings at each start. The link admits only the identities its caller listed and says nothing about whom an endpoint may dial.
- `NORTH.md`, "A space brokers what crosses its wall": writes going in are brokered; hearing and reading are not, and the idea is that a space also brokers what goes out, "one mechanism for room, household, world". "The theatre is a cell": the theatre's wall is the border letters cross, "same as a parent brokering a nested cell". "Everything in its own room": an actor can reach only what its page says, reach flows down from a space and only narrows, and the runtime, not the actor, enforces it.

## The idea, walked

The nine steps of `CLAUDE.md`, a line each.

1. **The image.** A gatehouse with a porter. Each door in the outer wall is one socket with two faces; a list hangs beside it of who may come through, the porter checks each caller against it, then carries what was let in to the room the door leads to and stamps the slip with the door it came through. The rooms have no door to the street at all.
2. **The general case.** A gateway between two networks, which a membrane is the object form of: everything that crosses goes through one place that judges it and forwards it, and the inside has no other route out or in. Port forwarding on a router, a published port on a container network, a membrane in an object-capability system and a component that instantiates its own sub-components are cases of it.
3. **Existing words.** Cell, port, board, plug, wire, hop, default and admit are in the vocabulary. One thing is left over: the wall, which is a cell's boundary, the field that names what is inside it (`holds`) and the kind of port that is a socket in it (`wall`). `admit` already means "lets in only the identities listed"; on a wall port it means that, for one socket. Passing a crossing on is what the middle cell of the wire's own tests did, done by the runtime.
4. **The natural gesture.** On the house's page, list who lives inside; beside each door, write where it leads and who may come through.
5. **Par.** Kubernetes network policies (default deny once a pod is selected; both the source's egress and the destination's ingress must allow), container networks that are internal unless a port is published, Cap'n Proto's membrane with its inbound and outbound policy, and the component model, where a parent instantiates children with imports it supplies and nothing of a child is seen outside unless the parent re-exports it. All are stood on below.
6. **Who does it.** A character could hold cells and set who may cross by writing its own page, once writes exist; the list is data, and a rule that judges a crossing (layer 10) replaces it without a new mechanism. The runtime gives the narrowing at the link and what answers each socket, and decides nothing itself.
7. **The trial.** The exit test on both bodies: a cell outside opens a held cell directly and is refused at the link; an admitted opener crosses at the socket with one hop added; an opener not on the list is refused at the socket and the holder's report holds it. The forecast for the next layer is at the end.
8. **How it is seen.** `cat description.md` on the holder shows who is inside and, beside each door, where it leads and who may come in. A message that crossed two walls carries three hop lines, each naming the socket it passed. The holder's report prints one line per refusal.
9. **The smallest step.** This change. It must not close off: a rule in place of the plain list (layer 10, with `admit` the list a rule replaces); a held cell that is a component whose only body is the one its holder hands in (layer 6); budgets that a holder narrows for what it holds (layer 7); a held cell with a record of its own, named in its `holds` entry with the signers it accepts (layer 12); a space whose members are within it (layer 11), which is the same nesting seen from the member; the border, which is the theatre's outermost wall (layers 15 and 18); and held cells on another machine (layers 17 and 21).

In one sentence: a holder lists who is inside, and every crossing goes through a socket on its board where a written list lets it through and the holder passes it on, with a hop.

## Goals / Non-Goals

**Goals:**

- Which cells a cell holds, where each socket leads and who may cross there, written in the holder's description and read nowhere else.
- A cell inside cannot be reached, asked or dialled from outside, and cannot dial out, except through its holder.
- Every crossing judged at a named socket, in both directions, and passed on with one hop added.
- A refused crossing stopped at the wall that refused it and reported there.
- Nesting to any depth, each wall judging in turn.
- The exit test on both bodies; three targets with no network library; a suite under five seconds warm; no dependency from outside the workspace.

**Non-Goals:**

- Confining a held cell's code (layer 6). Counting what crosses (layer 7). Rules that judge a crossing (layer 10). A held cell's own record (layer 12). The border between theatres (layer 15).
- Holding a cell that runs on another machine.
- Carrying back a failure that comes after the finish of the last wire on, or an end-to-end `done`: `done` from a wall port says the wall read every message and finished onward, to any depth.
- Keeping refusals anywhere: they are handed to the caller's report.

## Prior art

Read from the primary sources on 7 December 2026 where marked; none is a dependency.

| What | What it does that is close | Used, and why |
|---|---|---|
| Object-capability membranes: Cap'n Proto's `capnp/membrane.h` (read), and the membrane pattern of Miller's *Robust Composition* (2006) and the ECMAScript proxies of Van Cutsem and Miller (ECOOP 2013), not read again | A wrapper that forwards calls across a boundary and wraps everything that crosses, so the inside cannot be reached around it; `inboundCall` and `outboundCall` let a policy pass, redirect or fail each call. | Taken: every crossing goes through one place, in both directions, and the policy is the holder's. Not taken: wrapping what crosses (a message carries bytes and hops, never a reference to a cell), and revoking a whole membrane at once (letting go of a held cell is one rewrite). |
| Kubernetes network policies (read) | A pod selected by a policy is isolated: only connections some policy allows come in or go out; policies are additive; a connection needs both the source's egress and the destination's ingress to allow it. | Taken: default deny (a wall port with no `admit` lets nobody through), both directions, and a list per opening. Not taken: selectors by label or namespace (a list of identities is what the link proves), and policy apart from the thing it governs (the list is on the holder's own page). |
| Container networks (Docker's bridge and `--internal`, read) | Containers on one network reach each other freely; from outside they are reached only through a published port; an internal network has no route out. | Taken: the cells a holder holds reach each other and their holder freely and nothing else; outsiders reach them only through a socket on the holder's board, as through a published port. |
| Firewalls and NAT: port forwarding on a gateway | A packet to the gateway's port is forwarded to one inside host; the inside is not addressable from outside. | Taken: a wall port's `plug` is the forward. Not taken: rewriting addresses (each hop names its two ends, so nothing is hidden from the record). |
| The WebAssembly component model (explainer, read) | A parent component instantiates nested children, supplies their imports itself, and nothing of a child is visible outside unless the parent re-exports it; resource handles are per instance. | Taken: the holder decides what reaches a held cell, and what a held cell shows outside is what the holder's board passes. A held cell as a real component in a room is layer 6. |
| Erlang supervision trees and `pg` process groups (`pg` read) | A supervisor starts and restarts its children; `pg` groups processes by name. Neither restricts who may send to a process: any process with a pid sends. | Not taken: supervision belongs to the supervisor's layer (19), and a group name is not a boundary. Erlang shows what a wall adds: without one, knowing the name is enough. |
| Plan 9 name spaces (Pike and others, "The Use of Name Spaces in Plan 9", read) | Each process has its own name space; `bind` and `mount` make a service visible at a name; a child given a copy changes its own without touching the parent's. | Taken: what a held cell can reach is set by its holder when it is started, and only narrows. Not taken: per-process mounting of files, which is the mount's layer (12). |
| The Python reference: decision 0052's hops in `graph.json` | A crossing ends on the holder's board; the jumper goes on from the inside of that socket; a refusal ends at the refusing board. | Carried over exactly: one socket with two faces, two hops for one crossing, nothing past a refusal. |

Nothing found does this layer's job on the wire and the link as they are. No crate is taken.

## Decisions

### The contract

In outline. Names are settled in the code and the vocabulary.

| Call | Gives |
|---|---|
| `Wall::of(description)` | What a description says of its wall: the cells it holds, and each wall port with its short name, plug or empty, and default; or the error |
| `hold(cell, identity)`, `let_go(cell, identity)` | One entry of `holds` added or removed, through `Cell::rewrite`, kept in the home |
| `conky_port::admit(cell, port, identities)` | An `in` or wall port's `admit` line set, replaced in place, or removed for an empty list (port layer) |
| `start(cell, holder, settings, open, answerers, onward, report)` | The cell started with its board and every wall port answered by the wall; `holder` is the holder's description when the cell is held, or nothing; `onward` holds the plug layer's settings for wires on and a source of deadlines; `report` is handed each refusal |
| `Refusal { port, opener, tried, why }` | One refused crossing, with `Display` in one line |

`start` refuses an answerer for a wall port, a cell its holder's `holds` does not list, and a description whose wall cannot be read. Everything returned is `Send` and `'static`. The wall uses no clock: the deadlines of its opens and finishes on come from a function in `onward` that gives a future, and by default from one that never finishes, so an open or a finish waits as long as the link allows (see Risks).

### The document

The holder `hall` below holds one cell and has two sockets: `door`, which leads in to the held cell's input `take` and lets one outside cell through, and `post`, which leads out to an outside cell's input and lets the held cell through.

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

What is added, and nothing else:

| Where | Key | Written form | Read by |
|---|---|---|---|
| frontmatter | `holds` | A block sequence; each entry holds `identity: <64 lowercase hexadecimal characters>` once, by the value rule (quoted when it starts with a digit). Unknown keys of an entry are skipped, so the mount can add the signers it accepts. No identity twice, never the cell's own. No field: holds nothing. | The wall, at start |
| `ports`, an entry's `kind` | `wall` | The fourth kind, after `in`, `out` and `slot`; prefix `wall` (`wall0`, `wall1`). | The port |
| a `wall` entry | `plug`, `default` | As on an output: `<identity>/<port>`; `default: none`. | The plug; the wall at each crossing |
| an `in` or `wall` entry | `admit` | Identities separated by one space, once, by the value rule; none twice. No key: nobody may open the port. Only an `in` or `wall` entry holds it. | The port, at each stream; the cell, as part of its link admission, at each connection |
| frontmatter | `admit` | The same form: who may reach the cell at the link and ask it to describe itself. No field: nobody by it. | The cell, at each connection |

- **One socket, two faces, as a kind of port.** A wall port is opened as an input is (the port answers it, after the type check) and opened from as an output is (the cell may open another cell's port from it, sending its type). The port layer therefore needs to know nothing of holding: whether the socket leads in or out is only where its plug points. Two alternatives were weighed. Flipping `in` and `out` across the wall would make the port layer read which cells are held, a field of a layer above it. An `in` port with a `plug` and a paired `out` port would take two ports and a key to tie them for one crossing, where 0052 draws one socket.
- **`admit`, not a new word.** The link's `admit` means "lets in only the identities listed". A port's list means the same for one port, so it takes the same word. A block sequence under the key was weighed: it is the more usual YAML for a list, but the frontmatter module reads only strings as entry values, and widening it would open the cell. One line of identities separated by spaces reads like a hop line, and a rewrite replaces one line.
- **`holds` on the holder.** The holder decides, so the list is on its page. A `within` on the held cell was weighed: it is the space's word at layer 11, and it would put the decision on the held cell's page. Two documents saying one thing could disagree; one cannot.
- **`admit` and `plug` are read at each crossing; a held cell's narrowing at its start.** Who may open a port and where a socket leads are read from the description as it is at each stream, as a plug is read at each open; the link asks the cell at each connection through its decision function, which reads the current description. A held cell's narrowing to the inside is fixed when its endpoint opens.
- **Admission is written on the page, in one place (owner's paradigm: everything is a document; decided 7 December).** Every `in` and `wall` entry carries its own `admit`, and the cell's own `admit` field says who may ask it to describe itself. The cell's link admission is the union of those lists, plus what the wall adds: a holder admits the cells it holds, and a held cell admits exactly its holder, the cells beside it and the cells it holds. The caller's link settings no longer admit anyone: a start whose settings admit an identity or carry a decision is refused, so no second place says the same thing. Because the port layer checks each entry's list before `ok`, an identity admitted at one socket opens no other port of the holder. An `in` entry with no `admit` admits nobody, as an endpoint with no list admits nobody.

### Inside cannot be reached except through the holder

- Each layer hands the cell, at start, a function from the description to the identities it admits: the port's gives the union of its `in` and `wall` entries' lists, the wall's adds the cells a holder holds, and for a held cell the wall replaces the whole with the inside set (the holder, the cells beside it, the cells it holds) and adds the dial list of the link for the same set. A held cell's own lists still decide each of its ports; an outsider named on one is still refused at the link. The caller's `open` closure says only where to listen.
- Inward, this is the link's own admission, proven by key: an outsider does not hold the key of any identity a held cell admits. Outward, it is the new dial list of the link: a held cell's endpoint refuses to dial anyone else, so a plug straight out falls to its default and says why.
- Code that holds a cell's secret can still open an endpoint with any settings, and an answerer is unconfined code. The room (layer 6) is where a held cell gets no other body than the one its holder hands in.

### The wall at each socket

The wall answers every wall port of a cell started through it. For each stream:

1. The port layer has already judged the opener by the wall port's `admit` and refused it before `ok` with the reason `admit` if it is not listed; that refusal is handed to the report the wall passed to the port layer's start.
2. Open a wire on the same wall port. If the result is the default (no plug, or a plug that cannot be opened, including a refusal by the next wall's list), take the stream as a wire, refuse it with `wall` before reading, report with the default's reason, and stop.
3. Take the stream as a wire's receiving end.
4. Receive each message and send it on: the wire keeps its hops and adds one from the wall port to the plug. A send that fails (a link error, 16 hops) refuses the opener's stream with `wall` or `hops`, and is reported.
5. At the end, the receiving end, which holds `done` back (`Receiver::holding_done`), reads to the end of the stream. The wall finishes the wire on, and only when that finish succeeds writes `done` to its opener (`Receiver::done`). A finish on that fails makes the wall refuse its opener with `wall` and report. So an opener's finish succeeds only if every wall on the way finished onward.

The opener's last hop, `<opener>/<output> <holder>/door`, is checked by the wire against the identity the link proved, unchanged. The next hop, `<holder>/door <room>/take`, is checked by the held cell's receiving end in the same way, with the holder as the proven opener. The hop is the 0052 jumper.

### Refusals and reports

- A refused crossing goes no further: nothing is dialled on and no hop is added past the refusing socket. Refused by the list, the opener is told at its open, by the port layer, with `refused: admit` and the holder's description, and its wire gives the default. Refused because it cannot go on, the opener's stream gets `refused: wall` and its finish gives that reason. Either way the holder's caller is handed a `Refusal` naming the socket, the opener, the plug tried and why, in one line that says what to do.
- Two walls deep, the inner wall's list refuses the outer wall at its open, before any message: the inner holder reports it, the outer wall refuses its own opener with `wall` and reports that its wire on was refused, and the first opener's finish gives `wall`. A wire on that fails after messages have flowed is reported at the wall and refuses its opener with `wall` at the finish, because the wall writes `done` only after its own finish on has succeeded, at every depth.

### The forecast of 0085, checked

It held for what it named. The frame's form is unchanged, and the first line of a stream is unchanged: a crossing is two wires, each opened on `conky/port/1` with the port layer's first line, and the wall adds exactly one hop at each socket. What the forecast did not name, and what changes, is where a wire may begin and end (a wall port, at either end) and that what answers a wire may refuse its stream with a reason, with one reason added, `wall`. Both are deltas to the wire that modify none of its existing requirements; they are said in the decision record so the next forecast is read with them.

### The deltas below

| Layer | What changes | Why it cannot be done here |
|---|---|---|
| Link | `Settings` gains a dial list, and says whether it admits anyone, so the cell can refuse admission set in code; with one, a dial to an identity not on it is refused before anything is sent, with one new error. No list: as now. | Only the endpoint sees every dial. Checking in the wall would leave the port's and the cell's own dials open, and an error of the link's kind is needed either way. Like `admit`, it is general: an egress list is to dialling what admission is to accepting. |
| Cell | Admission is read from the description at each connection: its `admit` field and what the layers above read; a start whose settings admit anyone is refused. | Only the cell hands the link its settings; admission written on the page replaces admission set by the caller. |
| Port | The kind `wall`; after `slot` in the standard order; answerers accepted at wall ports; opening from a wall port; `admit` on `in` and `wall` entries, checked before `ok` with the new reason `admit`; a call that rewrites it; a report handed each refusal. | The port enforces "nothing enters or leaves a cell except through a port"; a socket with two faces, and a list per opening, are new cases of that law. |
| Plug | `plug` and `default` on a wall entry; wall ports listed after slots; errors list them. | Only the plug reads and rewrites `plug`; it refuses one on any entry it does not know may hold it. |
| Wire | A wire leaves from or arrives at a wall port; a receiving end's refusal is public and takes the reason `wall`. | The wall opens a wire on a wall port and refuses an opener after `ok`, which only the wire can say on its stream. |

Every existing scenario keeps its name. The cell's and the port's admission scenarios keep their names with their expectations restated for the page; every test that admitted by the caller's settings now writes `admit` on the description instead.

### Three targets, stated per part

| Target | `conky-wall` | What stands under it |
|---|---|---|
| Host (Linux, macOS, Windows) | Builds; the suite runs on the memory body and on the network body on loopback | Both homes; both link bodies |
| `wasm32-unknown-unknown` (browser) | Builds whole, with no feature; walls run where a caller drives the lives | The memory home and the memory body |
| `wasm32-wasip2` (component) | Builds whole, with no feature; no test runs it as a component | Both homes; the memory body |

Nothing in the crate is left out for a target: it uses no file, clock, randomness or runtime of its own.

The checks: `cargo check -p conky-wall --target wasm32-unknown-unknown`, `cargo check -p conky-wall --target wasm32-wasip2`, and `cargo tree -p conky-wall -e features,normal` holding no `iroh` and no `tokio` feature beyond `sync`, added to `scripts/check` beside the wire's.

### Dependencies

No crate from outside the workspace. One new crate of the workspace, the layer's own.

| Crate | Version | Licence | Where | Why |
|---|---|---|---|---|
| `conky-wire` | workspace | MIT or Apache-2.0 | dependency | Receiving, opening on a wall port, sending on, refusing |
| `conky-plug` | workspace | MIT or Apache-2.0 | dependency | The wall port's plug, `Settings`, the default |
| `conky-port` | workspace | MIT or Apache-2.0 | dependency | `start`, `Answerers`, the board and the kind |
| `conky-cell` | workspace | MIT or Apache-2.0 | dependency | The cell, its current description, `rewrite`, the frontmatter module |
| `conky-link` | workspace, default features off | MIT or Apache-2.0 | dependency | `Identity`, `Settings` with admission and the dial list |
| `tokio` | 1.54.1, `sync` | MIT | dependency, only if a wake signal is needed | Already built for the layers below with exactly this feature |
| `conky-link` with `iroh`, `tokio` with its runtime | workspace, 1.54.1 | as above | development only | The suite on the network body, and deadlines in tests |

Weighed and not taken: putting what answers a wall port in `conky-wire` (one crate fewer, but each layer is built and proven alone), and any policy engine crate (a plain list needs none, and rules are layer 10's).

### Where the code and the tests live

`rust/crates/conky-wall/`, added to the workspace's members. One suite over the link's `Endpoint`, run on both bodies, as the wire's is. Each test carries the name of the scenario it holds, in `tests/units.rs` (documents and rewrites), `tests/memory.rs` and `tests/network.rs`. The deltas' new scenarios are tested in the crate of the layer they change. The crate's README has the table of which test holds which scenario.

## What is left to later layers

| Layer | What it adds | What this layer does in its place |
|---|---|---|
| 6 Room | A held cell's program half runs as a component whose only body is the one its holder hands in, so its code cannot open another endpoint | The narrowing is the held cell's own endpoint's; code holding its secret is not confined |
| 7 Meter | Messages, bytes and time counted against a budget, and a holder's budget narrowing what it holds | Nothing counted; the wall waits as long as its deadlines and the link allow |
| 10 Reflex | A rule judges a crossing, with who acts and what crosses | A plain list of identities per socket |
| 11 Space | A member within a space, and what the space hands down | `holds` names who is inside; nothing is handed down |
| 12 Mount | A held cell with a record of its own, named with the signers it accepts | A `holds` entry holds an identity and skips other keys |
| 15 Border | The wall between two theatres, with letters, outbox and inbox | One wall within a process or across one link |
| 17 Machine | Held cells on another machine | Held cells are started where the holder's description is in hand |

## Risks / Trade-offs

- **Four solid layers are opened again.** Each delta is small and modifies no scenario. Fallback: every existing test keeps its name and passes unchanged; the landing runs the suites of all five crates and one full check.
- **`done` through a wall says only that the wall read every message and finished onward.** It does not say that the cell beyond acted on them, and a failure further in after the finish is not carried back. Fallback: an opener that must know waits for a reply on a wire the other way. The build holds `done` back so that a refusal further in reaches the first opener at its finish.
- **Admission moved from the caller to the page breaks every test's setup below.** Fallback: scenario names and meanings stay; only how a test admits changes, listed in `tasks.md`.
- **A wall with no deadline can be held by a stalled cell.** The crate has no clock. Fallback: the caller may give a deadline source; the link's own stall detection still reports; the meter (layer 7) bounds it.
- **A held cell's code can open another endpoint.** Fallback: none before the room; the layer's page and the status say so.
- **`holds` read only at start.** A cell held while the holder runs is not admitted until both start again. Fallback: said in the scenario "Held after the start"; the supervisor (layer 19) restarts what a write changed.
- **A long `admit` or `holds` fills the description's 4096 bytes.** About forty identities fit. Fallback: a rewrite that would pass the limit is refused with the limit, as a plug's is; a rule (layer 10) can name a group in place of a list.

## Decided 7 December, under the owner's paradigm that everything is a document

Owner's paradigm: everything is a document; decided 7 December.

1. **The link gains a dial list** on an endpoint, the outward twin of `admit`; without it a held cell could wire straight out and the outward socket would judge nothing.
2. **Admission is written on the page.** An `admit` key on every `in` and `wall` entry, in the form above; the cell's link admission is the union of every `admit` list on its description plus what the wall adds for held cells and the holder; the port layer refuses an opener its entry does not list, with the reason `admit` and the identities the entry admits. An `in` entry with no `admit` admits nobody. The caller's admission is replaced by the page, not kept beside it.

No new crate is needed, and none is proposed. No question is open.

## The next forecast

The room (layer 6) runs a held cell's program half as a component whose only body of the link is one its holder hands in, and changes neither `holds`, `admit`, the kind `wall`, the frame nor the first line of a stream. If it must change any of them, this cut was wrong.
