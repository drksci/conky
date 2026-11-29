---
kind: primitive
title: "Layer 2: Pages and history"
status: current
date: 2026-11-29
source: maintainers
---

# Layer 2: Pages and history

## Overview

This layer defines what a vault holds and the one way to change it. What a vault holds is **pages**: Markdown files with a block of YAML at the top. The one way to change it is a **write**, which passes a gate, and either becomes one signed commit or is recorded as an empty signed commit that says why it was turned away. Every commit is an **event**. Reading the history gives the story of the vault, oldest first.

A page looks like this, and so does everything else in conky: a character, a rule book, a provider, a counter.

```markdown
---
within: market
stock: 4
---
Fresh bread.
```

The part between the `---` lines is the page's fields. The rest is its body. Three field names (`within`, `rules`, `watch`) have meaning to the runtime and the rest belong to the page. That file is `pages/stall.md`, and the commit that last changed it is its history.

<p align="center"><img src="../assets/figures/writegate.svg" alt="A vertical list of nine checks a write passes in order: name and actor, clean tree, depth, relation name, bound write, shape, provider and shows, each-watch ask, rules. Every check has a coral dotted line to a box labelled refused, an empty signed commit. A yellow dot travels past the checks to a green box: a signed write commit with the page file kept." width="760"></p>

Schematic: the write gate. A write that passes every check becomes a signed commit; a write that fails one becomes an empty signed commit with a reason.

```bash
conky --vault vault write lemon cups=3 --as alice     # kept
conky --vault vault write lemon cups=9 --as alice     # refused by a rule of den
conky --vault vault log
```

```text
written (commit 3f505aa)
refused (commit 74de410): rule: Sell 5 cups at most. (from den)
3f505aa 2026-11-29T04:32:03Z alice write lemon
74de410 2026-11-29T04:32:04Z alice refused lemon rule: Sell 5 cups at most. (from den) from den
```

This layer stands on [Git](git.md), which makes the commits. It is the layer that [reflexes](reflexes.md) and [spaces](spaces.md) hook into: their rules and reactions run inside the gate described here.

## Philosophy

