---
kind: reference
title: Vocabulary
status: current
date: 2026-12-06
source: maintainers
---

# Vocabulary

## Overview

This page lists every name conky has. The first part, the ontology, shows how the plain words relate and which layer and page of this book explains each. The rest is a set of tables, one for each kind of name: commands, keys, trailers, refusals and so on. It is the one place a new name is introduced ([decision 0027](../decisions/0027-the-vocabulary-is-what-exists.md)).

`tests/test_house.py` reads the tables and compares each with the code in both directions. A name in the code with no row fails, and a row the code no longer has fails. A rename changes the code and this page in the same change.

## Philosophy

The vocabulary is what exists, and only what exists, in one place the code is checked against ([`law.word.exist`](architecture.md#law.word.exist), and [the root philosophy](../philosophy.md#few-parts-much-said)). A list of banned or retired names is debt, so none is kept. A new concept is built from existing words or it does not land.

## Paradigms

Look a name up here before you coin one. If a word you need is missing, the question to ask is whether a character could compose it from the words below, not which row to add ([paradigms](../paradigms.md)).

## Ontology

The six layers, from the store upwards, are `layer.git`, `layer.history`, `layer.reflex`, `layer.space`, `layer.character` and `layer.edge` in the [architecture index](architecture.md#3-layers). Each plain word below belongs to one of them. The arrows say what a word is made of.

```mermaid
flowchart BT
  subgraph L1[1 Git]
    key[key] --> seal[seal]
  end
  subgraph L2[2 Pages and history]
    page[page] --> write[write]
    write --> event[event]
    event --> refusal[refusal]
    embed[embed] --> page
    vault[vault] --> page
  end
  subgraph L3[3 Reflexes]
    rule[rule] --> watch[watch]
    watch --> measure[measure]
    watch --> codec[codec]
  end
  subgraph L4[4 Spaces]
    space[space] --> context[context]
    space --> theatrepage[theatre page]
  end
  subgraph L5[5 Characters]
    ask[ask] --> provider[provider]
    ask --> budget[budget]
    ask --> cache[answer cache]
  end
  subgraph L6[6 The edge]
    connector[connector] --> screen[screen and hands]
    connector --> post["post: peer, letter, outbox"]
    theatre[theatre] --> marionette["marionette.md"]
  end
  seal --> event
  event --> rule
  rule --> space
  watch --> ask
  space --> ask
  ask --> connector
```

Schematic: how the plain words stack. A `seal` makes an `event` trustworthy, an event is what a `rule` judges and a `watch` hears, a `space` hands rules and reactions down, an `ask` is a reaction that thinks, and a connector is how the world reaches any of it.

| Plain word | Runtime name | Architecture id | Layer | Explained in |
|---|---|---|---|---|
| vault | `Vault` | [`part.vault`](architecture.md#part.vault) | 2 Pages and history | [history](../primitives/history.md) |
| page | `Page`, `pages/<name>.md` | [`part.page`](architecture.md#part.page) | 2 Pages and history | [history](../primitives/history.md) |
| write | `Vault.write`, `conky write` | [`part.write`](architecture.md#part.write) | 2 Pages and history | [history](../primitives/history.md) |
| read | `Vault.read`, `conky read` | [`part.read`](architecture.md#part.read) | 2 Pages and history | [history](../primitives/history.md) |
| event | a commit, `Kind` trailer | [`part.event`](architecture.md#part.event) | 2 Pages and history | [history](../primitives/history.md) |
| refusal | a `refused` event | [`law.refusal.record`](architecture.md#law.refusal.record) | 2 Pages and history | [history](../primitives/history.md) |
| embed | `![[page#part]]` | [`part.embed`](architecture.md#part.embed) | 2 Pages and history | [history](../primitives/history.md) |
| link, term | `[[name]]`, `aka` | [`law.link.known`](architecture.md#law.link.known) | 2 Pages and history | [history](../primitives/history.md) |
| key | a per-actor signing key | [`part.key`](architecture.md#part.key) | 1 Git | [Git](../primitives/git.md) |
| seal | the commit signature | [`part.seal`](architecture.md#part.seal) | 1 Git | [Git](../primitives/git.md) |
| rule | `rules` | [`part.rule`](architecture.md#part.rule) | 3 Reflexes | [reflexes](../primitives/reflexes.md) |
| watch | `watch` | [`part.watch`](architecture.md#part.watch) | 3 Reflexes | [reflexes](../primitives/reflexes.md) |
| measure, pressure | a self-watch and the field it sets | [`kind.measure`](architecture.md#kind.measure) | 3 Reflexes | [reflexes](../primitives/reflexes.md) |
| codec | a watch `codec` and a `kind: codec` page | [`stage.act.codec`](architecture.md#stage.act.codec) | 3 Reflexes | [reflexes](../primitives/reflexes.md) |
| space | `within` | [`part.space`](architecture.md#part.space) | 4 Spaces | [spaces](../primitives/spaces.md) |
| context | `![[page#context]]` | [`part.space.context`](architecture.md#part.space.context) | 4 Spaces | [spaces](../primitives/spaces.md) |
| theatre page | the page named `theatre` | [`law.space.theatre`](architecture.md#law.space.theatre) | 4 Spaces | [spaces](../primitives/spaces.md) |
| character | a page with `watch` entries or an `ask` | [`kind.character`](architecture.md#kind.character) | 5 Characters | [characters](../primitives/characters.md) |
| ask | `ask`, `conky ask` | [`slot.ask`](architecture.md#slot.ask) | 5 Characters | [characters](../primitives/characters.md) |
| provider | a page with `api`, `url`, `model` or `command` | [`kind.provider`](architecture.md#kind.provider) | 5 Characters | [characters](../primitives/characters.md) |
| budget | `budget: {asks: N}` | [`law.budget.held`](architecture.md#law.budget.held) | 5 Characters | [characters](../primitives/characters.md) |
| answer cache | the cache folder | [`part.answer.cache`](architecture.md#part.answer.cache) | 5 Characters | [characters](../primitives/characters.md) |
| answer that is pages | `ask.writes` | [`law.answer.pages`](architecture.md#law.answer.pages) | 5 Characters | [characters](../primitives/characters.md) |
| connector | `conky connect` | [`slot.connector`](architecture.md#slot.connector) | 6 The edge | [the edge](../primitives/edge.md) |
| screen, hands | pages written and read by `terminal` | [`kind.screen`](architecture.md#kind.screen), [`kind.hands`](architecture.md#kind.hands) | 6 The edge | [the edge](../primitives/edge.md) |
| peer, letter, outbox, carrier | `post` | [`part.connect.post`](architecture.md#part.connect.post) | 6 The edge | [the edge](../primitives/edge.md) |
| theatre, marionette.md | the vault with its machine settings | [`part.theatre`](architecture.md#part.theatre) | 6 The edge | [the edge](../primitives/edge.md) |
| demo, assimilate, export | `conky demo`, `assimilate`, `export` | [`part.cli.demo`](architecture.md#part.cli.demo), [`part.vault.assimilate`](architecture.md#part.vault.assimilate), [`part.export.obsidian`](architecture.md#part.export.obsidian) | 6 The edge | [the edge](../primitives/edge.md) |

> [!NOTE]
> The tables below are checked against the code. The ontology above is explanation and is not.

## Concepts

| Name | Meaning |
|---|---|
| `vault` | A Git repository whose commits are the history and whose files are the pages. |
| `page` | A Markdown file with frontmatter: a character with fields, rules, watches and a body. |
| `key` | A signing key that belongs to one actor and never enters the vault. |
| `page name` | Lowercase letters, digits, `-` and `_`, at most 64 and starting with a letter or digit. A page cannot be named `within`, `link` or `refusal`, which are watch relations, and `members` and `context` cannot be field names. |
| `link` | A page name written in a page so that one page points at another. |
| `term` | A page that lists the phrases it is known by in a field `aka`. Text that uses one of the phrases counts as linking to the page, and `terms(TEXT)` names the pages a text uses. |
| `within(NAME, SPACE)` | A function in expressions: whether a page called NAME exists and lies within SPACE, so a space can say who may write. |
| `embed` | `![[page]]`, replaced by a field, a body or, for a space, the list of its members, or with `#context` what the spaces above a page say (each introduced by `NAME says:`, nearest first, the nearest 5 shown), when a page is read. `#` selects the part. An embed in the text an embed brings in is followed too, to a depth of 3, and a loop or a deeper embed is replaced by a stage direction. |
| `budget` | A field of a page: how many asks it may make since the budget was last written. A space's budget is a default for each member. |
| `asks` | In an expression, `asks.spent` and `asks.left`: the asks a page has made under its budget and the asks it has left. In a prompt, `![[PAGE#asks]]` says how many are left. |
| `codec` | A page with `kind: codec` and `bindings`, a list of `{from, to}` pairs where `from` is a JSON pointer into the source page's fields and `to` is a field of the target. A watch entry with `codec` applies it by reflex, with no model call. |
| `kind` | A field a page may carry. The runtime reads it for one value: `codec`. |
| `bindings` | The field of a codec page that lists its `{from, to}` pairs. |
| `identity` | The public key that names a link endpoint, written as 64 lowercase hexadecimal characters. The Rust link layer ([the link](../primitives/link.md)). |
| `secret` | The 32 bytes a caller gives to make an endpoint. Its identity is the matching public key. It is never printed, never stored by the link, and never sent. |
| `endpoint` | A place in the link that listens and dials, named by its identity. It holds no state shared with another endpoint except through a connection. |
| `link address` | Where an endpoint can be dialled, as plain text that can be passed to another process. |
| `connection` | A proven pairing of two endpoints for one protocol label. Each end is told the other's identity before any byte of a stream is delivered. |
| `stream` | Bytes both ways on a connection, in order and unchanged, ended only by the writer finishing it. A failure is an error and never looks like an end. |
| `protocol label` | The short text a dial names and an endpoint was told to accept, such as `conky/test/0`. |
| `admit` | The identities a thing lets in, and nobody when none is listed. An endpoint admits the identities its cell's page lists (the union of the `admit` lists of its `in` and `wall` entries and what a wall adds); the caller's own list is not kept beside the page. On an `in` or `wall` entry the key `admit` is one line of identities separated by one space, and a port refuses an opener it does not list with the reason `admit`. |
| `dial list` | The identities an endpoint may dial, the outward twin of `admit`. A dial to another identity fails before anything is sent. A held cell's endpoint has one, so it cannot wire straight out. |
| `mesh` | The value that memory-body endpoints meet in. There is no global one. |
| `memory body` | The link body that connects endpoints inside one process and needs no network, no file system and no clock. |
| `network body` | The link body, built on iroh, that connects endpoints across processes and machines. With default settings it listens on loopback only. |
| `cell` | One keyed, named thing with a life of its own: the Rust core's unit ([the cell](../primitives/cell.md)). It is made once, opened after, and started and stopped as the same cell. |
| `description` | What a cell is: a document in the form of a page whose frontmatter starts `cell: 1` and holds its identity and its name, and may hold fields a layer above declares, with a Markdown body. It may hold `holds`, `admit`, `ports`, `program` and `answers`. It travels and holds no address. In a folder home it is the file `description.md`. |
| `home` | Where a cell is kept between runs on this machine: its secret and its description, and nothing else. |
| `memory home` | The home that is a value the caller holds. It needs nothing and builds on every target. |
| `folder home` | The home that is a folder holding two files, `secret` and `description.md`. Not built for the browser. |
| `life` | A started cell's work, handed to the caller to drive as a task or as the whole of a process. It ends when the cell is stopped. |
| `port` | One socket of a cell: a name, a kind and a type ([the port](../primitives/port.md)). |
| `board` | A cell's complete list of ports, in the standard order: inputs, then outputs, then slots, then wall ports. It is declared in the `ports` field of the description. |
| `port kind` | What a port is for: `in` (the cell takes something in), `out` (the cell gives something out) or `slot` (something else must fill it) or `wall` (a socket in the cell's wall, opened as an input and opened from as an output). |
| `type` | A port's label, such as `text/plain`. Two types are the same when their labels are equal. |
| `short name` | A port's name on its board for showing it: the prefix of its kind and its index from 0, such as `in0`, `out0`, `slot0` and `wall0`. |
| `answerer` | What is handed each stream opened to an input, with the port's name and the opener's proven identity. A cell's program half is an answerer made by the room. |
| `conky/port/1` | The protocol label on which a port is opened: the first line of a stream names a port and a type, and the cell answers `ok` or refuses with a reason and its description. The reasons are `malformed`, `unknown`, `kind`, `type`, `admit` (the port's `admit` list does not hold the opener, and the refusal names the identities it does) and `unanswered`. |
| `conky/cell/1` | The protocol label of the one question a cell answers: describe yourself. |
| `plug` | A cell's identity and one of its ports, written `<identity>/<port>`, kept as the key `plug` on the entry of a slot, an output or a wall port in the `ports` field ([the plug](../primitives/plug.md)). On a slot it names what fills the slot; on an output or a wall port it names where it is wired, and for a wall port where a crossing goes on. An entry with no `plug` key is empty. |
| `unplug` | Empty a slot or an output by removing its `plug` line from the cell's description. A port that holds no plug is left alone. |
| `replug` | Point a slot or an output that is plugged at another port by replacing its `plug` line; it takes effect at the cell's next open of the slot or of a wire on the output. |
| `default` | The key of an output's, a wall port's or a slot's entry that says what the port gives when nothing answers it, written once; its one value is `none`, and an entry with no `default` key has it. An `in` entry holds none. |
| `none` | The default of an output or a slot: nothing answers, and the open says why. |
| `rewrite` | A change of a cell's description through the cell, stopped or running, one at a time and kept whole in its home. It keeps `cell: 1`, the identity and the name, has no history and is judged by no rule. |
| `Dial` | The identity to reach, the addresses to try and the time a dial may take, as one value, used by the cell's and the port's calls that dial. |
| `wire` | An output of one cell wired to an input of another: what the output's `plug` and the input on the other's board say, opened as one stream on `conky/port/1` and carrying messages ([the wire](../primitives/wire.md)). It writes no document. |
| `message` | A body of up to 1,048,576 bytes and the list of hops it took, framed on a wire. A caller makes one with no hops; a message received keeps the ones it arrived with. |
| `hop` | One crossing of a message: the port that faces out the message left by and the input or wall port it reached, two plugs. Each send adds one, and a wall adds one at each socket it passes a message on at, a message crosses at most 16, and only the last is checked. |
| `message <hops> <length>` | The head line of a frame, with the hop count and the body's length in decimal: then one line per hop, first first, and exactly the body. |
| `done` | The line the receiving end of a wire writes once it has given the end, so that a finish that succeeds says every message was read. A receiving end may hold it back and write it only after it has decided; a wall writes it only after its own finish onward has succeeded, so a finish through a wall says that every wall on the way read every message and finished onward. |
| `refused: <reason>` | The line the receiving end writes when it refuses a stream. For a frame it gives the first reason that holds: `malformed` (a line out of form or too long, or the stream ends inside a message), `hops` (over 16 declared), `size` (a body over 1,048,576 bytes declared), `route` (no hop, or a last hop not from the opener to this input) or, from what answers, `wall` (a wall would not let the crossing through or could not pass it on) or `room` (the program half of the receiving cell refused a message or was stopped). |
| `wall` | A cell's boundary: what a cell holds is reached only through the holder's wall ports, each judging a crossing by its `admit` list and passing it on with one more hop; a crossing that cannot go on is refused with `wall` and reported ([the wall](../primitives/wall.md)). |
| `holds` | The field of a holder's description that names the cells it holds: a block sequence of entries, each with an `identity`. A held cell admits and dials only its holder, the cells beside it and the cells it holds. No field holds nothing. |
| `room` | Where a cell's program half runs, and the plain word for the layer ([the room](../primitives/room.md)). A room gives the program its board and nothing else. The room used is said at every start as one of three kinds: `component` (the program is a WebAssembly component confined to its board), `unconfined` (the starter's own code, which nothing holds) or, when nothing can run what the page names, the kind `none`, with the reason. What cannot run lowers the result and says so; it never blocks a start. |
| `program` | The field of a cell's description that names its program half by the digest of a component's bytes, written `sha256:` and 64 lowercase hexadecimal characters. It is written with `answers` and never without. |
| `answers` | The field beside `program` that names the interface the component answers: `conky:room/cell@0.1.0`. |
| `rooms` | The field of a machine's local document that lists the kinds of room it offers, a block sequence with one `kind` per entry in the order to try. A kind a build does not run is skipped and said. |
| `conky:room/cell@0.1.0` | The one interface a program half answers, in `rust/crates/conky-room/wit/room.wit`. The component imports `board` (`describe` gives the cell's description, `send` sends one message on an output) and exports `take`, which is called once for each message at an input, with its hops. Every other import of the component is a trap that stops the cell. |
| `wasmtime` | The feature of the room crate that builds the engine behind `component`. It is off by default and host only. |
| `rule` | An expression the runtime evaluates before a write is kept. |
| `event` | A commit: one write or one refusal. In a rule it is the write being judged, with `kind`, `by`, `reason` and `id`; in a watch it is the event reacted to. |
| `seal` | The signature on an event. |
| `space` | A page that other pages lie within, handing down its rules. A space may carry `shows`, which says how many of its members an embedded list shows and in what order. |
| `theatre` | One distinct conky system, the outermost thing everything in it lives in: its vault together with `marionette.md`, the settings true only of the machine it is running on. Also the page named `theatre`, the outermost space: when a vault has it, every other page lies within it, and the id of the vault's first commit is the theatre's identity. |
| `marionette.md` | The optional settings file at the root of a vault's folder: Markdown with frontmatter, kept out of the vault's history, never a page. |
| `peer` | A page that stands for another theatre: its `key` pins that theatre's public key, it is the actor name on what arrives from there, and it is the space those letters land in. |
| `letter` | A page written within a peer's space and carried to that theatre, or written in an outbox, and taken into the other theatre as an ordinary write by the peer. |
| `outbox` | A small vault of derived data, one for each peer, that holds the letters carried to it, authored by `post`. It sits outside the main vault's history and can be deleted and rebuilt. |
| `carrier` | A plug that makes an outbox available as a Git bundle and brings a peer's bundle here. The `local` driver hands over a file. |
| `post` | The connector that sends the letters written within a peer's space, publishes an outbox and takes a peer's letters in. |
| `error` | A message that says what went wrong and what to do next. |

## Verbs

| Name | Meaning |
|---|---|
| `read` | Return a page with its embeds resolved. |
| `write` | Commit a change to a page, or commit the refusal of it. |
| `watch` | Name a page whose writes make this page react, or, wrapped in `each`, every page within a space. |

## Commands

| Name | Meaning |
|---|---|
| `init` | Create an empty vault. |
| `write` | Write fields and a body to a page. |
| `ask` | Ask a model and write the answer to a field of a page. |
| `theatre` | Print the vault and settings this folder runs with, and where each value came from. |
| `model` | Print which model an ask without a provider would use. |
| `cache` | Show the cache of costly answers, or clear it. |
| `read` | Print a page with embeds resolved. |
| `log` | Print the history, oldest first. |
| `verify` | Check the tree, the objects, the seals and the history. |
| `rebuild` | Restore the working tree to the committed state. |
| `connect` | Run a connector beside the vault. |
| `demo` | Build a small example vault and show it working. |
| `assimilate` | Take over a stopped vault from its folder alone. |
| `export` | Show a vault's committed pages in another form, under `dist/`. |

## Global options

| Name | Meaning |
|---|---|
| `--vault` | The vault directory, in place of the nearest vault at or above the current folder. |
| `--keys` | The directory that holds private keys. |
| `--cache-dir` | The directory that holds the cache. |
| `--cache-mode` | What the cache may do: `on`, `off`, `refresh` or `only`. |
| `--color` | Whether output is styled: `auto`, `always` or `never`. |

## Command options

| Name | Meaning |
|---|---|
| `write --body` | The new body of the page. |
| `write --as` | The actor that makes the write. |
| `ask --provider` | The page that describes the model. |
| `ask --writes` | The space the answer may write pages into. |
| `ask --prompt` | The question, with embeds resolved. |
| `ask --as` | The actor that makes the write. |
| `demo --into` | The folder to create. |
| `demo --list` | List the examples and do nothing else. |
| `assimilate --into` | The folder to create. |
| `assimilate --as` | The name of the new actor. |
| `assimilate --then` | A write to make as the new actor, repeatable. |
| `export --out` | The folder to write, in place of `dist/<form>/`. |
| `connect terminal --as` | The connector's actor name. |
| `connect terminal --screen` | The page that receives the screen. |
| `connect terminal --hands` | The page that says what to type. |
| `connect terminal --settle` | Seconds of quiet that end a screen. |
| `connect terminal --max-steps` | The most screens to write. |
| `connect terminal --first-line` | Type only the first non-empty line of the keys. |

## Theatre keys

| Name | Meaning |
|---|---|
| `name` | The theatre's short name. The `name` field of the theatre page is the next choice. |
| `domain` | The domain of the theatre's full name. |
| `keys` | The private key directory, the same as `--keys`. |
| `cache` | The cache directory, the same as `--cache-dir`. |
| `provider` | The provider an ask without one uses, the same as `CONKY_PROVIDER`. |
| `model` | The model for that provider, the same as `CONKY_MODEL`. |
| `command` | A mapping of command name to command line, the same as `CONKY_COMMAND_<NAME>`. |
| `carrier` | The carrier a peer page names none for: `local`. |
| `outboxes` | The folder that holds an outbox for each peer. |

## Connectors

| Name | Meaning |
|---|---|
| `terminal` | Gives a vault eyes and hands on a terminal program. |
| `post` | Sends the letters written within a peer's space, publishes an outbox vault and takes a peer's letters into this one. |

The `post` connector has three actions, each of which also takes `--vault` and `--keys`: `post send PEER [--out FILE]` carries the letters written within `PEER` and writes the bundle to `FILE`; `post publish [--out FILE]` hands the outbox vault to the carrier; and `post take PEER [--from FILE]` takes in the peer's letters not yet taken from the bundle at `FILE`. The checked table of command options above lists the options of `connect terminal`, and these action flags are listed here in prose.

## Reserved keys

| Name | Meaning |
|---|---|
| `within` | The space a page lies within, or a list of spaces when it lies within several; the first is its home. |
| `rules` | The list of rules a page and the pages in its space must satisfy. |
| `watch` | The list of watch entries that say how a page reacts. |

## Shows keys

| Name | Meaning |
|---|---|
| `most` | The most members a space's embedded list shows, from 1 to the cap of 20. |
| `first` | An expression that gives each member a number; the highest are shown first. |

## Budget keys

| Name | Meaning |
|---|---|
| `asks` | The most times the page may ask a model since the budget was last written, a whole number of zero or more. |

## Watch keys

| Name | Meaning |
|---|---|
| `on` | The page whose writes this entry reacts to, or a relation. |
| `when` | The expression that must hold for the entry to act. |
| `set` | Fields to write, each from an expression. |
| `ask` | A question to put to a model, in place of `set`. |
| `codec` | Applies a codec page in place of `set` or `ask`: `from` names the source page and `to` the target, both required, and `by` optionally names the codec page. Without `by`, the nearest space above the source with `kind: codec` is used. The change is written as the watching page, by reflex and with no model call. See [decision 0071](../decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md). |
| `each` | Wraps a whole watch entry of a space, which every page within the space has as if it carried the entry itself. |

## Watch relations

| Name | Meaning |
|---|---|
| `within` | Reacts to a write of any page within the watching page, at any depth and by any path, once. |
| `link` | Reacts to a write of a page whose text links to the watching page, by brackets or by a phrase the watching page is known by. |
| `refusal` | Reacts to a refused write to the watching page, by it, or within it. |

## Ask keys

| Name | Meaning |
|---|---|
| `prompt` | The question, with embeds. |
| `into` | The field that receives the answer. |
| `provider` | The provider page to try first. |
| `otherwise` | The text to write when no model answers. |
| `writes` | The space the answer may write pages into. |

## Trailer keys

| Name | Meaning |
|---|---|
| `Kind` | `write` or `refused`. |
| `Page` | The page the event concerns. |
| `Cause` | The event whose reaction this is, or the commit of another theatre a letter was taken from. |
| `Reason` | Why a write was refused. |
| `Attempt` | The refused change as compact JSON. |
| `Body-Bytes` | The size of the body a refused write tried to set. |
| `From` | The space whose rule refused the write. |
| `Model` | The provider page that answered, or `none`. |
| `Model-Name` | The model's name. |
| `Effort` | The effort a command or a `chat` provider was told, when its provider page named one and the model takes one. |
| `Tokens-In` | Tokens in the prompt, when the provider reports them. |
| `Tokens-Out` | Tokens in the answer, when the provider reports them. |
| `Cache-Read-Tokens` | Prompt tokens a `chat` provider read from its prompt cache, when it reports them. |
| `Cache-Created-Tokens` | Prompt tokens a `chat` provider wrote to its prompt cache, when it reports them. |
| `Read` | A page embedded in the prompt. |
| `Cache` | `hit` when the answer came from the cache and was not paid for again. |
| `Budget` | The asks of the budget a write set, or `none` when it removed it: the point where the count of asks starts again. |

## Kinds

| Name | Meaning |
|---|---|
| `write` | An event that changed a page. |
| `refused` | An event that records a write that was not kept. |

## Refusals

| Name | Meaning |
|---|---|
| `cycle` | Reactions nested deeper than the limit. |
| `shape` | A write would give a page a malformed reserved key. |
| `rule` | A rule was false, could not be evaluated or came from a space that is missing or loops. |
| `watch` | A watch expression failed to evaluate. |
| `model` | A named provider could not be asked or did not answer. |
| `limit` | A write bound to a space, an answer or a letter, broke a limit of that space. |

## Errors

| Name | Meaning |
|---|---|
| `BadInput` | The caller passed something that cannot be a name, a value or a page. |
| `VerifyFailed` | The vault does not verify. |
| `ModelError` | A model could not be asked or did not answer. |
| `ShapeError` | A write would give a page a malformed reserved key or field. |
| `RuleError` | A rule or expression could not be evaluated. |

## Cache modes

| Name | Meaning |
|---|---|
| `on` | Read the cache before asking and write what is paid for. |
| `off` | Neither read nor write the cache. |
| `refresh` | Ignore existing entries and write new ones. |
| `only` | Never call a provider: a miss falls to the plain sentence. |

## Provider shapes

| Name | Meaning |
|---|---|
| `chat` | A model reached through the one adapter, LiteLLM, by its name with its family first. |
| `command` | A named program that reads the prompt on standard input. |

## Provider choices

| Name | Meaning |
|---|---|
| `anthropic` | A `chat` provider of the `anthropic` family with `ANTHROPIC_API_KEY`. |
| `openai` | A `chat` provider of the `openai` family with `OPENAI_API_KEY` and `CONKY_MODEL`. |
| `claude` | The built-in command `claude` on the `PATH`. |
| `codex` | The built-in command `codex` on the `PATH`. |
| `none` | No model, so an ask writes a plain sentence. |

## Built-in commands

| Name | Meaning |
|---|---|
| `claude` | Runs `claude -p`. |
| `codex` | Runs `codex exec`. |

## Built-in efforts

A `chat` provider page takes any one plain word, sent as LiteLLM's `reasoning_effort`.

| Name | Meaning |
|---|---|
| `low` | The lightest effort `claude` accepts. |
| `medium` | The middle effort `claude` accepts. |
| `high` | A heavy effort `claude` accepts. |
| `xhigh` | A heavier effort `claude` accepts. |
| `max` | The heaviest effort `claude` accepts. |

## Environment variables

| Name | Meaning |
|---|---|
| `CONKY_PROVIDER` | Which detected model goes first, or `none`. |
| `CONKY_MODEL` | The model name for a detected `openai` choice, or an override for `anthropic`. |
| `ANTHROPIC_API_KEY` | The key for the detected `anthropic` choice. |
| `OPENAI_API_KEY` | The key for the detected `openai` choice. |
| `CONKY_SECRET_<NAME>` | The secret called `<name>` that a provider page names. |
| `CONKY_COMMAND_<NAME>` | The program and options for the command called `<name>`. |
| `CONKY_ASK_MODEL` | Set for a command provider's program: the model its page names. |
| `CONKY_ASK_EFFORT` | Set for a command provider's program: the effort its page names. |
| `CONKY_CACHE` | The cache mode, the same as `--cache-mode`. |
| `CONKY_CACHE_DIR` | The cache directory, the same as `--cache-dir`. |
| `CONKY_CACHE_MAX` | The most megabytes the cache keeps. |
| `CONKY_VERIFY_JOBS` | How many git processes `verify` runs at once to check signatures; the machine's cores by default, and 1 checks the history in one pass. |
| `NO_COLOR` | Turns styling off under `--color auto`. |
| `TERM` | Passed to a program run by `connect terminal`. |
