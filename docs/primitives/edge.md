---
kind: primitive
title: The edge
status: current
date: 2026-11-29
source: maintainers
---

# The edge

> [!NOTE]
> Layer 6 of 6 in the [stack](README.md), the top one. It sits on [characters](characters.md). Everything here is outside the vault's history: a process, a command, a folder or a picture that touches the vault from beside it. Dotted ids such as `part.connect.terminal` are rows of the [architecture index](../reference/architecture.md).

## Overview

The edge is where conky meets the world. Below it, a vault is pages and signed commits. At the edge, a person types a command, a program prints to a terminal, a second theatre sends a letter, an editor opens an exported folder, and a benchmark draws a trial. Each of these is a door and not a room: it holds no state, it writes through the same rules as anyone, and when it stops nothing is lost, because everything it did is in the vault's history.

You can see the edge working in about a minute, with no model and no key:

```bash
conky --keys "$PWD/keys" demo lemonade --into stand
conky --vault stand --keys "$PWD/keys" read cooler
conky --vault stand --keys "$PWD/keys" export obsidian
```

The first command builds a four-page vault with the real write path and narrates seven steps. The second reads a page. The third writes the pages as notes, two canvases and a table of who signed what into `stand/dist/obsidian/`, ready to open in Obsidian.

<p align="center"><img src="../assets/figures/beside.svg" alt="From left to right: a terminal program in a pseudo-terminal, a connector process that holds no state, and a vault containing a screen page, a player page and a hands page. The connector writes what the program shows to the screen page, the player page reacts to it and writes the hands page, and the connector types what the hands page says back into the program. A dot travels the loop." width="760"></p>

Schematic: a connector beside the vault. It senses by writing the screen page and acts by reading the hands page, and every write is signed and judged like anyone's.

## Philosophy

The philosophy of this layer descends from the [philosophy of the stack](README.md) and the [root philosophy](../philosophy.md). The layers below keep the vault the only authority. The edge is what makes that authority usable and keeps it safe when the world pushes on it.

- **Outside protocols are reached through connectors beside the vault, never built into the core.** A connector holds no state and writes through the same rules as anyone. This is the law `law.scope.out` seen from the top: no second authority and no hidden state.
- **The history is the authority, so the edge can be thrown away.** Every export, every outbox and every drawing is derived data: rebuilt from the vault alone and safe to delete ([decision 0017](../decisions/0017-derived-data.md)). Nothing at the edge is read back as truth.
- **Everything is somebody, even a program.** A connector is an actor with its own name and key. A letter from another theatre arrives as a write by the peer, signed by the peer's key. A person at the command line is an actor too, named with `--as`.
- **Letters cross, laws do not.** Each theatre keeps its own rules and its own authority. A letter is judged by the receiver's rules, and only a commit signed by the key a person pinned is believed ([decision 0054](../decisions/0054-a-letter-crosses-between-two-theatres-over-a-carrier.md), law `law.post.pinned`).
- **Nothing local enters the history.** Settings true of one machine live in `marionette.md`, outside the history, and a secret is never written to a file the vault can see. A vault travels alone and runs on defaults anywhere it lands (law `law.vault.travel`).
- **One command to start, and every error says what to do next.** The edge is the easy path: a newcomer's first minute is `conky demo`, and a failure is one line that names the fix.
- **Watching is a pleasure.** People see conky mostly through the edge, so it is built to be watched: a narrated demo, styled output, a view that draws a trial as it happened.

## Paradigms

| Habit | What it looks like |
|---|---|
| **A door, not a room.** | A connector is a small process beside the vault. It turns what arrives into ordinary signed writes and turns pages into what leaves. The vault never learns the protocol. |
| **Sense by writing, act by reading.** | The terminal connector writes the screen page and reads the hands page. A character that plays a program only ever reads a page and writes a page. |
| **Poll the history, never hold a socket.** | A connector finds out what to do by looking at the vault's history, so it can be stopped and restarted at any point. |
| **Pin the key by another route.** | Trust between theatres starts with a person writing a public key on a peer page after checking it with the other party by some other channel. No secret is involved. |
| **Derive, never edit.** | Anything built to make a vault nicer to see is generated, outside the history, and rewritten each run. Fix the vault, not the output. |
| **Machine-local goes in the theatre.** | A path to a key directory, a default carrier, a command line for a model: these are settings in `marionette.md`, resolved flag, then environment, then file, then default. |
| **Stub first, live later.** | Every connector and command runs with no model, and a card draws a live model only after a step has been walked with a stand-in. |

## The elements of this layer