This layer holds the first two tenets of [the philosophy](../philosophy.md), as the stack page [assigns them](README.md#philosophy).

**[History is the truth](../philosophy.md#history-is-the-truth).** State changes only through a write that is committed. The page file is a view of the history, and the working tree is checked against it: a stray edit is refused by the next write or discarded by `conky rebuild`.

**[A refusal is an event](../philosophy.md#a-refusal-is-an-event).** A write that is turned away is not dropped and not logged somewhere else. It is an empty signed commit in the same history, with its reason. That makes a No something other pages can notice, count and answer.

Three more tenets shape the details:

- **Everything is somebody.** An embed shows the words of a page and never who wrote them, so a model reading a prompt cannot tell a page written by a person from one written by a model.
- **Few parts, much said.** One file format holds every kind of thing. A reserved key is added only when a page cannot say it with ordinary fields.
- **The runtime narrates, pages speak.** The runtime's lines to a model are in one file, `voice.md`. The refusal reasons that a person reads are partly there and partly written in code; the tables below give each as it is.

## Paradigms

These are the habits that make this layer easy. The first two come from the root [paradigms](../paradigms.md#2-history-is-the-truth).

**The folder is a view of the log.** Never edit `pages/`. If you want a page to change, write it. If the folder looks wrong, `conky rebuild` makes it match the log again.

**Write, then read the verdict.** A write returns a result: `ok`, the commit id, and a reason when it was refused. A refusal is information. Fix the reason and write again.

**Fields are cheap, names are claimed.** Any field name that is not reserved is yours. Page names are shared across the vault and a few are taken by the runtime.

**Say it once, in the page.** Put what you want to be true in the page itself, as a field or a rule, not in a program that sits beside it. The page then travels with the vault.

**Embed instead of copy.** To show one page's value in another, embed it with `![[page#field]]`. The stored file keeps the embed text and the reader gets the current value.

**Keep the history cheap to read.** Each write is a commit. Prefer small pages and few, meaningful writes: one signed commit per write limits throughput to the order of tens a second.

## The vault in code

### The vault (`part.vault`)

[`part.vault`](../reference/architecture.md#part.vault) is a Git repository whose commits are the history. Code: `conky.vault.Vault`. Opening one (`Vault(path, keys_dir=None, cache=None)`) checks that Git and `ssh-keygen` are present, that the folder has a `.git` entry, and sets three paths: `pages/` for the pages, `keys/allowed_signers` for the public keys, and the key directory for private keys. `Vault.init(path)` creates one and refuses an existing one with `PATH is already a vault`.

| Method | What it does | Layer-2 part |
|---|---|---|
| `Vault.write(page, set, body, actor=, at=, cause=, bound=)` | The gate. Returns a `Result`. | [`part.write`](#the-write-partwrite) |
| `Vault.read(page)` | The page with embeds resolved. | [`part.read`](#reading-a-page-partread) |
| `Vault.log()` | One line per commit, oldest first. | [`data.stream`](#the-stream-datastream) |
| `Vault.verify()` | Checks tree, objects and seals. | [verify](git.md#verify-placeruntimeverify) |
| `Vault.rebuild()` | Restores the tree from the history. | [rebuild](git.md#rebuild-placeruntimerebuild) |
| `Vault.ask(...)` | One question to a model, written as a write. | [characters](characters.md) |

`Result` has `ok`, `id` (the commit), `reason` (when refused), `plain` (a plain sentence was written because no model answered) and `pages` (the pages an answer wrote).

### The layout on disk

```text
vault/
  .git/                    the repository, on main
  pages/<name>.md          every page, tracked
  keys/allowed_signers     the public keys, tracked
```

Nothing else is tracked. The exact grammar of each file is in [the vault format](../reference/vault.md).

## The page

### The page (`part.page`)

[`part.page`](../reference/architecture.md#part.page) is Markdown with frontmatter, serialised the same way every time. Code: `conky.page.Page`, `parse`, `serialize`, `apply`.

A page is a `---` line, YAML, a `---` line, then the body. Both parts are optional: the smallest page is `---\n---\n`.

```markdown
---
within: market
stock: 4
---
Fresh bread.
```

What `Page` holds in memory:

| Attribute | From | Meaning |
|---|---|---|
| `within` | key `within` | The space or spaces the page is in: a name, a list of names, or none. |
| `rules` | key `rules` | A list of conditions that must hold ([reflexes](reflexes.md)). |
| `watch` | key `watch` | A list of watch entries ([reflexes](reflexes.md)). |
| `fields` | every other key | The page's own data. |
| `body` | the text after the second `---` | Markdown. Embeds in it are resolved on read, not stored. |

**Serialisation.** A page is written in a normal form, so that the same data always gives the same bytes and a write that changes nothing changes no file. The order is: `within`, then `rules`, then `watch` (each entry's keys in the order `on`, `when`, `set`, `ask`, `codec`, with the keys of a `set` or `ask` sorted), then every other field sorted by name, then the body. The YAML is in block style with no line wrapping and Unicode kept. A non-empty body that does not end in a newline gets one.

```bash
conky --vault vault write x --as alice nested='{"b":[1,2]}' tags='[b, a]' z=true a=1 d='"2026-11-20"' on=yes f=1.50
cat vault/pages/x.md
```

```text
---
a: 1
d: '2026-11-20'
f: 1.5
nested:
  b:
  - 1
  - 2
on: yes
tags:
- b
- a
z: true
---
```

Three things in that output are worth knowing:

- Fields come out sorted (`a`, `d`, `f`, `nested`...). Lists keep their order and nested mappings keep the order given.
- The YAML is read with **YAML 1.2 booleans**: only `true` and `false` are booleans. `on: yes` stays the text `yes`, which is why the watch key `on` is safe in frontmatter.
- A date such as `2026-11-20` unquoted would be a YAML date, which is not JSON, and the write is an error. Quote it to store it as text.

**Field values** are plain JSON data: text, numbers, `true`, `false`, `null`, lists and mappings. A value that is not JSON is refused before the gate: `values must be plain JSON data: Object of type date is not JSON serializable`.

| Type | Example | Note |
|---|---|---|
| Text | `title: Fresh bread` | Quote it when YAML would read it as another type. |
| Whole number | `stock: 4` | In a `shows.first` expression a whole number and a number with a fraction do not mix: use `double()` or `int()`. |
| Number with a fraction | `f: 1.5` | |
| Truth | `held: true` | Only `true` and `false`. |
| Nothing | `n: null` | `field=` with an empty value is `null`. |
| List | `tags: [b, a]` | Order is kept. |
| Mapping | `budget: {asks: 5}` | |

What can go wrong when reading a file that was not written by conky:

| Problem | Error |
|---|---|
| The file does not start with `---` | `page does not start with frontmatter` (and, for a page someone gave as text: `start it with a --- line and close the frontmatter with another`) |
| The frontmatter is not closed | `frontmatter is not closed` |
| The YAML is invalid | `the frontmatter is not valid YAML (REASON): correct it` |
| The frontmatter is not a mapping with text keys | `the frontmatter must be keys with values, each key text` |
| A value is not plain data | `values must be plain data: ...` |

Decision: the format is held stable by [`law.vault.golden`](#the-golden-vault-lawvaultgolden).

### Page names and forbidden names

A name is 1 to 64 characters: lowercase letters, digits, `-` and `_`, starting with a letter or a digit (`^[a-z0-9][a-z0-9_-]{0,63}$`). The same rule applies to actor names. A bad name is an error, not a refusal, because nothing was attempted yet:

```text
error: invalid name 'Bad Name': use lowercase letters, digits, '-' and '_'
```

Beyond the grammar, some names are taken:

| Name | Taken as | What happens |
|---|---|---|
| `within`, `link`, `refusal` | The three watch relations (`on: within`, `on: link`, `on: refusal`) | A write to a page of that name is refused for shape: `shape: within names a watch relation: use another page name`. |
| `theatre` | The outermost space | Allowed, with two limits: it may not have `within` (`shape: The theatre is the outermost space, so the page named theatre lies within nothing. Leave within out of it.`) and its `name` field must be a page name. See [spaces](spaces.md). |

The code holds the three in one constant, `conky.page.RELATIONS`, and refuses them in the gate (`if page in RELATIONS`). The page that refuses them is `Vault._write`, not `page.py`. Older notes list only `within` and `link`; the code and the examples under `tests/invalid/` (`a-page-named-refusal.yaml`) add `refusal`.

Field names are free except for:

| Field name | Taken by | Refusal |
|---|---|---|
| `members` | The embed `![[space#members]]` | `shape: The name members is taken: it lists the pages within a space. Another name is needed.` |
| `context` | The embed `![[page#context]]` | `shape: The name context is taken: it shows what the spaces above a page say. Another name is needed.` |
| `kind` | Only the value `codec` is allowed, or none | `shape: kind must be 'codec' or absent` |
| `bindings` | A codec's list of from/to maps | `shape: bindings must be a list of from/to maps: each has from (a JSON Pointer) and to (a field name)` |

### Reserved keys (`slot.key`)

[`slot.key`](../reference/architecture.md#slot.key) is the set of keys of a page's frontmatter that the runtime reads. The three structural ones are the constant `conky.page.RESERVED`:

| Key | Holds | Checked as |
|---|---|---|
| `within` | A space name, or a list of distinct space names, the first being the home | `shape` refusal if not a name or list of names, or a name is repeated |
| `rules` | A list of rules, each a condition as text or `{each: condition}` | `shape` refusal if a rule is not text, is only words after `//`, or reads a name that does not exist |
| `watch` | A list of watch entries | `shape` refusal if an entry is malformed or reads a name that does not exist |

The runtime also gives meaning to some ordinary fields. They are fields in the file and they are checked when written:

| Field | Meaning | Limits (constants) |
|---|---|---|
| `budget` | `{asks: N}`, how many times the page may ask a model | `BUDGET_KEYS = (asks)`; a whole number of zero or more |
| `shows` | `{most: N, first: EXPR}` on a space: how an embedded member list is shown | `SHOWS_KEYS = (most, first)`; `most` is 1 to `MEMBERS_CAP` (20) |
| `aka` | A list of phrases the page is known by | Each at least 2 characters; `AKA_MIN` is 2 |
| `kind: codec`, `bindings` | A codec page | See [reflexes](reflexes.md) |

The sizes that bound an embed are also in this slot: `CONTEXT_CAP` (5 spaces whose words a context shows), `MEMBERS_CAP` (20 lines of a member list) and `EMBED_DEPTH` (3).

The watch-entry keys are the constant `WATCH_KEYS = (on, when, set, ask, each, codec)` and the relations `RELATIONS = (within, link, refusal)`; the ask keys are `ASK_KEYS = (prompt, into, provider, otherwise, writes)`. They are explained in [reflexes](reflexes.md) and [characters](characters.md).

### Who changes a page (`place.page.field`)

[`place.page.field`](../reference/architecture.md#place.page.field): fields, body, `within`, `rules` and `watch` change only by a write. Code: `conky.page.apply(page, changes, body)`. It applies a mapping of changes to a page, validates each reserved key, and returns the page normalised through its own serialised form (`parse(serialize(result))`), so what the gate judges is exactly what would be stored.

A change is merged per key: a key the write leaves out stays as it was. `within`, `rules`, `watch` and `budget` set to `null` are cleared; any other field set to `null` is stored as `null`. The body is replaced only when a body is given.

### Fields set by something else (`place.page.known`)

[`place.page.known`](../reference/architecture.md#place.page.known) lists the fields that a part other than a person normally writes: a provider page's `api`, `url`, `model`, `secret`, `command` and `effort`, a connector's `screen` and `hands` pages, and the value of a measure. They are ordinary fields written by an ordinary write, by an actor that is a page or a connector. What marks them out is that the runtime reads them with meaning. Provider fields are additionally checked by `model.check_provider` in the gate (shape refusal).

## Reading

### Reading a page (`part.read`)

[`part.read`](../reference/architecture.md#part.read) returns a page with its embeds resolved. Code: `Vault.read(name)`; command: `conky read NAME`.

```bash
conky --vault vault write sign --as alice --body 'We hold ![[stall#stock]] loaves of ![[stall]]'
conky --vault vault read sign
```

```text
---
---
We hold 4 loaves of Fresh bread.
```

A missing page is an error, `no page named 'NAME'`. A missing field, an empty body or an embed of a page that does not exist gives nothing, so the read still succeeds. Reading makes no event, calls no model and evaluates no rule. The stored file keeps the embed text; only the result is resolved.

### The flow of a read (`flow.page.read`)

[`flow.page.read`](../reference/architecture.md#flow.page.read) is the flow: `conky read` loads the page, replaces each embed by the field or body it names, and prints the page. `conky log` is the same kind of read for the history: commits oldest first, one line each, with cause, model, reads and the space that refused. A read changes nothing.

### Embeds (`part.embed`)

[`part.embed`](../reference/architecture.md#part.embed) is `![[page]]`, `![[page#field]]`, `![[space#members]]` or `![[page#context]]`, resolved on read and in prompts. Code: `conky.page.resolve_text`, `resolve`, `embedded`. The pattern is `!\[\[([^\]#]+)(?:#([^\]]+))?\]\]`.

| Form | Becomes |
|---|---|
| `![[name]]` | The body of that page as stored |
| `![[name#field]]` | The value of that field. Text as it is, booleans as `true` or `false`, anything else as compact JSON with sorted keys |
| `![[space#members]]` | One line for each page within the space, directly or through other spaces, sorted by name: `name: first line of body`, or just the name when the body is empty. Cut at 20 lines (or the space's `shows.most`), then `(N more not shown)` |
| `![[page#context]]` | What the spaces above the page say: for each space with a body, a line `NAME says:` then its body. Nearest first, the theatre last. At most 5 are shown, then `(N more spaces not shown)` |
| `![[page#asks]]` | In a prompt only: `N of M asks left` when the page has a budget. Otherwise it reads a field named `asks`. In `conky read` it gives nothing |

A missing page, a missing field, an empty body and a space with no members all give nothing.

```text
$ conky --vault vault read board        # body: Members: ![[market#members]]  Context: ![[stall#context]]
Members:
stall: Fresh bread.

Context for stall:
market says:
Mind the till.
```

An embed inside text that an embed brought in is followed too, to a depth of 3. One that repeats a page and part already being resolved, or that lies deeper, is replaced by a stage direction that says so, in the runtime's voice (`voice.md`: `embed-loop`, `embed-depth`):

```text
$ conky --vault vault read a      # a -> b -> c -> d -> e
a then b then c then d then *e is not shown here: embeds are followed only 3 deep.*

$ conky --vault vault read loopa  # loopa -> loopb -> loopa
a b a *loopb is already shown above, so it is not shown again here.*
```

What was cut is not read: the page named in a cut embed does not appear in the `Read` trailers of a model answer. A loop means the same page and part appear again on the way down: `a` inside `a`, or `a#x` inside `a#x`. A different field of the same page is not a loop. For the page named `theatre`, `![[theatre#members]]` lists every other page in the vault, and a page within several spaces is listed under each of them.

**Depth.** An embed written in the page that is read, or in a prompt, is at depth 1. One written in the text it brought in is at depth 2, and so on. Depth 4 is cut.

What can go wrong:

| Situation | Result |
|---|---|
| The embed names a missing page or field | Empty text, silently |
| A loop | The second occurrence becomes the loop stage direction |
| Depth beyond 3 | The embed becomes the depth stage direction |
| A field that is a mapping | Compact JSON text, which is rarely what you want |

Decisions: [0064](../decisions/0064-an-embed-inside-an-embed-is-followed.md), [0042](../decisions/0042-a-space-shows-what-bears-first.md), [0047](../decisions/0047-a-character-is-shown-what-its-spaces-say.md).

### An embed shows words, not authors (`law.embed.anonymous`)

[`law.embed.anonymous`](../reference/architecture.md#law.embed.anonymous): an embed shows a page's words and nothing about who wrote them. `_follow` returns the field or body text and nothing else: no name, no commit, no marker for a model. A model reading a prompt therefore reads every "I" and "you" as somebody's. The test is `tests/test_laws.py::test_nothing_a_model_is_shown_says_whether_a_page_was_written_by_a_person_or_a_model`.

### An embed is followed (`law.embed.followed`)

[`law.embed.followed`](../reference/architecture.md#law.embed.followed): an embed in the text an embed brings in is followed to a stated depth. A loop or a deeper embed is cut and said in what is shown, and what was cut is not read. This is what the examples above show.

## The write

### The write (`part.write`)

[`part.write`](../reference/architecture.md#part.write) commits a change to a page, or commits its refusal. Code: `Vault.write`; command: `conky write PAGE field=value... [--body TEXT] --as ACTOR`.

```python
vault.write("lemon", {"cups": 3}, "A lemonade stand.", actor="alice", at="2026-11-29T04:32:03Z")
```

| Argument | Meaning |
|---|---|
| `page` | The page name |
| `set` | A mapping of fields to change. Reserved keys (`within`, `rules`, `watch`) and fields alike |
| `body` | A new body, or `None` to keep the body |
| `actor` | Who writes. Signs the commit |
| `at` | The instant, `YYYY-MM-DDTHH:MM:SSZ`. The command line reads the clock once to supply it |
| `cause` | The id of the commit that caused this write, for a reaction |
| `bound` | A space the write is limited to, used for answers that are pages |

On the command line each `field=value` is parsed as YAML, so `cups=3` is a number, `title="Fresh bread"` is text and `tags='[a, b]'` is a list. A value that cannot be parsed is `cannot parse value of NAME: ...`; a pair with no `=` is `expected field=value, got 'x'`.

### Only a write changes state (`law.write.only`)

[`law.write.only`](../reference/architecture.md#law.write.only): state changes only through a write committed to the history. `Vault.write` is the one function that changes a page, and everything else (a reaction, an answer, a connector, a codec) reaches it through `Vault._write`. A change that is not in the history did not happen: a page file edited by hand is not a change, it is damage. Test: `tests/test_laws.py::test_write_is_a_signed_commit_with_trailers_and_dates`.

### The gate, step by step (`place.runtime.judge`)

[`place.runtime.judge`](../reference/architecture.md#place.runtime.judge) is the judging of rules, shape and limits before a write is kept. Code: `Vault._write`. Each check, in order, with what it refuses and the exact reason's source:

| # | Check | Refusal | Exact reason (placeholders in capitals) | Source of the text |
|---|---|---|---|---|
| 0 | Names are valid, values are JSON, the tree is clean | An error, not a refusal | `invalid name ...`, `values must be plain JSON data: ...`, `the working tree has changes that were not made through conky: ...` | `page.py`, `vault.py` |
| 1 | Reactions are nested no deeper than 12 | `cycle` | `cycle: reactions nested deeper than 12` | `vault.py` |
| 2 | The page name is not `within`, `link` or `refusal` | `shape` | `shape: NAME names a watch relation: use another page name` | `vault.py` |
| 3 | A bound write may not set `budget` | `limit` | `limit: Page NAME is written by an answer into SPACE, so it cannot set a budget: leave a budget to the person who keeps the space.` | `voice.md` (`budget-bound`) |
| 4 | A bound write to the space itself may only add `rules` and `watch` | `limit` | `limit: page NAME is the space this answer writes into: an answer may add rules and watch entries to it and nothing else, so send only rules or watch lists and no body` (and three related lines) | `vault.py` |
| 5 | The change applies: each key is well formed | `shape` | The text of the failed check: for example `shape: within names ...`, `shape: A rule is a condition ...` | `voice.md` and `page.py` |
| 6 | Provider fields are well formed | `shape` | `` shape: Only a provider page of `api: command` has an effort ... `` and the other `model-shape`, `effort-shape`, `effort-levels` lines | `voice.md` via `model.py` |
| 7 | A `shows.first` gives a number for the members it reads | `shape` | `shape: The first of SPACE reads the pages within SPACE and gives none of them a number, NAME for one. ...` | `voice.md` (`shows-scores`) |
| 8 | An `each` watch entry with an `ask` needs a budget | `limit` | `limit: A space cannot hand down an ask until it has a budget to share. Give SPACE a budget, or put the ask on the page that should ask.` | `voice.md` (`each-watch-ask`) |
| 9 | A bound write stays inside its space | `limit` | `limit: page NAME is not within space SPACE: set within to it or a space inside it` and four related lines | `vault.py` and `voice.md` (`breach-several`) |
| 10 | The page's own rules, then each space's `each` rules, nearest first | `rule` | `rule: WORDS (from SPACE)` or `rule: RULE (from SPACE) is false` | `vault.py` |

When every check passes, the write is recorded (next section) and then reactions run.

The rule check in step 10 has more detail. An `each` rule is skipped for a member page that lacks a field it reads (the rule does not concern that page). A plain rule that cannot be evaluated, or an `each` rule that concerns the page and cannot be evaluated, is refused as `rule: RULE (from SPACE) failed to evaluate: WHY`. A `within` that loops back is `rule: within chain loops back to NAME`, and a `within` naming a page that does not exist is `rule: space NAME does not exist`. A write that changes `within` is also judged by the `each` rules of the spaces the page was in before, so leaving a space can be refused. All of this is the subject of [reflexes](reflexes.md) and [spaces](spaces.md); the gate is where it happens.

Test files: `tests/test_laws.py`, `tests/test_invalid.py`, `tests/invalid/*.yaml` (one example of every wrong form, each refused at the moment it is written).

### An accepted write (`flow.write.accept`)

[`flow.write.accept`](../reference/architecture.md#flow.write.accept) is the flow of a write that holds. Its nine steps, as drawn in the architecture index:

| Step | From, to | What |
|---|---|---|
| 1 | person to runtime | `write` names a page, fields and a body, as an actor |
| 2 | runtime to history | is the working tree clean |
| 3 | runtime to page | load the page as it is, and apply the changes |
| 4 | runtime to page | judge its own rules, with `size` in scope |
| 5 | runtime to space | judge the rules of each space up the chain |
| 6 | runtime to outside | a first write by an actor makes its key in the key directory |
| 7 | runtime to history | one signed commit with `Kind`, `Page` and `Cause` |
| 8 | runtime to page | run every watcher, and see the reaction cascade |
| 9 | runtime to person | written, with the commit id |

Code: `Vault.write`, `Vault._write`, `Vault._rule_reason`, `Vault._walk`, `git.register`, `Vault._record`, `Vault._react`, `cli.main`. Tests: `test_write_is_a_signed_commit_with_trailers_and_dates`, `test_first_write_registers_the_key_in_the_same_commit`.

## Events and trailers

### An event is a commit (`part.event`)

[`part.event`](../reference/architecture.md#part.event) is a commit: one write or one refusal. Code: `Vault._record`. It makes the signed commit and, when the page is given, writes the page file first. Anatomy of the two kinds:

<p align="center"><img src="../assets/figures/commitanatomy.svg" alt="Two commit cards side by side. The write card shows the subject write lemon, trailers Kind, Page and optional Cause, Budget and Read, an author, a date, a signature, and a tree that changes the page. The refused card shows subject refused lemon, trailers Kind, Page, Reason, Attempt, From and Body-Bytes, and an unchanged tree meaning an empty commit." width="760"></p>

Schematic: both kinds of event are signed the same way and live in the same history.

Every commit has:

- author and committer name `ACTOR` and email `ACTOR@conky`;
- both dates equal to the instant the caller gave;
- a signature made with the actor's key;
- a subject `KIND PAGE` (`write lemon`, `refused lemon`);
- optionally a body, between the subject and the trailers;
- trailers, the last paragraph, one `Key: value` per line.

A commit changes `keys/allowed_signers` only in an actor's first commit.

```text
$ git -C vault log -1 --format=%B
refused lemon

Kind: refused
Page: lemon
Reason: rule: Sell 5 cups at most. (from den)
Attempt: {"cups":9}
From: den
```

### The kinds of event (`slot.event`)

[`slot.event`](../reference/architecture.md#slot.event) names what an event can be. The constant is `conky.vault.KINDS = (write, refused)`.

| Kind | Subject | Changes | Meaning |
|---|---|---|---|
| `write` | `write PAGE` | `pages/PAGE.md`, and `keys/allowed_signers` on the actor's first commit | A change that held |
| `refused` | `refused PAGE` | Nothing, except `keys/allowed_signers` on the actor's first commit | A change that was turned away |

### The trailers (`slot.trailer`)

[`slot.trailer`](../reference/architecture.md#slot.trailer) is a key of a commit's trailer block. The enum is `conky.vault.Trailer`, fifteen keys:

| Trailer | On | Value |
|---|---|---|
| `Kind` | every event | `write` or `refused` |
| `Page` | every event | The page name |
| `Cause` | a reaction, a letter, an answer's pages, a retry | The full id of the commit that caused this one |
| `Reason` | a refusal | One line: the refusal kind, a colon, the text. Runs of whitespace are collapsed to single spaces |
| `Attempt` | a refusal | Compact JSON of the attempted changes, keys sorted (`{}` when the refused act was an ask, which has no field changes) |
| `Body-Bytes` | a refusal | The length in bytes of the body that was supplied, only when one was |
| `From` | a refusal by a space's rule, and a codec write | The space whose rule refused. On a write by a codec reflex, the name of the codec page |
| `Model` | a model answer | The provider page name, `detected:KIND` for a model found from the environment, or `none` when a plain sentence was written |
| `Model-Name` | a model answer | The `model` field of the provider page as sent, or the command's name; absent for `none` |
| `Effort` | a model answer | The `effort` told to a command provider, only when the page named one |
| `Tokens-In` | a model answer | Prompt tokens, only when the provider reported them |
| `Tokens-Out` | a model answer | Completion tokens, only when the provider reported them |
| `Read` | a model answer, a codec write | A page whose fields or body were embedded in the prompt (one trailer per distinct page, in order of first use). For a codec write, the source page when it differs from the target |
| `Cache` | a model answer | `hit` when the answer came from the cache; tokens are then left out |
| `Budget` | a write that sets `budget` | The `asks` of the new budget, or `none` when it was removed. The count of asks starts again at this commit |

`conky log` shows the trailers it reads as the tail of each line: the `Reason` or `cause` plus a short id, then `model`, `read`, `from`.

```text
$ conky --vault vault log
e5466d8 2026-11-29T04:32:03Z alice write den
3f505aa 2026-11-29T04:32:03Z alice write lemon
5dade83 2026-11-29T04:32:04Z alice refused within shape: within names a watch relation: use another page name
74de410 2026-11-29T04:32:04Z alice refused lemon rule: Sell 5 cups at most. (from den) from den
```

A model answer also carries the resolved prompt as the commit body, exactly as sent, so the question is in the history beside its answer:

```text
write note

Say hi

Kind: write
Page: note
Model: none
```

The secret used to reach a provider is never in a page, a trailer or a message. The vocabulary lists every trailer and error name: [vocabulary](../reference/vocabulary.md).

### Recording (`place.runtime.record`)

[`place.runtime.record`](../reference/architecture.md#place.runtime.record): signing every event and recording every refusal. Code: `Vault._record`, which registers the actor's key (adding its line to the signers file in the same commit), writes the page file if there is one, and calls `git.commit`. Nothing is recorded anywhere else: there is no side log.

### The last stage (`stage.record.event`)

[`stage.record.event`](../reference/architecture.md#stage.record.event) is the last phase of the chain of stimulus, notice, think, act and record: every stimulus and every action is an event, or a refusal. The earlier phases (a connector writing a screen, a watch noticing a change, an ask thinking, a field being written) are in the layers above; they end here, in `_record`.

## Refusals

### A refusal is recorded (`law.refusal.record`)

[`law.refusal.record`](../reference/architecture.md#law.refusal.record): a refused write is recorded as an empty commit, never dropped. Code: `Vault._refuse`. It collapses the reason to one line, takes the attempted changes as compact JSON, records the body size, and calls `_record("refused", ..., content=None)`, which stages no page. After recording, it tells the pages that watch `on: refusal`.

Why an empty commit: so that the history shows the attempt, the actor, the time and the reason, so that a rule can count refusals (a measure), and so that a character can notice that it was turned away and change what it does.

### A refused write (`flow.write.refuse`)

[`flow.write.refuse`](../reference/architecture.md#flow.write.refuse) is the flow, and it ends in the command line:

| Step | What |
|---|---|
| 1 | A write that breaks a rule arrives |
| 2 | The changes are applied; a malformed key is a shape refusal |
| 3 | The page's own rules are judged |
| 4 | Each space up the chain is judged: a rule is false, fails to evaluate, or loops |
| 5 | The reason, the attempt, the body size and, when a space refused, `From` are put together |
| 6 | An empty signed commit with `Kind: refused` and no page changed |
| 7 | No reactions run, because nothing changed. The pages that watch refusals are told |
| 8 | The command prints `refused (commit ID): REASON` to the error stream and exits 1 |

```text
$ conky --vault vault write lemon cups=9 --as alice
refused (commit 74de410): rule: Sell 5 cups at most. (from den)
$ echo $?
1
```

### The kinds of refusal (`slot.refusal`)

[`slot.refusal`](../reference/architecture.md#slot.refusal) is the word a refusal's reason starts with, saying which law refused. The enum is `conky.vault.Refusal`. Every reason is `KIND: text`.

| Kind | Refused because | Example reason |
|---|---|---|
| `shape` | A reserved key or a field is malformed | `shape: A page says how often it may ask a model with a mapping that has the key asks, as in budget: {asks: 5}. Write asks as a whole number of zero or more, and use no other key.` |
| `rule` | A rule of the page or of a space above it is false, fails, or the `within` chain is bad | `rule: Sell 5 cups at most. (from den)` |
| `cycle` | Reactions nested deeper than 12 | `cycle: reactions nested deeper than 12` |
| `watch` | A watch entry failed to evaluate when it reacted | `watch: other.nope > 1 (on w) failed: other.nope does not exist here: test for it first, as has(other.nope)` |
| `model` | No model answered, or a named provider failed | `model: no model answered, so no pages were written: to give Conky one, set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, put claude or codex on the PATH, or write a provider page and name it` |
| `limit` | A budget is spent, or a bound write went outside its space | `limit: Page desk has made all 0 asks that the budget of desk allows, so no model was asked. Write the budget of desk again to refill it.` |

Only `rule` and `shape` refusals of an answer are asked again with the reason (one retry); `limit`, `cycle` and `model` are not. See [characters](characters.md).

All the exact texts of this layer, with where each is written:

| Text | Written in | Kind |
|---|---|---|
| `reactions nested deeper than 12` | `vault.py` (`_CYCLE`) | `cycle` |
| `NAME names a watch relation: use another page name` | `vault.py` | `shape` |
| `page NAME is the space this write is bound to, so it cannot change it: use another page name` | `vault.py` | `limit` |
| `page NAME is not within space SPACE: set within to it or a space inside it` | `vault.py` | `limit` |
| `page NAME lies outside space SPACE, so this write cannot change it` | `vault.py` | `limit` |
| `page NAME names a secret or a command, which a write bound to a space may not: leave that to the person who sets up the provider` | `vault.py` | `limit` |
| `a watch entry of NAME writes into TARGET, outside space SPACE: name SPACE or a space inside it` | `vault.py` | `limit` |
| `RULE (from SPACE) failed to evaluate: WHY`, `RULE (from SPACE) is false`, `WORDS (from SPACE)` | `vault.py` | `rule` |
| `within chain loops back to NAME`, `space NAME does not exist` | `vault.py` | `rule` |
| `WHEN (on WATCHER) failed: WHY` | `vault.py` | `watch` |
| `no model from PROVIDER answered: WHY`, `no model answered, so no pages were written: ...` | `vault.py` | `model` |
| `page block NAME: WHY` | `vault.py` | `shape` |
| `field name KEY must be non-empty text`, `rules must be a list`, `watch must be a list`, `kind must be 'codec' or absent`, the `bindings` lines | `page.py` | `shape` |
| `WHEN is not a valid expression`, `X reads Y, which is not here: the names allowed are ...` | `rules.py` | `shape` |
| `within-shape`, `within-entry`, `within-repeat`, `theatre-within`, `theatre-name`, `members-name`, `context-name`, `budget-shape`, `shows-*`, `aka-shape`, `rule-shape`, `rule-words`, `watch-shape`, `each-watch-shape`, `event-field`, `model-shape`, `effort-*` | `voice.md` | `shape` |
| `budget-spent`, `budget-bound`, `each-watch-ask`, `breach-several` | `voice.md` | `limit` |

Several strings are written in code and not in `voice.md`. The refusals the runtime makes for its own mechanics (`cycle`, a bound write leaving its space, the reason a provider failed) are code strings; the lines a model or a person is told how to fix a page are in `voice.md`. The vocabulary check (`tests/test_house.py`) compares `voice.md` with the code that reads it, and does not cover the code strings.

### What is refused, and why (`tests/invalid/`)

Every form a page can declare has examples of it written wrongly under `tests/invalid/`, one YAML plan each, and `tests/test_invalid.py` writes each and asserts that it is refused with the stated kind. The whole table, with the real reason of each, is in [the vault format](../reference/vault.md#what-is-refused-and-why).

## Errors

### An error (`part.error`)

[`part.error`](../reference/architecture.md#part.error) is a message that says what went wrong and what to do next. Code: `conky.errors`. There are two exception types, and neither is a refusal.

| Exception | Raised when | Printed as |
|---|---|---|
| `BadInput` | The caller passed something that cannot be a name, a value or a page, a tool is missing, a Git command failed, a key is missing | `error: MESSAGE`, exit code 1 |
| `VerifyFailed` | The vault does not verify | `error: MESSAGE`, exit code 1 |

The line between them and a refusal is whether anything was attempted. A name that is not a name, a value that is not JSON, a vault that is not a vault and a dirty tree are all errors: no event is made. A write that reaches the gate and fails a check is a refusal: an event is made. A third source, `ModelError`, belongs to [characters](characters.md) and is printed the same way.

Every error ends in what to do, for example `` ... run `conky --vault vault rebuild` to discard them ``, `` ... create one with `conky init PATH` ``, or `... pass --keys <directory>`.

## The three data kinds

### Data is three kinds (`law.data.three`)

[`law.data.three`](../reference/architecture.md#law.data.three): data is a document, a table or a stream, and a change of shape is a forward re-projection ([decision 0010](../decisions/0010-no-debt-no-down-migrations.md)). There are no down-migrations and no migration ladder: a new shape is a new reading of the same history.

| Kind | What | State |
|---|---|---|
| [Document](#document-datadocument) | A page | built |
| [Stream](#the-stream-datastream) | The Git history | built |
| [Table](#table-datatable) | Parquet parts in a folder beside a page | planned |
| [File](#file-datafile) | A file named by a page with a content hash | planned |
| [Beside stream](#a-table-that-only-grows-datastreambeside) | A table that only grows | planned |

### Document (`data.document`)

[`data.document`](../reference/architecture.md#data.document): a page, Markdown with frontmatter, small, in the present tense. It is everything described under [the page](#the-page-partpage). Code: `conky.page.serialize`.

### The stream (`data.stream`)

[`data.stream`](../reference/architecture.md#data.stream) is the Git history, the one stream every vault already has, read oldest first. Code: `Vault.log`, which runs `git log --reverse --format=... main` and parses each commit's trailers. Reading it evaluates nothing: a measure's value is a recorded event, so history never needs an expression.

### Table (`data.table`)

[`data.table`](../reference/architecture.md#data.table) is planned: Parquet parts in a folder beside a page. A write appends a part and never rewrites one, and the page carries the columns, the row count and the hash of each part. Nothing is built, and a page that holds many rows today holds them as text, which is why high-frequency data does not belong in a vault yet ([tables](../ideas/tables.md)).

### File (`data.file`)

[`data.file`](../reference/architecture.md#data.file) is planned: anything kept beside a page and named by it with a content hash, such as an image a connector captured. Small files would be committed and travel by clone; large ones would be referenced by pointer ([decision 0003](../decisions/0003-data-beside-pages.md)).

### A table that only grows (`data.stream.beside`)

[`data.stream.beside`](../reference/architecture.md#data.stream.beside) is planned: a table that only grows, read as it grows, with a watch that fires once for each new part.

### Derived data is optional (`law.data.derived`)

[`law.data.derived`](../reference/architecture.md#law.data.derived) is planned as a law of the runtime: derived data is optional, outside the history, rebuildable and safe to delete. It is held today by review and by the one derived store that exists, the answer cache, which lives beside the vault ([characters](characters.md)). The test for any derived layer is to delete it and show that the vault still verifies and behaves the same ([decision 0017](../decisions/0017-derived-data.md)).

## Format stability

### The golden vault (`law.vault.golden`)

[`law.vault.golden`](../reference/architecture.md#law.vault.golden): the vault format is held stable by a golden vault that every version reads. `tests/golden/v1.bundle` is a Git bundle of a small vault (a space with rules, a member page, a refused write, a reaction, a measure and an embed, all at fixed instants), and `tests/golden/v1.pages.json` maps each page name to the exact text of its file. `tests/test_laws.py::test_golden_vault_still_reads` clones the bundle, verifies it and compares every page.

```json
{
  "market": "---\nrules:\n- page.stock >= 0\n- size <= 2000\nstock: 0\n---\n",
  "sign": "---\n---\nWe hold ![[stall#stock]] loaves.\n",
  "stall": "---\nwithin: market\nstock: 4\n---\nFresh bread.\n"
}
```

Do not regenerate the bundle to make a test pass. A change that breaks it is a break in the format and needs a decision first ([decision 0012](../decisions/0012-rust-core-planned.md)).

### Pages are the committed files (`law.page.commit`)

[`law.page.commit`](../reference/architecture.md#law.page.commit): pages are the committed files, and a stray edit is refused or discarded. Before every write the working tree must be clean. A hand edit or a stray file under `pages/` fails the next write and `verify` with the same message, and `conky rebuild` restores the tree. Tests: `test_hand_edited_page_fails_verify_and_blocks_writes`, `test_rebuild_discards_stray_files`.

## Planned and idea elements of this layer

None of these has code. Each is marked with its state in [the index](../reference/architecture.md).

### Several pages in one commit (`part.write.group`)

[`part.write.group`](../reference/architecture.md#part.write.group) is planned: several pages changed in one commit, with rules that see the whole group. Today one write changes one page. `git.commit` already accepts a list of paths, so the storage side is ready; what is missing is a gate that judges a group.

### Writes from several processes (`part.write.serial`)

[`part.write.serial`](../reference/architecture.md#part.write.serial) is an idea ([several writers](../ideas/writers.md)): writes from several processes to one vault taken one at a time, each judged against the state the one before it left. Today there is no lock. Two processes writing at once can both read the same state, and a write made on a stale view is not refused for being stale. A stale write would be refused, never merged.

### Auto-linking (`part.link`)

[`part.link`](../reference/architecture.md#part.link) is an idea ([auto-linking](../ideas/auto-linking.md)): the runtime links new domain terms. What exists is narrower. A body or text field that writes `[[name]]` counts as a link, and a page that lists `aka` phrases is known by them: text that uses a phrase counts as linking to it (`conky.page.links`, `Terms`; [`law.link.known`](../reference/architecture.md#law.link.known), described with the relations in [reflexes](reflexes.md#relations-on-within-link-and-refusal)). A watch with `on: link` is noticed by those links. What is not built is the runtime writing a link for you.

### Renaming (`part.rename`)

[`part.rename`](../reference/architecture.md#part.rename) is an idea ([renaming](../ideas/rename.md)): one change that also rewrites every link and embed that points at a page. There is no rename today: a page is renamed by writing a new one, and old embeds keep pointing at the old name.

### Archived pages (`kind.archive`)

[`kind.archive`](../reference/architecture.md#kind.archive) is an idea ([staleness](../ideas/staleness.md)): an archived page stays readable and drops out of attention. Whether it is a field or a space is open.

### Dry run on a branch (`flow.write.try`)

[`flow.write.try`](../reference/architecture.md#flow.write.try) is planned ([dry run](../ideas/dry-run.md)): apply a change on a throwaway branch, report which rules would refuse it and which reactions would follow, and discard the branch.

### Appending to a table (`flow.table.append`)

[`flow.table.append`](../reference/architecture.md#flow.table.append) is planned: a write appends a Parquet part beside a page and updates the page's summary.

### A watch firing on a batch (`flow.table.watch`)

[`flow.table.watch`](../reference/architecture.md#flow.table.watch) is planned: a watch fires once for each new part of a table, not for each row.

## Failure cases

| You see | Cause | What to do |
|---|---|---|
| `error: invalid name 'X'` | A page or actor name is not `a-z0-9_-` | Use lowercase letters, digits, `-` and `_` |
| `error: values must be plain JSON data` | A field value is a date or another YAML-only type | Quote it |
| `shape: X names a watch relation` | The page is called `within`, `link` or `refusal` | Pick another name |
| `shape: The name members is taken` | A field named `members` or `context` | Pick another name |
| `error: the working tree has changes...` | A hand edit | `conky rebuild` |
| `rule: ... (from SPACE)` | A rule of the page or a space is false | Read the reason, change the write |
| `limit: ...` | A budget is spent, or a write went outside its space | Refill the budget, or write inside the space |
| `cycle: reactions nested deeper than 12` | Two pages that keep reacting to each other | Make one reaction stop (`when`), or have it change nothing |
| An embed shows nothing | A missing page, field or empty body | Check the name, the field, the spelling |
| An embed shows a stage direction | A loop or more than 3 levels | Flatten the embeds |

## Where to go next

| You want | Read |
|---|---|
| The exact on-disk and commit format, as tables | [Vault format](../reference/vault.md) |
| What happens inside the gate's rule steps | [Reflexes](reflexes.md), [spaces](spaces.md) |
| What a model answer adds to a commit | [Characters](characters.md) |
| The commands | [CLI](../reference/cli.md) |
| The reasoning | [Philosophy](../philosophy.md), [decision 0002](../decisions/0002-git-is-the-store.md) |