| Element | Architecture id | Code |
|---|---|---|
| [The command line](#the-command-line) | [`part.cli.command`](../reference/architecture.md#part.cli.command), [`stage.stimulus.person`](../reference/architecture.md#stage.stimulus.person), [`place.runtime.clock`](../reference/architecture.md#place.runtime.clock) | `conky.cli.main` |
| [Presenters and the view](#presenters-and-the-view) | [`part.cli.present`](../reference/architecture.md#part.cli.present) | `conky.present.choose`, `viewer/` |
| [The terminal connector](#the-terminal-connector) | [`part.connect.terminal`](../reference/architecture.md#part.connect.terminal), [`slot.connector`](../reference/architecture.md#slot.connector), [`kind.screen`](../reference/architecture.md#kind.screen), [`kind.hands`](../reference/architecture.md#kind.hands), [`flow.connect.sense`](../reference/architecture.md#flow.connect.sense), [`flow.connect.act`](../reference/architecture.md#flow.connect.act) | `conky.connect.terminal` |
| [The post connector and letters](#the-post-connector-and-letters-between-theatres) | [`part.connect.post`](../reference/architecture.md#part.connect.post), [`slot.carrier`](../reference/architecture.md#slot.carrier), [`place.beside.post`](../reference/architecture.md#place.beside.post), [`place.beside.send`](../reference/architecture.md#place.beside.send), [`law.post.pinned`](../reference/architecture.md#law.post.pinned) | `conky.post`, `conky.carrier` |
| [Exports](#exports) | [`part.export.obsidian`](../reference/architecture.md#part.export.obsidian), [`part.export.notion`](../reference/architecture.md#part.export.notion) | `conky.export` |
| [The theatre and marionette](#the-theatre-and-marionette) | [`part.theatre`](../reference/architecture.md#part.theatre) | `conky.theatre` |
| [Assimilate and stopped vaults](#assimilate-and-stopped-vaults) | [`part.vault.assimilate`](../reference/architecture.md#part.vault.assimilate), [`flow.vault.assimilate`](../reference/architecture.md#flow.vault.assimilate) | `conky.assimilate` |
| [The demo](#the-demo) | [`part.cli.demo`](../reference/architecture.md#part.cli.demo) | `conky.demo` |
| [The bench](#the-bench) | [`part.test.bench`](../reference/architecture.md#part.test.bench) (planned in the index) | `bench/` |
| [Planned parts](#planned-parts) | `part.connect.protocol`, `part.screen*`, `part.test.*`, `part.history.said` and others | not built |

## The command line

**Architecture:** [`part.cli.command`](../reference/architecture.md#part.cli.command), [`stage.stimulus.person`](../reference/architecture.md#stage.stimulus.person), [`place.runtime.clock`](../reference/architecture.md#place.runtime.clock), built. Every option and exit code is in the [command line reference](../reference/cli.md).

`conky` is the command line over one vault. Each command builds its result once and hands it to a presenter, so the commands never branch on styling. Fourteen commands exist:

| Command | What it does | Reference |
|---|---|---|
| `init PATH` | Creates an empty vault: a Git repository with a first signed commit and its list of signers. | [init](../reference/cli.md#init) |
| `write PAGE [field=value ...] --as ACTOR` | Writes fields and a body to a page. A refused write exits 1 and prints the reason. | [write](../reference/cli.md#write) |
| `ask PAGE [INTO] --prompt TEXT --as ACTOR` | Asks a model and writes the answer into a field of the page. | [ask](../reference/cli.md#ask), and [characters](characters.md#asking-from-the-command-line) |
| `read PAGE` | Prints a page with its embeds resolved. | [read](../reference/cli.md#read) |
| `log` | Prints the history, oldest first, one line per commit. | [log](../reference/cli.md#log) |
| `verify` | Checks the tree, the objects, the signatures and the history. Changes nothing. | [verify](../reference/cli.md#verify) |
| `rebuild` | Restores the working tree to the committed state. | [rebuild](../reference/cli.md#rebuild) |
| `theatre` | Prints the vault and settings this folder runs with, and where each came from. | [theatre](../reference/cli.md#theatre) |
| `model` | Prints which model an ask without a provider would use, and what the machine offers. | [model](../reference/cli.md#model) |
| `cache [clear]` | Shows the cache of costly answers, or empties it. | [cache](../reference/cli.md#cache) |
| `connect terminal` and `connect post` | Runs a connector beside the vault. | [connect terminal](../reference/cli.md#connect-terminal), [connect post](../reference/cli.md#connect-post) |
| `demo [NAME]` | Builds a small example vault and narrates it. | [demo](../reference/cli.md#demo) |
| `export obsidian` and `export notion` | Writes the vault as a folder another program can open. | [export](../reference/cli.md#export) |
| `assimilate [SOURCE]` | Takes over a stopped vault from its folder alone. | [assimilate](../reference/cli.md#assimilate) |

> [!NOTE]
> The architecture index lists the commands of [`part.cli.command`](../reference/architecture.md#part.cli.command) without `theatre`. The command exists in `src/conky/cli.py`, and the list above follows the code.

Global options go before the command: `--vault DIR`, `--keys DIR`, `--cache-dir DIR`, `--cache-mode MODE` and `--color WHEN`. A vault that is not named is found from the current folder: the folder itself counts when it holds a Git repository, and a folder above it counts only when it also holds what a vault holds (`pages/`, `keys/allowed_signers` or the mark `conky init` leaves), so a command run deep inside some other project's repository never takes that repository for a vault.

A relative `--keys` path does not work for a new actor: the key is made by `ssh-keygen` run inside the key directory, so the relative path is resolved a second time from there and the first write fails with `ssh-keygen -q failed: Saving key ... failed: No such file or directory`. Use an absolute path, as the examples on this page do.

`post` flags are specified in [connectors](../reference/connectors.md#the-post-connector), and `conky connect post send`, `publish` and `take` are the three actions the architecture index does not spell out. In code they are `post.send`, `post.publish` and `post.take`, reached from `cli._in`.

### Time

The command line is the only place the wall clock is read. It stamps each write with the time in UTC, so everything below the edge stays pure: no rule, measure or watch expression ever sees a clock ([`place.runtime.clock`](../reference/architecture.md#place.runtime.clock)).

### Exit codes and errors

| Code | Meaning |
|---|---|
| 0 | The command succeeded. |
| 1 | The write was refused, or the command failed: bad input, a missing page or vault, a missing tool, a model error, or a vault that does not verify. |
| 2 | The command line could not be parsed. |

Every failure is one line on standard error that begins `error: ` and, where there is something to do, says what to do next. A write is not attempted while the working tree has changes made outside conky.

## Presenters and the view

**Architecture:** [`part.cli.present`](../reference/architecture.md#part.cli.present), built. Code: `src/conky/present.py`, `src/conky/style.py`, `viewer/`.

### One result, two presenters

`present.Plain` is the stable form: unstyled text that scripts and tests read, with no escape codes. `present.Styled` is for people: rounded boxes, small coloured badges and the symbols `✓`, `✗`, `↳`, `●` and `○`. The wording matches the plain form, with a badge in place of some labels, so colour never carries a state alone. `present.choose(mode, stream)` is the only place that decides which one is used.

| `--color` | Result |
|---|---|
| `auto` (default) | Styled when the stream is a terminal and `NO_COLOR` is not set, plain otherwise. |
| `always` | Styled even when piped. Overrides `NO_COLOR`. |
| `never` | Plain. |

Styled output needs a terminal with 24-bit colour and wraps to the terminal width, at most 88 columns. Its layout can change between releases. The plain form is the one this documentation describes.

`style.py` holds the small drawing kit the styled presenter uses (colour, bold, dim, badge, box, wrap), with the standard library only. Its colours are constants of its own, not the pens of `src/conky/tokens.json` that the figures use.

### The view

The view is a separate app, `viewer/`, written in TypeScript with React Flow and laid out by ELK. It is not part of the Python package, and nothing in the runtime depends on it. It draws a trial from its record: a `graph.json` that `bench/dynamics.py` writes from a card's run and publishes under `docs/results/cards/<card>/`. It draws what the file says and adds nothing ([decision 0043](../decisions/0043-a-trial-is-drawn-as-it-happened.md)).

```bash
cd viewer
npm ci            # once
npm run view      # serves the repository and prints an address to open
npm run render    # writes the pictures of every published card
npm test          # builds, then a headless smoke test
```

Each page is drawn as one whole cell with its header, text, fields, the rules it is bound by (including those handed down), a when-and-then panel and a footer of slots ([decision 0049](../decisions/0049-a-cell-shows-the-whole-page.md)). Wires attach to port boards, and a connection into a space goes through a port on that space's board, where its rules judge a write ([decision 0052](../decisions/0052-wires-attach-to-port-boards-and-parents-broker-crossings.md), [decision 0059](../decisions/0059-ports-are-bright-labelled-blocks-on-paired-boards.md)). A meaning sets a pen: added yellow, refused coral, heard teal, kept green, thought mint ([design reference](../reference/design.md)). The view's address takes `?graph=<url>&mode=dynamics|topology&step=N&theme=light|dark&bare=1&explore=1`. It is restyled only through `src/view.css` and the token file.

The view is derived data, in the sense of [decision 0017](../decisions/0017-derived-data.md). A live screen that updates as the history grows is planned, not built ([planned parts](#planned-parts)).

## The terminal connector

**Architecture:** [`part.connect.terminal`](../reference/architecture.md#part.connect.terminal), [`slot.connector`](../reference/architecture.md#slot.connector), [`place.beside.connector`](../reference/architecture.md#place.beside.connector), [`stage.stimulus.connector`](../reference/architecture.md#stage.stimulus.connector), [`stage.act.hands`](../reference/architecture.md#stage.act.hands), [`flow.connect.sense`](../reference/architecture.md#flow.connect.sense), [`flow.connect.act`](../reference/architecture.md#flow.connect.act), built. Specified in [connectors](../reference/connectors.md#the-terminal-connector). Code: `src/conky/connect.py`. Tests: `tests/test_connect.py`. A walk-through is [playing a program](../guide/programs.md).

The terminal connector gives a vault eyes and hands on a program that runs in a terminal. It starts the program, writes what the program shows to one page, and types what another page says into the program. Any page can then play the program: a reflex, a person writing by hand, or a character that asks a model.

```bash
conky connect terminal --vault v --keys "$PWD/keys" --as terminal -- python3 game.py
```

### The pseudo-terminal

The program runs in a pseudo-terminal (PTY) of 80 columns by 24 rows, with `TERM` set to its current value or `xterm`, in a session of its own. The connector keeps the last 100,000 characters of raw output and shows the page the last 60 lines of it, as a terminal would, with control sequences removed. Carriage returns, backspaces and escape sequences are applied or dropped, so a program that redraws a line shows the text it leaves behind. POSIX only: on Windows the command stops with an error that says so.

### The screen page

The default name is `screen`. The connector creates it if it does not exist, with a short body that says what it is and the field `turn` set to 0.

| Part | Meaning |
|---|---|
| Body | The text on the screen: the last 60 lines of the program's output with control sequences removed. |
| `turn` | The number of screens written, counting from 1. |
| `ended` | Empty until the run ends, then a short reason. |

A screen is written when the program's output has been quiet for the settle time (`--settle`, default 0.3 seconds), or when the program closes its output. It is an ordinary signed write by the connector's actor (default `terminal`), so rules apply and it appears in the history. A screen whose text equals the previous one is not written again. When a rule refuses a screen write, the refusal is recorded and printed and the run goes on.

The run ends when the program exits, after `--max-steps` screens (default 200) or on interrupt. The connector then writes `ended` with the reason: `the program exited with status N`, `stopped after N screens` or `interrupted`. The exit code of the command is 0 for each.

### The hands page

The default name is `hands`. The connector creates it if it does not exist. It reads three fields:

| Field | Meaning |
|---|---|
| `keys` | Text to send to the program. It must be text, so a number is quoted: `keys='"1"'` on the command line. |
| `turn` | The number of the screen the keys answer. |
| `enter` | When `false`, no newline follows the keys. Any other value, or no field, sends one. |

The connector types the keys when the hands page has changed, `keys` holds non-empty text, and `turn` equals the number of the current screen and has not been answered already. A hands write for an old turn is ignored, and so is a second write for a turn already answered. With `--first-line` the connector types only the first non-empty line of `keys`, so a page may write its reasoning after its reply and the program still reads one line. The whole text stays in the page.

A page plays the program by reading `screen` and writing `hands` with the turn it is answering. A reaction on the hands page that watches `screen` does this with `turn: other.turn`. A rule refuses a hands write like any other, and the refusal is recorded, so the program never receives refused keys: a rule on the hands page, or on its space, limits what can be typed.

### Polling

The connector finds hands writes by looking at the history of the hands page about twenty times a second (a 50 millisecond poll). A hands write is noticed within a fraction of a second, not at once. Reactions to a screen write run inside that write, so a hands write made by a reaction is seen as soon as the screen write returns.

### Limits

- POSIX only, and text only. Colour and cursor movement are removed.
- The screen is the tail of the output, not a model of a terminal window.
- The program gets the terminal on its standard streams but not as its controlling terminal, so a program that opens `/dev/tty` directly may not work.
- One program and one pair of pages for each run. To play two programs, run two connectors with different `--screen`, `--hands` and `--as`.
- `--screen` and `--hands` must name different pages.

The [Oregon Trail](../examples/oregon.md) and [Sims](../examples/sims.md) examples play real programs through this connector.

## The post connector and letters between theatres

**Architecture:** [`part.connect.post`](../reference/architecture.md#part.connect.post), [`slot.carrier`](../reference/architecture.md#slot.carrier), [`place.beside.post`](../reference/architecture.md#place.beside.post), [`place.beside.send`](../reference/architecture.md#place.beside.send), [`law.post.pinned`](../reference/architecture.md#law.post.pinned), built ([decision 0054](../decisions/0054-a-letter-crosses-between-two-theatres-over-a-carrier.md), [decision 0055](../decisions/0055-a-letter-is-a-page-written-within-a-peer.md)). Specified in [connectors](../reference/connectors.md#the-post-connector). Code: `src/conky/post.py`, `src/conky/carrier.py`. Tests: `tests/test_post.py`.

The terminal connector is not the only one built. The post connector carries a page from one theatre to another. The image is a diplomatic bag: letters cross, laws do not, and the bag is sealed. Each theatre keeps its own rules, and the receiver judges every letter by them.

<p align="center"><img src="../assets/figures/letter.svg" alt="Two theatres side by side with a carrier between them. In the sending theatre a letter page written within a peer page is copied by send into an outbox vault, signed by the key of the post actor, and published as a Git bundle. The bundle crosses by the carrier. In the receiving theatre, take clones the bundle into a temporary folder, checks every commit against the key pinned on the peer page, and writes each letter not yet taken as a write by the peer, judged by the receiver's own rules. A dot carries the letter across." width="760"></p>

Schematic: a letter between two theatres. The outbox, the bundle and the temporary clone are derived data. Only the pages written within the peer page, and what the receiver's rules allow, cross.

```bash
conky connect post send PEER [--vault V] [--keys K] [--out FILE]
conky connect post publish [--vault V] [--keys K] [--out FILE]
conky connect post take PEER [--vault V] [--keys K] [--from FILE]
```

### The peer page

A peer is a page in the receiver's vault, named for the other theatre. It says who they are, it is the actor name on what arrives, and it is the space their letters land in.

| Field | Meaning |
|---|---|
| `key` | The sender's public key line, `ssh-ed25519 AAAA...`. Writing it is the first contact accepted: a signed write by a person, made after checking the key with the other party by another route. |
| `carrier` | Which driver brings the bundle. Default: the `carrier` of `marionette.md`, else `local`. |
| `bundle` | For the `local` driver, the path of the bundle file. |
| `within` | Optional: a space whose rules judge every peer's letters, such as an `inbox`. |

### Sending: the outbox

A character or a person sends a letter by writing a page within the peer page. The image is the out-tray on a desk: the letter is written and put in the tray, and the post is collected later. `send PEER` is the collection.

1. A letter is a page lying directly within the peer page whose latest kept write was not made by the peer, so what arrived is never sent back. It is sent when that latest local commit has not been carried yet.
2. For each, `send` writes the page's fields and body, and nothing of its `rules`, `watch` or `within`, into the outbox `<outboxes>/PEER`, as the actor `post`. The commit's `Cause` is the id of the local commit it came from.
3. It publishes the outbox through the carrier and prints the key of `post`, to pin on the other side after checking it by another route.

The outbox is a vault of its own, made with `conky init` and written with ordinary writes. Git bundles by commit range, not by path, and a signed commit covers a whole tree, so a separate vault is the one way to share a part of a vault without sharing the rest. It lives beside the vault (the `outboxes` key of `marionette.md`, by default `<vault folder>.outboxes`), is derived data, and is safe to delete. A vault whose `outboxes` lies inside it is refused.

What may be written within the peer page is judged as for any space, so the peer page's rules say who may send: `each: "within(event.by, 'staff')"` allows only staff. A page that rule refused was never written, so it is never carried.

### The carrier

A carrier is the seam for real transports. It has two methods and holds no state:

```python
publish(outbox: Path, to: str | None) -> str       # make the outbox available as a bundle; say where
fetch(peer: Mapping, where: str | None) -> Path    # bring the peer's bundle here; return the file
```

The `local` driver, the default, runs `git bundle create FILE main` and returns the path. On the other side it returns the file named by the peer page's `bundle` field, or `--from`. It reads nothing of the other theatre except that file, so a shared folder, a mail attachment or a removable drive carries a letter, and a test can take with the sender's vault deleted. The first real carrier planned is Radicle, with a private repository for each outbox and the receiver's key allowed. It is not built. The carrier a vault uses by default is the `carrier` key of `marionette.md`.

### Taking letters in, and the pinned key

`take` works in this order, and a failure before the last step writes nothing:

1. It reads the peer page and asks the carrier for the bundle file.
2. It clones the bundle into a temporary folder, so nothing foreign enters the receiver's repository, and verifies it as a vault.
3. It checks every commit against the one key on the peer page, with an allowed-signers file that holds that key alone. The bundle's own list of signers proves nothing and is not used. A commit signed by any other key, even one the bundle lists, stops the take.
4. It lists the bundle's kept writes, oldest first, and skips those already taken.
5. For each, it reads the page as written, keeps its fields and body, leaves its `rules` and `watch` behind and says so, sets its `within` to the peer page, and writes it to the receiver's vault as the peer, with `Cause` set to the foreign commit.

With no key on the peer page, nothing is taken and the error prints the key the bundle is signed by and the exact `conky write` command that would pin it, to run only after the key is checked with the other party.

A letter is judged like any write: by the rules of the spaces it lies within, and by the limits of a write bound to a space. It cannot change a page that lies outside the peer's space, cannot carry a `secret` or `command` field, and cannot overwrite the peer page itself. A refusal is recorded like any other, with the letter's `Cause`.

**Who a letter is.** `take` knows a letter by the `Cause` its outbox commit carries, which is the commit it came from in the sender's theatre, and by the outbox commit's own id only when it has none. A rebuilt outbox has new commit ids and the same causes, so nothing is taken twice. The signature checked is the outbox commit's, by the pinned key, and it covers the `Cause` line, so the sender cannot be made to claim another commit. An edit of a letter already sent is a new local commit, is carried again, and arrives as an update to the same page. Nothing records what is taken apart from the history: the foreign commits already taken are the `Cause` values of commits by the peer. A letter that was refused is refused once.

A space can say who may write. `each: "within(event.by, 'peers')"` on an inbox admits letters only from peers that lie within `peers`, and `each: "!has(page.text) || size(page.text) < 500"` turns away a long one. An `on: refusal` entry on the peer page counts or notes every letter turned away.

### What a bundle reveals, and the limits

- There is no encryption. Whoever can fetch a bundle can read every page and every version in that outbox, every refusal and the public keys of its actors. Use one outbox for each recipient where letters must stay apart.
- The `local` driver only. Announcing and finding peers are not built, because nothing consumes them.
- Sending is a command, not a watcher: nothing is sent until `send` runs.
- One key for each outbox. A key change is a new peer write after a check by another route.
- No address is resolved across a network.

## Exports

**Architecture:** [`part.export.obsidian`](../reference/architecture.md#part.export.obsidian), [`part.export.notion`](../reference/architecture.md#part.export.notion), built. Specified in [connectors](../reference/connectors.md#showing-a-vault-elsewhere). Code: `src/conky/export.py`. Tests: `tests/test_export.py`.

An export writes the vault's present state as a folder another program can open. It is derived data: the notes come only from the pages committed at the latest commit, so a stray edit to `pages/` never reaches them, and nothing is written back. The same vault gives the same bytes. Each run deletes and rewrites its own folder, and refuses a `--out` that is the vault, holds it, or is a folder not made by an earlier export. The default folder is `dist/<form>/` inside the vault, and the command adds `dist/` to `.git/info/exclude`, not to a tracked file, so the history is untouched and `conky verify` still passes.

### Obsidian

```bash
conky export obsidian [--out FOLDER]
```

| File | Content |
|---|---|
| `NAME.md` | One note for each page, as committed. Its frontmatter is the note's properties and its `[[links]]` and `![[embeds]]` are Obsidian's own marks. |
| `SPACE/` | A folder for each space. A page within a space sits in that space's folder, and the space's own note is `SPACE/SPACE.md`. |
| `spaces.canvas` | The overview to open first: only the spaces, as groups nested as they are within each other, each labelled with its name and page count. |
| `conky.canvas` | Every page and every relation, as a JSON Canvas. Relations are edges labelled `within`, `watch`, `ask` or `writes`. |
| `who.md` | A table of who signed what, generated from the history. |

`who.md` has one row for each page, in name order: the page, who signed its last change, when (UTC), the `Kind` trailer, the first seven characters of its `Cause`, and how many commits changed it. Refusals are not counted. A page named `who` would share a note name with `who.md`, so give it another name. Both canvases follow the JSON Canvas specification 1.0. No Obsidian application settings are written.

### Notion

```bash
conky export notion [--out FOLDER]
```

The same tree of notes without the canvases, to `dist/notion/`, with `who.md` beside them and the whole tree again as `conky.zip`. Each note's frontmatter is moved to a fenced `yaml` block at the top, because Notion's import does not say what it does with frontmatter. Links and embeds stay as written, so `[[links]]` are likely to stay plain text in Notion. The zip holds one folder, `conky/`, and nothing hidden, because Notion warns that hidden files can make a zip fail. To import, open Notion's import dialog, choose Markdown and select `conky.zip`.

> [!WARNING]
> The Notion result was not tried in Notion. That folders become nested pages is Notion's documented behaviour for a zipped folder, not something observed here. AFFiNE is not supported because no file import was confirmed.

## The theatre and marionette

**Architecture:** [`part.theatre`](../reference/architecture.md#part.theatre), built ([decision 0050](../decisions/0050-a-theatre-knows-itself.md), [decision 0051](../decisions/0051-the-theatre-is-a-page.md)). Specified in [the command line reference](../reference/cli.md#theatre). Code: `src/conky/theatre.py`. Tests: `tests/test_theatre.py`.

A theatre is one distinct conky system: its vault together with the settings that are true only of the machine it runs on. A thing has a part that says what it is, which lives in the vault and travels, and a part that says where it is running, which stays on the machine. A provider's page and its secret in the environment already work this way, and `marionette.md` generalises it.

`marionette.md` sits at the root of the vault's folder. It is Markdown with frontmatter, the same document form as a page, but not a page of the vault: its frontmatter is the settings and its body is free prose that nothing reads. It is optional and never part of the history. `init`, and the first read of a file written by hand, add it to `.git/info/exclude`, and `verify` fails if the history holds it. A vault that is cloned or bundled arrives without it and runs on defaults.

```markdown
---
name: lemon
domain: home
keys: ~/.conky/keys
provider: claude
command:
  stand: python3 stand.py
carrier: local
---
Notes about this machine. Nothing reads this.
```

| Key | Meaning | Default |
|---|---|---|
| `name` | The theatre's short name: lowercase letters, digits, `-` and `_`. | The `name` of the vault's page `theatre`, else the folder's name, lowercased, else `theatre`. |
| `domain` | The domain of the full name. | `local` |
| `keys` | The private key directory. | `~/.conky/keys` |
| `cache` | The cache directory. | `~/.conky/cache` |
| `provider` | The provider an ask without one uses: `anthropic`, `openai`, `claude`, `codex` or `none`. Same as `CONKY_PROVIDER`. | A model is detected. |
| `model` | The model for that provider. Same as `CONKY_MODEL`. | None. |
| `command` | A mapping of a command name to its command line. Same as `CONKY_COMMAND_<NAME>`. | None. |
| `carrier` | The carrier a peer page names none for. | `local` |
| `outboxes` | The folder that holds an outbox for each peer. A folder inside the vault is refused. | `<vault folder>.outboxes` |

**Precedence.** A command-line flag, then an environment variable, then `marionette.md`, then the default. `name`, `domain`, `provider` and `model` have no flag, and `keys` has no variable. Relative paths in the file are relative to the file's folder. A file that is malformed, or names a key not in the table, stops the command with a reason that says what to write instead.

**The full name.** `conky theatre` prints the theatre as `<name>-<short id>.<domain>`, where the short id is the first eight characters of the vault's first commit, which every clone shares. The id is left out until the vault has a first commit. It then prints the identity, the vault path, the settings file, and each setting with where it came from (`flag`, `environment`, `marionette.md`, `theatre page` or `default`). A secret is never printed: for each key variable and each `CONKY_SECRET_<NAME>` it says only whether the variable is set.

**No secrets.** A key whose name holds `secret`, `token`, `password` or `api_key` is refused with advice to put the value in the environment.

**The theatre page.** A vault may also have a page named `theatre`. It is the outermost space: every other page lies within it, last in the order of spaces, so its rules, words and reactions reach the whole vault, and it lies within nothing. See [spaces](spaces.md).

> [!NOTE]
> `name` and `domain` are printed, and nothing else reads them yet.

## Assimilate and stopped vaults

**Architecture:** [`part.vault.assimilate`](../reference/architecture.md#part.vault.assimilate), [`flow.vault.assimilate`](../reference/architecture.md#flow.vault.assimilate), built. Specified in [the command line reference](../reference/cli.md#assimilate). Code: `src/conky/assimilate.py`. Tests: `tests/test_assimilate.py`.

A vault travels alone: cloned or bundled anywhere, it verifies, and it holds no private key. `conky assimilate` is the proof. It takes over a stopped vault from its folder alone, checks it, reads it and carries on from where it stopped, as a new actor with a new key. It is the mechanical form of the assimilation test. No model is involved, so it shows that state travels and resumes and says nothing about how an agent behaves.

```bash
conky assimilate                                   # the stopped lemonade stand that ships with conky
conky assimilate ./some-vault --into resumed       # a directory, a Git bundle or a URL
conky assimilate ./some-vault --then cooler cups=40 --as newcomer
```

The run has five steps, each narrated:

1. **Take the folder.** `git clone` of the source into a new folder. Nothing else is copied: no keys and no settings.
2. **Check it.** Signed commits, valid trailers and a clean tree. A failure prints the first problem, writes nothing and exits 1. Otherwise it prints the counts and the last change.
3. **Read the room.** Each page's space, rules (own and inherited) and watches, from the files only.
4. **Carry on as a newcomer.** A new actor with a new key is made under a name that has none, and the carry-on writes are made as that actor. The original author's key is not needed. With the shipped vault the carry-on is a busy hour at the cooler that makes the supplier order lemons. `--then PAGE FIELD=VALUE ...` adds writes of your own, and a refusal of one of them is reported without failing the run. A write that the shipped vault expects to react and does not is a failure.
5. **Check again.** `verify` once more, and a list of what the carry-on added.

It ends with what was shown and what was not. `--into` defaults to `./conky-assimilated`, `--as` to `newcomer`, and `--keys` to `./keys`. It refuses an existing `--into` folder, an actor that already has a key in the key directory, and an actor already listed in the vault's signers, each with a message that names the flag to change.

The model-backed form of the test, scoring behavioural continuity apart from state continuity, is planned ([planned parts](#planned-parts)).

## The demo

**Architecture:** [`part.cli.demo`](../reference/architecture.md#part.cli.demo), built. Specified in [the command line reference](../reference/cli.md#demo). Code: `src/conky/demo.py`, `src/conky/examples/`. Tests: `tests/test_demo.py`.

`conky demo` builds a small example vault with the real write path and narrates it. It is the first command a newcomer runs: no model, no network, no key to set up, and about a second to run. Two examples ship, listed by `conky demo --list`:

| Name | What it shows |
|---|---|
| `lemonade` (the default) | A stand with a house rule, a supplier that orders for itself, and a daybook that notices how long it has grown. Seven steps. See [a lemonade stand](../examples/lemonade.md). |
| `team` | A team space where every task needs an owner, and a board that reacts when a task is done. |

```bash
conky demo [NAME] [--into FOLDER] [--list]
```

An example is a YAML file in `src/conky/examples/` with a title, a summary, a page to look at, and steps. Each step has a line of narration and one write by a named actor. `demo.build` creates the vault at `--into` (default `./conky-demo-NAME`) with keys beside it, runs each step, prints what each write did and which pages then changed by themselves, and ends with the three commands that look further: `git log --oneline`, `conky read PAGE` and `conky verify`. A malformed example is refused with a message that says which step is wrong. The demo refuses a folder that already exists.

The larger examples are told as stories in [the examples](../examples/README.md): [a lemonade stand](../examples/lemonade.md), [the Oregon Trail](../examples/oregon.md), [the Sims](../examples/sims.md) and [GTA](../examples/gta.md).

## The bench

**Architecture:** [`part.test.bench`](../reference/architecture.md#part.test.bench), marked planned in the index (R8). Code: `bench/`. Tests: `tests/test_bench*.py`, `tests/test_playbooks.py`.

The bench is not part of the runtime. It is the measuring side of the edge: tools that draw a character with a real model many times and publish what happened. It is in this layer because it touches a vault only from outside, through the same commands as anyone. The architecture index marks the harness-neutral benchmark as planned, and the code that exists is the apparatus for it: cards, a walk, a runner, an analysis and a publisher. Nothing has been benchmarked to the standard of a result. Two pilots have run unscripted on one small model, and they support no claim ([results](../research/results.md)).

### Cards

A card is a playbook whose `says: live` steps a real model answers, drawn several times ([playbooks](../reference/playbooks.md#cards)). The pages, steps and checks are the same as a free test, so one language covers the free test and the paid measurement. A card states itself before it runs, in seven statements, and the runner refuses a card that lacks any: `objective`, `hypothesis`, `success`, `forecast`, `par`, `dial` and `if_not`. Cards live in `bench/cards/`, and `python -m bench.cards CARD.yaml --draws N` draws one. Each draw is a fresh vault in its own folder, every model call is counted and kept, and the draws share one call cap. A card can carry judged checks, each with a question, evidence and scale, answered once per draw by a judge model with a fixed prompt.

```bash
python -m bench.cards bench/cards/a-clerk-notices-what-changed.yaml --draws 5
python -m bench.cards --read DIR      # a plain summary of a drawn card
```

A primitive is added to the runtime only when a card fails without it. That is the rule `CLAUDE.md` calls few parts, much said.

### The walk

`python -m bench.walk` walks one run of the trail one stage at a time and stops at the first stage that fails, with no model: the scripted backend answers. It checks the game is fetched and verified, the same seed gives the same first screen twice, the metering door records a call, the arm's agent receives the screen byte for byte, the answer reaches the game, a stop and a fresh process carrying on, and the analysis reading the run. This is the rule of building on bedrock: a new layer is run one step at a time and looked at before anything is built on it.

### Publishing

`python -m bench.publish RESULTS_DIR --name pilot-1 --kind pilot` writes the charts (light and dark), `runs.csv` and `runs.json`, the results page and the README block from the run files alone. Nobody edits its output, and running it again on the same runs writes the same files. `--kind pilot` says the runs are too few to support a claim, and the words say so. Runs write only outside the repository, and published results are the only runtime output allowed into it, under `docs/results/`. `python -m bench.dynamics RUN_DIR` writes the `graph.json` that [the view](#the-view) draws.

## Planned parts

These are planned or ideas. Nothing at the edge reads them.

| Id | What | State |
|---|---|---|
| [`part.connect.protocol`](../reference/architecture.md#part.connect.protocol) | Connectors for the protocols people already use, each a door and not a room. | planned, R25 |
| [`kind.tool`](../reference/architecture.md#kind.tool), [`kind.shelf`](../reference/architecture.md#kind.shelf) | One page for each tool of a tool server, where a call is a write; a space of tool pages. | planned, R25 |
| [`part.screen`](../reference/architecture.md#part.screen), [`part.screen.page`](../reference/architecture.md#part.screen.page), [`part.screen.update`](../reference/architecture.md#part.screen.update) | A screen derived from the pages as A2UI messages, one static page that renders them with no server, and updates as the history grows. | planned, R11b to R11d |
| [`kind.layout`](../reference/architecture.md#kind.layout) | How the screen is composed, asked for once and kept by reflex. | planned, R11g |
| [`part.test.bench`](../reference/architecture.md#part.test.bench) | The harness-neutral benchmark against other agent harnesses: scenarios, adapters and raw traces. | planned, R8 |
| [`part.test.trial`](../reference/architecture.md#part.test.trial) | The exploratory trail trial: a party plays a text Oregon Trail through the terminal connector, run by conky and by a plain single-loop baseline. | planned, R27 |
| [`part.test.resume`](../reference/architecture.md#part.test.resume) | The model-backed resume test, scoring behavioural continuity apart from state continuity. | planned, R7 |
| [`stage.stimulus.clock`](../reference/architecture.md#stage.stimulus.clock), [`kind.clock`](../reference/architecture.md#kind.clock) | A page written as time passes, watched by anything that depends on time. Nothing writes one yet. | planned, R12 |
| [`kind.feed`](../reference/architecture.md#kind.feed) | A page for each outside source a vault follows, read on the clock by a connector. | idea, R37 |
| [`part.history.said`](../reference/architecture.md#part.history.said) | What is happening and not yet recorded, said as a line in a file beside the vault, never read back by the runtime. | idea, R47 |
| [`part.screen.live`](../reference/architecture.md#part.screen.live) | A model's answer shown to a person while it arrives, with only the finished answer written. | idea, R36 |
| [`part.screen.desktop`](../reference/architecture.md#part.screen.desktop) | A desktop drawn from what one character read, said and did, live or replayed. | idea |
| [`part.docs.pages`](../reference/architecture.md#part.docs.pages) | Each entry of the architecture index written as a page in a vault of the project's own. | idea, R48 |

## What to read next

- [connectors](../reference/connectors.md), [providers](../reference/providers.md) and the [command line reference](../reference/cli.md) for exact lookup.
- [Characters](characters.md), the layer below, for what a connector's pages feed.
- [Playing a program](../guide/programs.md) for a connector run end to end.
- [The examples](../examples/README.md) for whole systems.
