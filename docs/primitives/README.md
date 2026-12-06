---
kind: index
title: Primitives, layer by layer
status: current
date: 2026-11-29
source: maintainers
---

# Primitives, layer by layer

## Overview

conky is built as six layers, each standing on the one below. At the bottom is **Git**, which stores everything. Above it sit **pages and history** (the file format and the one way to change it), **reflexes** (rules and reactions that need no model), **spaces** (pages that hand rules down to other pages), **characters** (pages that ask a model) and **the edge** (the command line, connectors and exports). A write from a person travels through all of them, and a reaction travels back up.

This page is the map. It says what the six layers are, why they are stacked this way, how one write crosses them, and where every named element of the architecture is explained. Each layer has a page of its own with the full detail:

| Layer | Page | What it explains |
|---|---|---|
| 1. Git | [git.md](git.md) | The repository as the store, signing, keys, seals, `git fsck`, clone and bundle, verify and rebuild. |
| 2. Pages and history | [history.md](history.md) | The page, reading and embeds, the write and its gate, events and trailers, refusals, the three data kinds. |
| 3. Reflexes | [reflexes.md](reflexes.md) | CEL rules, watch entries, reactions, measures, pressure, the codec reflex. |
| 4. Spaces | [spaces.md](spaces.md) | `within`, rules, context, reflexes and asks handed down, joining and leaving, the theatre. |
| 5. Characters | [characters.md](characters.md) | Asks, providers, detection, the cache, answers that are pages, budgets. |
| 6. The edge | [edge.md](edge.md) | The command line, the terminal and post connectors, presenters, exports, the theatre file, assimilation. |
| Rust core, layer 1 | [cell.md](cell.md) | The cell of the Rust rebuild: one keyed, named thing that is kept in a home, started and stopped as the same one, and says what it is to those it admits. Not one of the six layers of the reference. |
| Rust core, layer 2 | [port.md](port.md) | The port of the Rust rebuild: a cell's board of named, typed sockets, declared in its description and held at its edge, so that a stream reaches an input by name and type or is refused with the board. Not one of the six layers of the reference. |
| Rust core, layer 0 | [link.md](link.md) | The link of the Rust rebuild: bytes between endpoints named and proven by key, with a memory body and a network body. Not one of the six layers of the reference. |

<p align="center"><img src="../assets/figures/sixlayers.svg" alt="Six horizontal bands stacked from Git at the bottom to the edge at the top. Each band lists the built parts of that layer as solid boxes and the planned or idea parts as dashed boxes." width="760"></p>

Schematic: the six layers of [the architecture index](../reference/architecture.md), with each layer's built parts solid and its planned parts dashed.

> [!NOTE]
> The six layers are a way of reading the design, not a set of packages. `git.py` is layer 1. The page format and the write path are in `page.py` and `vault.py`, which also hold the space walk and the reaction loop. Rules are in `rules.py`, models in `model.py`, `answer.py` and `cache.py`, and the edge in `cli.py`, `connect.py`, `post.py`, `theatre.py`, `export.py`, `present.py`, `assimilate.py` and `demo.py`. The layer an element belongs to is the one the architecture index gives it, and where the index gives none (a law, a slot) this page assigns the nearest.

## Philosophy

The stack inherits the fifteen tenets of [the philosophy](../philosophy.md). Each layer is where some of them are held, and the layer pages restate the ones that bear on them.

**Each layer owns only what it can hold without the layers above.** Git alone can keep a signed, ordered, copyable record, so the record is Git's. A page alone can say what a character is and what it watches, so the format is a layer of its own, with no model in it. A rule alone can judge a write, so judging needs no model either. Only the characters layer calls a model, and everything below it works with the network unplugged. That is the order in which a failure costs least: lower layers fail rarely and visibly, and the layer that costs money is the one that can be switched off ([`law.fallback.always`](../reference/architecture.md#law.fallback.always)).

| Tenet ([philosophy](../philosophy.md)) | Held mainly in | By |
|---|---|---|
| [History is the truth](../philosophy.md#history-is-the-truth) | 1 Git, 2 Pages and history | A write is one signed commit; pages are the committed files. |
| [A refusal is an event](../philosophy.md#a-refusal-is-an-event) | 2 Pages and history | An empty signed commit with a `Reason`. |
| [Rules, not requests](../philosophy.md#rules-not-requests) | 3 Reflexes | CEL rules the runtime evaluates. |
| [Pressure, not walls](../philosophy.md#pressure-not-walls) | 3 Reflexes | A measure that is a page watching itself. |
| [Reflexes are free, thought costs](../philosophy.md#reflexes-are-free-thought-costs) | 3 Reflexes, 5 Characters | Reactions make no model call; an ask is the only paid step. |
| [Everything is somebody](../philosophy.md#everything-is-somebody) | 2 Pages and history, 5 Characters | An embed shows words and never who wrote them. |
| [Autonomy inside limits that hold](../philosophy.md#autonomy-inside-limits-that-hold) | 4 Spaces, 5 Characters | A character writes only inside the space it was given. |
| [Few parts, much said](../philosophy.md#few-parts-much-said) | every layer | A new word lands only if a card fails without it. |
| [Providers are pages, secrets stay out](../philosophy.md#providers-are-pages-secrets-stay-out) | 5 Characters | A provider is a page; a secret is read from beside the vault. |
| [A vault travels alone](../philosophy.md#a-vault-travels-alone) | 1 Git | Clone or bundle it anywhere and it verifies. |
| [Derived data is disposable](../philosophy.md#derived-data-is-disposable-and-costly-answers-are-paid-once) | 5 Characters, 6 The edge | The cache and exports sit beside the vault and can be deleted. |
| [It always works](../philosophy.md#it-always-works) | 5 Characters, 6 The edge | Every optional part has a fallback ending in one that needs nothing. |
| [The runtime narrates, pages speak](../philosophy.md#the-runtime-narrates-pages-speak) | 2 Pages and history, 5 Characters | Refusal reasons and model lines live in `voice.md`. |
| [No debt](../philosophy.md#no-debt) | every layer | Replace, never alias. |
| [Evidence, not scripts](../philosophy.md#evidence-not-scripts) | every layer | Each law has a test that fails without it. |

## Paradigms

The mental models of [the paradigms page](../paradigms.md) apply to the stack as a whole. Six of them are about the stack itself.

**1. Learn bottom-up, use top-down.** To understand why something holds, start at Git and climb. To get something done, start at the edge or at a page and descend only as far as you must. A person at the command line never touches a layer below history: `conky write` goes to the gate, and the gate commits.

**2. One gate through every layer.** There is one function that changes a page, [`part.write`](../reference/architecture.md#part.write). Characters, connectors and people all call it, so every layer's rule applies to every actor ([paradigm 3](../paradigms.md#3-the-write-path-is-the-one-gate)).

**3. Hand down, notice up.** Rules, context, reflexes and asks travel inward from a space to the pages within it. Events travel outward: a write is noticed by the pages in relation to it, and a refusal is noticed by the page, the page that tried it and the spaces above ([paradigm 8](../paradigms.md#8-spaces-hand-down)).

**4. Climb only as far as the job needs.** A fact that follows from state belongs in a rule or a reflex (layer 3). A judgement that needs words belongs in an ask (layer 5). The ladder is cheapest first ([paradigm 7](../paradigms.md#7-reflex-before-thought)).

**5. In the vault or beside it.** What is true goes in the history. What is only faster or kinder goes beside it and can be deleted: the cache, exports, a connector's process, private keys, secrets. A reader of the stack always asks which of the two a thing is ([paradigm 11](../paradigms.md#11-derived-data-is-disposable)).

**6. Built, planned, idea.** Every part carries a state. A part marked planned or idea has no code, and the layer pages say so under their own headings rather than describing it as present.

| If you want to... | Go to layer | Because |
|---|---|---|
| Know who changed a page and when | 1 Git | Every change is a signed commit by a named actor. |
| Add a field, a page or a body | 2 Pages and history | The page format and the write gate are there. |
| Make something impossible | 3 Reflexes | A rule is evaluated before the write is kept. |
| Make something noticed | 3 Reflexes | A watch entry reacts, and a measure rises. |
| Give a group of pages one rule | 4 Spaces | A space hands its `each` rules down. |
| Let something be thought about | 5 Characters | An ask calls a provider and writes the answer. |
| Connect a program, a terminal or another vault | 6 The edge | A connector beside the vault writes as its own actor. |

## One write through all six layers

A person runs `conky write lemon cups=9 --as alice`. The command line (layer 6) reads the clock and calls the gate (layer 2). The gate checks names, the working tree and the shape of the page, then asks the rules of the page (layer 3) and the rules of every space above it (layer 4). If all hold, Git (layer 1) makes one signed commit. Then the pages that watch `lemon` react (layer 3), and a reaction that holds an ask calls a model (layer 5), whose answer is a new write that enters the gate again.

<p align="center"><img src="../assets/figures/journey.svg" alt="A diagram of six layered bands with a numbered path: the edge starts a write, the page gate checks it, the page's own rules and then the spaces' rules judge it, Git signs one commit, watch entries run, and an ask may produce an answer that is a new write returning to the gate." width="760"></p>

Schematic: seven stops of one write. The yellow marker travels the path; the answer of an ask is a new write that returns to step 2.

| Step | Layer | What happens | Code | Index |
|---|---|---|---|---|
| 1 | 6 The edge | The command reads the clock, once, to stamp the write, and calls the vault. | `conky.cli.main` | [`place.runtime.clock`](../reference/architecture.md#place.runtime.clock), [`stage.stimulus.person`](../reference/architecture.md#stage.stimulus.person) |
| 2 | 2 Pages and history | Names are checked, the working tree must be clean, reactions may nest no deeper than 12, the page name may not be a watch relation, and the changes are applied to the page. | `conky.vault.Vault._write` | [`place.runtime.judge`](../reference/architecture.md#place.runtime.judge), [`flow.write.accept`](../reference/architecture.md#flow.write.accept) |
| 3 | 3 Reflexes | The page's own plain rules are judged, with `size`, `event.by` and `asks` in scope. | `conky.vault.Vault._own` | [`law.rule.never`](../reference/architecture.md#law.rule.never) |
| 4 | 4 Spaces | The `each` rules of every space above the page are judged, nearest first. A write that changes `within` is also judged by the spaces it leaves. | `conky.vault.Vault._walk` | [`part.space`](../reference/architecture.md#part.space) |
| 5 | 1 Git | A first write by an actor makes its key and adds its line to `keys/allowed_signers`. One signed commit is made. | `conky.git.register`, `conky.git.commit` | [`part.key`](../reference/architecture.md#part.key), [`part.seal`](../reference/architecture.md#part.seal) |
| 6 | 3 Reflexes | Watch entries of every page that is in relation to the written page are tried, depth first. A reaction is a write by the watching page, caused by the commit. | `conky.vault.Vault._react` | [`flow.watch.react`](../reference/architecture.md#flow.watch.react) |
| 7 | 5 Characters | A watch entry with an `ask` calls a provider, or the cache, and writes the answer as a field and, when `writes` is given, as pages inside a space. | `conky.vault.Vault._ask` | [`flow.ask.model`](../reference/architecture.md#flow.ask.model), [`flow.ask.pages`](../reference/architecture.md#flow.ask.pages) |

A refusal leaves the path early. Any check in steps 2 to 4 that fails ends in an empty signed commit with `Kind: refused` and a `Reason`, and the writer is told. Nothing in steps 5 to 7 runs, because nothing changed ([`flow.write.refuse`](../reference/architecture.md#flow.write.refuse)). The refusal is itself noticed by pages that watch `on: refusal`.

## Every element, by layer

Every law, part, kind of page, slot, data kind, place, stage and flow of [the architecture index](../reference/architecture.md) is listed here under the layer that explains it, with its state and the page and heading where it is described. The index is generated from the code and is the authority for the ids and states. Lanes and checks are listed once, at the end. Where the index gives no layer (laws, slots, flows, stages), the layer is this page's assignment, and it is the layer whose page explains the element.

State is one of built, building, planned or idea, as in [the index states](../reference/architecture.md#states). A planned or idea element has no code, and its layer page says so.

### 1. Git

| Element | Id | State | Meaning | Explained in |
|---|---|---|---|---|
| Law | [`law.event.seal`](../reference/architecture.md#law.event.seal) | built | Every change is signed and says what caused it. | [git.md](git.md#every-change-is-signed-laweventseal) |
| Law | [`law.name.claimed`](../reference/architecture.md#law.name.claimed) | built | A name is claimed by first use and signs only as itself: a commit is signed by the key of the name it carries, and the signers only grow. | [git.md](git.md#a-name-is-claimed-by-first-use-lawnameclaimed) |
| Law | [`law.vault.travel`](../reference/architecture.md#law.vault.travel) | built | A vault travels alone, verifies anywhere and holds no private key. | [git.md](git.md#a-vault-that-travels-alone-lawvaulttravel) |
| Law | [`law.vault.hold`](../reference/architecture.md#law.vault.hold) | planned | A person can hold a vault and step it. | [git.md](git.md#a-held-vault-lawvaulthold) |
| Part | [`part.key`](../reference/architecture.md#part.key) | built | A signing key of one actor, kept outside the vault. | [git.md](git.md#the-signing-key-partkey) |
| Part | [`part.seal`](../reference/architecture.md#part.seal) | built | The signature on an event, made with Git's SSH signing. | [git.md](git.md#the-seal-partseal) |
| Part | [`part.core.rust`](../reference/architecture.md#part.core.rust) | planned | A core in Rust, compiled natively and to WebAssembly, passing the same golden vault. | [git.md](git.md#a-core-in-rust-partcorerust) |
| Part | [`part.key.rotate`](../reference/architecture.md#part.key.rotate) | idea | Adding, retiring and revoking a signer as recorded events, with each event judged against the signers in force when it was made. | [git.md](git.md#a-key-that-changes-hands-partkeyrotate) |
| Kind of page | [`kind.hold`](../reference/architecture.md#kind.hold) | planned | A field held on a page named hold. | [git.md](git.md#the-hold-page-kindhold) |
| Who changes what | [`place.runtime.rebuild`](../reference/architecture.md#place.runtime.rebuild) | built | Restoring the working tree from the history. | [git.md](git.md#rebuild-placeruntimerebuild) |
| Who changes what | [`place.runtime.verify`](../reference/architecture.md#place.runtime.verify) | built | Checking the history, never changing it. | [git.md](git.md#verify-placeruntimeverify) |
| Who changes what | [`place.beside.key`](../reference/architecture.md#place.beside.key) | built | Private signing keys, in the key directory. | [git.md](git.md#private-keys-beside-the-vault-placebesidekey) |
| Flow | [`flow.vault.verify`](../reference/architecture.md#flow.vault.verify) | built | Verify. | [git.md](git.md#the-flow-of-a-verify-flowvaultverify) |
| Flow | [`flow.vault.rebuild`](../reference/architecture.md#flow.vault.rebuild) | built | Rebuild. | [git.md](git.md#the-flow-of-a-rebuild-flowvaultrebuild) |
| Flow | [`flow.vault.clone`](../reference/architecture.md#flow.vault.clone) | built | Clone and leave. | [git.md](git.md#clone-and-bundle-flowvaultclone) |
| Flow | [`flow.vault.step`](../reference/architecture.md#flow.vault.step) | planned | Hold and step. | [git.md](git.md#hold-and-step-flowvaultstep) |
| Flow | [`flow.vault.link`](../reference/architecture.md#flow.vault.link) | idea | Two vaults joined. | [git.md](git.md#two-vaults-joined-flowvaultlink) |

### 2. Pages and history

| Element | Id | State | Meaning | Explained in |
|---|---|---|---|---|
| Law | [`law.data.three`](../reference/architecture.md#law.data.three) | built | Data is a document, a table or a stream, and a change of shape is a forward re-projection. | [history.md](history.md#data-is-three-kinds-lawdatathree) |
| Law | [`law.embed.anonymous`](../reference/architecture.md#law.embed.anonymous) | built | An embed shows a page's words and nothing about who wrote them. | [history.md](history.md#an-embed-shows-words-not-authors-lawembedanonymous) |
| Law | [`law.embed.followed`](../reference/architecture.md#law.embed.followed) | built | An embed in the text an embed brings in is followed to a stated depth; a loop or a deeper embed is cut and said in what is shown. | [history.md](history.md#an-embed-is-followed-lawembedfollowed) |
| Law | [`law.page.commit`](../reference/architecture.md#law.page.commit) | built | Pages are the committed files, and a stray edit is refused or discarded. | [history.md](history.md#pages-are-the-committed-files-lawpagecommit) |
| Law | [`law.refusal.record`](../reference/architecture.md#law.refusal.record) | built | A refused write is recorded as an empty commit, never dropped. | [history.md](history.md#a-refusal-is-recorded-lawrefusalrecord) |
| Law | [`law.vault.golden`](../reference/architecture.md#law.vault.golden) | built | The vault format is held stable by a golden vault that every version reads. | [history.md](history.md#the-golden-vault-lawvaultgolden) |
| Law | [`law.write.only`](../reference/architecture.md#law.write.only) | built | State changes only through a write committed to the history. | [history.md](history.md#only-a-write-changes-state-lawwriteonly) |
| Law | [`law.data.derived`](../reference/architecture.md#law.data.derived) | planned | Derived data is optional, outside the history, rebuildable and safe to delete. | [history.md](history.md#derived-data-is-optional-lawdataderived) |
| Part | [`part.embed`](../reference/architecture.md#part.embed) | built | An embed of a page, a field, a space's members or a page's context, resolved on read and in prompts. | [history.md](history.md#embeds-partembed) |
| Part | [`part.error`](../reference/architecture.md#part.error) | built | A message that says what went wrong and what to do next. | [history.md](history.md#an-error-parterror) |
| Part | [`part.event`](../reference/architecture.md#part.event) | built | A commit: one write or one refusal. | [history.md](history.md#an-event-is-a-commit-partevent) |
| Part | [`part.page`](../reference/architecture.md#part.page) | built | Markdown with frontmatter, serialised the same way every time. | [history.md](history.md#the-page-partpage) |
| Part | [`part.read`](../reference/architecture.md#part.read) | built | Return a page with its embeds resolved. | [history.md](history.md#reading-a-page-partread) |
| Part | [`part.vault`](../reference/architecture.md#part.vault) | built | A Git repository whose commits are the history. | [history.md](history.md#the-vault-partvault) |
| Part | [`part.write`](../reference/architecture.md#part.write) | built | Commit a change to a page, or commit its refusal. | [history.md](history.md#the-write-partwrite) |
| Part | [`part.write.group`](../reference/architecture.md#part.write.group) | planned | Several pages changed in one commit, with rules that see the whole group. | [history.md](history.md#several-pages-in-one-commit-partwritegroup) |
| Part | [`part.link`](../reference/architecture.md#part.link) | idea | A page name written in a page so that one page points at another. | [history.md](history.md#auto-linking-partlink) |
| Part | [`part.rename`](../reference/architecture.md#part.rename) | idea | One change that also rewrites every link and embed that points at a page. | [history.md](history.md#renaming-partrename) |
| Part | [`part.write.serial`](../reference/architecture.md#part.write.serial) | idea | Writes from several processes to one vault taken one at a time, each judged against the state the one before it left. | [history.md](history.md#writes-from-several-processes-partwriteserial) |
| Kind of page | [`kind.archive`](../reference/architecture.md#kind.archive) | idea | An archived page stays readable and drops out of attention. Whether it is a field or a space is open. | [history.md](history.md#archived-pages-kindarchive) |
| Slot | [`slot.event`](../reference/architecture.md#slot.event) | built | event kind: write, refused | [history.md](history.md#the-kinds-of-event-slotevent) |
| Slot | [`slot.refusal`](../reference/architecture.md#slot.refusal) | built | refusal: cycle, shape, rule, watch, model, limit | [history.md](history.md#the-kinds-of-refusal-slotrefusal) |
| Slot | [`slot.key`](../reference/architecture.md#slot.key) | built | reserved key: within, rules, watch | [history.md](history.md#reserved-keys-slotkey) |
| Slot | [`slot.trailer`](../reference/architecture.md#slot.trailer) | built | trailer: Kind, Page, Cause, Reason, Attempt, Body-Bytes, From, Model, Model-Name, Effort, Tokens-In, Tokens-Out, Read, Cache, Budget | [history.md](history.md#the-trailers-slottrailer) |
| Data kind | [`data.document`](../reference/architecture.md#data.document) | built | A page: Markdown with frontmatter, small, in the present tense. | [history.md](history.md#document-datadocument) |
| Data kind | [`data.file`](../reference/architecture.md#data.file) | planned | Anything kept beside a page and named by it with a content hash: an image a connector captured, a download. | [history.md](history.md#file-datafile) |
| Data kind | [`data.table`](../reference/architecture.md#data.table) | planned | Parquet parts in a folder beside a page. | [history.md](history.md#table-datatable) |
| Data kind | [`data.stream`](../reference/architecture.md#data.stream) | built | The Git history, the one stream every vault already has, read oldest first. | [history.md](history.md#the-stream-datastream) |
| Data kind | [`data.stream.beside`](../reference/architecture.md#data.stream.beside) | planned | A table that only grows, read as it grows. | [history.md](history.md#a-table-that-only-grows-datastreambeside) |
| Who changes what | [`place.page.field`](../reference/architecture.md#place.page.field) | built | Fields, body, within, rules and watch, only by a write. | [history.md](history.md#who-changes-a-page-placepagefield) |
| Who changes what | [`place.page.known`](../reference/architecture.md#place.page.known) | built | Provider fields, a connector's screen and hands, a measure's value. | [history.md](history.md#fields-set-by-something-else-placepageknown) |
| Who changes what | [`place.runtime.judge`](../reference/architecture.md#place.runtime.judge) | built | Judging rules, shape and limits before a write is kept. | [history.md](history.md#the-gate-step-by-step-placeruntimejudge) |
| Who changes what | [`place.runtime.record`](../reference/architecture.md#place.runtime.record) | built | Signing every event and recording every refusal. | [history.md](history.md#recording-placeruntimerecord) |
| Stage | [`stage.record.event`](../reference/architecture.md#stage.record.event) | built | Every stimulus and every action is an event, or a refusal. | [history.md](history.md#the-last-stage-stagerecordevent) |
| Flow | [`flow.write.accept`](../reference/architecture.md#flow.write.accept) | built | An accepted write. | [history.md](history.md#an-accepted-write-flowwriteaccept) |
| Flow | [`flow.write.refuse`](../reference/architecture.md#flow.write.refuse) | built | A refused write. | [history.md](history.md#a-refused-write-flowwriterefuse) |
| Flow | [`flow.page.read`](../reference/architecture.md#flow.page.read) | built | Reading a page and the history. | [history.md](history.md#the-flow-of-a-read-flowpageread) |
| Flow | [`flow.write.try`](../reference/architecture.md#flow.write.try) | planned | Dry run on a branch. | [history.md](history.md#dry-run-on-a-branch-flowwritetry) |
| Flow | [`flow.table.append`](../reference/architecture.md#flow.table.append) | planned | Appending to a table. | [history.md](history.md#appending-to-a-table-flowtableappend) |
| Flow | [`flow.table.watch`](../reference/architecture.md#flow.table.watch) | planned | A watch firing on a batch. | [history.md](history.md#a-watch-firing-on-a-batch-flowtablewatch) |

### 3. Reflexes

| Element | Id | State | Meaning | Explained in |
|---|---|---|---|---|
| Law | [`law.event.notice`](../reference/architecture.md#law.event.notice) | built | Every recorded event can be noticed by the pages in relation to it, and the entry says what picks it up: a reflex. | [reflexes.md](reflexes.md#relations-on-within-link-and-refusal) |
| Law | [`law.link.known`](../reference/architecture.md#law.link.known) | built | A page is known by the phrases it lists, and text that uses one counts as linking to it. | [reflexes.md](reflexes.md) |
| Law | [`law.measure.watch`](../reference/architecture.md#law.measure.watch) | built | A measure is a page watching itself, and its value is a recorded event. | [reflexes.md](reflexes.md#measures) |
| Law | [`law.pressure.notice`](../reference/architecture.md#law.pressure.notice) | built | Anything to be noticed is a pressure that triggers a reaction, not a wall. | [reflexes.md](reflexes.md#philosophy) |
| Law | [`law.reflex.free`](../reference/architecture.md#law.reflex.free) | built | Whatever follows from state is a reflex with no model call. | [reflexes.md](reflexes.md#philosophy) |
| Law | [`law.rule.bounded`](../reference/architecture.md#law.rule.bounded) | built | A rule costs no more than the items it reads, and a decided or, and, exists or all evaluates nothing more. | [reflexes.md](reflexes.md#philosophy) |
| Law | [`law.rule.never`](../reference/architecture.md#law.rule.never) | built | Anything that must never happen is a rule the runtime evaluates. | [reflexes.md](reflexes.md#philosophy) |
| Law | [`law.rule.proven`](../reference/architecture.md#law.rule.proven) | built | An each rule is tried on the pages already within when it is written, so it lands only if it can be evaluated and holds for them. | [reflexes.md](reflexes.md#plain-and-each-rules) |
| Law | [`law.rule.pure`](../reference/architecture.md#law.rule.pure) | built | Rules and measures are pure: no clock, randomness or input and output. | [reflexes.md](reflexes.md#philosophy) |
| Law | [`law.rule.says`](../reference/architecture.md#law.rule.says) | built | A rule may say what to do instead in words after //, and a refusal for it gives those words where it would have quoted the rule. | [reflexes.md](reflexes.md#the-says-why-comment) |
| Law | [`law.rule.who`](../reference/architecture.md#law.rule.who) | built | A rule sees who is acting, event.by, and can ask whether a page lies within a space. | [reflexes.md](reflexes.md#who-may-write) |
| Part | [`part.rule`](../reference/architecture.md#part.rule) | built | A CEL expression judged before a write is kept. | [reflexes.md](reflexes.md#rules) |
| Part | [`part.rule.captures`](../reference/architecture.md#part.rule.captures) | built | The groups of the first match of a pattern, else an empty list. | [reflexes.md](reflexes.md#captures) |
| Part | [`part.rule.capturesall`](../reference/architecture.md#part.rule.capturesall) | built | The first group of every match of a pattern, else an empty list. | [reflexes.md](reflexes.md#capturesall) |
| Part | [`part.rule.indexof`](../reference/architecture.md#part.rule.indexof) | built | The position of a substring from an optional start, or -1. | [reflexes.md](reflexes.md#indexof) |
| Part | [`part.rule.join`](../reference/architecture.md#part.rule.join) | built | Join a list of text with an optional separator. | [reflexes.md](reflexes.md#join) |
| Part | [`part.rule.lowerascii`](../reference/architecture.md#part.rule.lowerascii) | built | Lower-case the ASCII letters only. | [reflexes.md](reflexes.md#lowerascii) |
| Part | [`part.rule.replace`](../reference/architecture.md#part.rule.replace) | built | Replace occurrences of a substring, with an optional limit. | [reflexes.md](reflexes.md#replace) |
| Part | [`part.rule.split`](../reference/architecture.md#part.rule.split) | built | Split text on a separator, with an optional limit on the pieces. | [reflexes.md](reflexes.md#split) |
| Part | [`part.rule.substring`](../reference/architecture.md#part.rule.substring) | built | Take the characters from a start to an optional end position. | [reflexes.md](reflexes.md#substring) |
| Part | [`part.rule.trim`](../reference/architecture.md#part.rule.trim) | built | Remove leading and trailing whitespace. | [reflexes.md](reflexes.md#trim) |
| Part | [`part.rule.within`](../reference/architecture.md#part.rule.within) | built | Whether a named page lies within a space, so a space can say who may write. | [reflexes.md](reflexes.md#who-may-write) |
| Part | [`part.watch`](../reference/architecture.md#part.watch) | built | Name a page whose writes make this page react. | [reflexes.md](reflexes.md#watches) |
| Part | [`part.seal.signer`](../reference/architecture.md#part.seal.signer) | planned | Rules that can see who signed a change and how it arose. | [reflexes.md](reflexes.md#not-built) |
| Part | [`part.rule.origin`](../reference/architecture.md#part.rule.origin) | idea | Rules that can see where a page's content came from: a person, a character, a model or a connector, and what a model read. | [reflexes.md](reflexes.md#not-built) |
| Part | [`part.rule.was`](../reference/architecture.md#part.rule.was) | idea | A rule and a watch can read the fields a page had before the write being judged, as event.was. | [reflexes.md](reflexes.md#not-built) |
| Kind of page | [`kind.measure`](../reference/architecture.md#kind.measure) | built | A diary, a counter or any page with a self-watch. | [reflexes.md](reflexes.md#measures) |
| Kind of page | [`kind.codec`](../reference/architecture.md#kind.codec) | idea | A page of bindings from one tree to another, written once by thought and applied by reflex. | [reflexes.md](reflexes.md#the-codec-reflex) |
| Slot | [`slot.watch`](../reference/architecture.md#slot.watch) | built | watch key: on, when, set, ask, each, codec | [reflexes.md](reflexes.md) |
| Who changes what | [`place.runtime.react`](../reference/architecture.md#place.runtime.react) | built | Running reactions after a write, depth first, bounded at 12. | [reflexes.md](reflexes.md#the-depth-bound) |
| Stage | [`stage.stimulus.page`](../reference/architecture.md#stage.stimulus.page) | built | Every write, a reaction included, is the stimulus for the pages that watch it. | [reflexes.md](reflexes.md) |
| Stage | [`stage.notice.event`](../reference/architecture.md#stage.notice.event) | built | A watch entry reads event, the id of the change it is reacting to, so a case can mark what it met. | [reflexes.md](reflexes.md#event) |
| Stage | [`stage.notice.pressure`](../reference/architecture.md#stage.notice.pressure) | built | A second self-watch entry whose when reads the number crossing a threshold. | [reflexes.md](reflexes.md#pressure) |
| Stage | [`stage.notice.refusal`](../reference/architecture.md#stage.notice.refusal) | built | on: refusal notices a refused write: the page refused, the page that tried it and the spaces the page lies within are told. | [reflexes.md](reflexes.md) |
| Stage | [`stage.notice.relation`](../reference/architecture.md#stage.notice.relation) | built | on: within and on: link notice a write by its place or its links, not its name. | [reflexes.md](reflexes.md) |
| Stage | [`stage.notice.settled`](../reference/architecture.md#stage.notice.settled) | built | A question is settled only while its recorded answer is still in place; an overwritten answer is asked again. | [reflexes.md](reflexes.md#settled) |
| Stage | [`stage.notice.text`](../reference/architecture.md#stage.notice.text) | built | text and other_text are the bodies of the watching page and of the page just written, so a watch can read what a page says. | [reflexes.md](reflexes.md#event) |
| Stage | [`stage.notice.unchanged`](../reference/architecture.md#stage.notice.unchanged) | built | A reaction that leaves the page unchanged is not written. | [reflexes.md](reflexes.md#unchanged-writes-are-skipped) |
| Stage | [`stage.notice.watch`](../reference/architecture.md#stage.notice.watch) | built | on names the page and when must be the boolean true. | [reflexes.md](reflexes.md) |
| Stage | [`stage.act.codec`](../reference/architecture.md#stage.act.codec) | built | A codec reflex reads fields from a source page and writes them to a target page. | [reflexes.md](reflexes.md#the-codec-reflex) |
| Flow | [`flow.watch.react`](../reference/architecture.md#flow.watch.react) | built | A reaction cascade with the depth bound. | [reflexes.md](reflexes.md) |
| Flow | [`flow.watch.measure`](../reference/architecture.md#flow.watch.measure) | built | A measure and pressure. | [reflexes.md](reflexes.md) |
| Flow | [`flow.codec.revise`](../reference/architecture.md#flow.codec.revise) | idea | A codec written and revised on surprise. | [reflexes.md](reflexes.md) |

### 4. Spaces

| Element | Id | State | Meaning | Explained in |
|---|---|---|---|---|
| Law | [`law.context.down`](../reference/architecture.md#law.context.down) | built | A space hands its fields down: the nearest space wins, the first listed wins a tie, and a rule reads them as space. | [spaces.md](spaces.md#nearest-wins) |
| Law | [`law.embed.context`](../reference/architecture.md#law.embed.context) | built | A prompt that embeds a page's context is told what its spaces say, so joining a space changes what a character is told and leaving it takes. | [spaces.md](spaces.md#context-handed-down) |
| Law | [`law.embed.proven`](../reference/architecture.md#law.embed.proven) | built | A first is tried on the members already within when it is written and lands only if it gives one of those it reads a number. | [spaces.md](spaces.md) |
| Law | [`law.embed.shows`](../reference/architecture.md#law.embed.shows) | built | A space says how its members are shown, and the order is worked out on reading, never stored. | [spaces.md](spaces.md) |
| Law | [`law.reflex.down`](../reference/architecture.md#law.reflex.down) | built | A space hands down reflexes: an each watch entry of a space is carried by every page within it, after the page's own. | [spaces.md](spaces.md#reactions-handed-down) |
| Law | [`law.rule.tighten`](../reference/architecture.md#law.rule.tighten) | built | A member adds a rule and cannot remove one or leave one behind. | [spaces.md](spaces.md#philosophy) |
| Law | [`law.space.theatre`](../reference/architecture.md#law.space.theatre) | built | A vault with a page named theatre has every other page within it, last in the order of spaces, so its rules. | [spaces.md](spaces.md#the-theatre) |
| Part | [`part.space`](../reference/architecture.md#part.space) | built | A page that others lie within, handing down its rules, with leaving judged. | [spaces.md](spaces.md#within) |
| Part | [`part.space.context`](../reference/architecture.md#part.space.context) | built | A space handing down its fields, its words and its reflexes, and a page within several. | [spaces.md](spaces.md#reactions-handed-down) |
| Kind of page | [`kind.space`](../reference/architecture.md#kind.space) | built | A page others name in within, with rules. | [spaces.md](spaces.md#within) |
| Kind of page | [`kind.gatekeeper`](../reference/architecture.md#kind.gatekeeper) | planned | A page a space names to answer a request for permission. | [spaces.md](spaces.md) |
| Kind of page | [`kind.proposal`](../reference/architecture.md#kind.proposal) | planned | A page that gathers approvals, with a reaction that applies the change. | [spaces.md](spaces.md) |
| Flow | [`flow.space.move`](../reference/architecture.md#flow.space.move) | built | Joining and leaving a space. | [spaces.md](spaces.md) |
| Flow | [`flow.proposal.approve`](../reference/architecture.md#flow.proposal.approve) | planned | Approval of a proposal. | [spaces.md](spaces.md) |

### 5. Characters

| Element | Id | State | Meaning | Explained in |
|---|---|---|---|---|
| Law | [`law.answer.pages`](../reference/architecture.md#law.answer.pages) | built | An answer is pages, so a character can make notes, characters, spaces and rules. | [characters.md](characters.md#philosophy) |
| Law | [`law.fallback.always`](../reference/architecture.md#law.fallback.always) | built | Everything works with nothing configured, and rules stay strict. | [characters.md](characters.md#philosophy) |
| Law | [`law.provider.page`](../reference/architecture.md#law.provider.page) | built | A provider is a page, and a secret is never written to a vault. | [characters.md](characters.md#philosophy) |
| Law | [`law.reach.down`](../reference/architecture.md#law.reach.down) | built | A character writes only inside the space it was given, and creates nothing wider. | [characters.md](characters.md#philosophy) |
| Law | [`law.runtime.fixed`](../reference/architecture.md#law.runtime.fixed) | built | The runtime is not a page, so no character can change it. | [characters.md](characters.md#the-character-page) |
| Law | [`law.budget.held`](../reference/architecture.md#law.budget.held) | building | A page may carry a budget of asks, counted from the history, and an ask past it is not made: a limit refusal is recorded instead. | [characters.md](characters.md#the-elements-of-this-layer) |
| Law | [`law.spend.conserve`](../reference/architecture.md#law.spend.conserve) | building | What a space may spend is shared among what is inside it, so making more characters divides a budget. | [characters.md](characters.md#budgets) |
| Law | [`law.spend.meter`](../reference/architecture.md#law.spend.meter) | building | Anything that runs in the background declares a budget and is metered. | [characters.md](characters.md) |
| Part | [`part.answer.cache`](../reference/architecture.md#part.answer.cache) | built | Model answers kept outside the history, keyed to the moment. | [characters.md](characters.md#the-elements-of-this-layer) |
| Part | [`part.answer.format`](../reference/architecture.md#part.answer.format) | built | The reply cut into plain text and page blocks. | [characters.md](characters.md#the-elements-of-this-layer) |
| Part | [`part.provider.detect`](../reference/architecture.md#part.provider.detect) | built | The models the environment offers, in the order to try them. | [characters.md](characters.md#the-elements-of-this-layer) |
| Part | [`part.character.face`](../reference/architecture.md#part.character.face) | planned | A fixed phrase per page, a stable identifier and a drawn face. | [characters.md](characters.md#the-elements-of-this-layer) |
| Part | [`part.character.self`](../reference/architecture.md#part.character.self) | planned | A seed, a face, a temperament and a voice for every page. | [characters.md](characters.md#the-elements-of-this-layer) |
| Part | [`part.pattern.make`](../reference/architecture.md#part.pattern.make) | planned | Domain structures are never built in. | [characters.md](characters.md#the-elements-of-this-layer) |
| Part | [`part.character.habit`](../reference/architecture.md#part.character.habit) | idea | A kept conclusion on a page: when a guard holds, then a response, because of a source, expecting what should follow. | [characters.md](characters.md#the-elements-of-this-layer) |
| Kind of page | [`kind.character`](../reference/architecture.md#kind.character) | built | Any page with watch entries or an ask. | [characters.md](characters.md#the-elements-of-this-layer) |
| Kind of page | [`kind.provider`](../reference/architecture.md#kind.provider) | built | A page naming api, url, model, secret or command. | [characters.md](characters.md#the-elements-of-this-layer) |
| Kind of page | [`kind.mind`](../reference/architecture.md#kind.mind) | building | Doubt, curiosity, tidying and orientation, each a budgeted model page. | [characters.md](characters.md#the-elements-of-this-layer) |
| Kind of page | [`kind.goal`](../reference/architecture.md#kind.goal) | planned | What a page's activity is read against. | [characters.md](characters.md) |
| Kind of page | [`kind.pattern`](../reference/architecture.md#kind.pattern) | planned | A space made on demand from goldens, private at first and rising by use. | [characters.md](characters.md) |
| Kind of page | [`kind.taste`](../reference/architecture.md#kind.taste) | planned | How a vault looks and sounds, kept at the top space. | [characters.md](characters.md#planned-parts) |
| Kind of page | [`kind.reviewer`](../reference/architecture.md#kind.reviewer) | idea | A model page that reads a proposed change and writes a signed verdict page, which a rule counts. | [characters.md](characters.md#planned-parts) |
| Kind of page | [`kind.router`](../reference/architecture.md#kind.router) | idea | A page that orders the providers a space may use from cheapest up, with the recorded outcome that sends a question to the next. | [characters.md](characters.md#planned-parts) |
| Slot | [`slot.ask`](../reference/architecture.md#slot.ask) | built | ask key: prompt, into, provider, otherwise, writes | [characters.md](characters.md#the-elements-of-this-layer) |
| Slot | [`slot.command`](../reference/architecture.md#slot.command) | built | built-in command: claude, codex | [characters.md](characters.md#the-elements-of-this-layer) |
| Slot | [`slot.command.option`](../reference/architecture.md#slot.command.option) | built | built-in option: claude, codex | [characters.md](characters.md#the-elements-of-this-layer) |
| Slot | [`slot.probe`](../reference/architecture.md#slot.probe) | built | probe: variables, programs, address, host, rooms | [characters.md](characters.md#the-elements-of-this-layer) |
| Slot | [`slot.choice`](../reference/architecture.md#slot.choice) | built | provider choice: anthropic, openai, claude, codex, none | [characters.md](characters.md#the-elements-of-this-layer) |
| Slot | [`slot.shape`](../reference/architecture.md#slot.shape) | built | provider shape: openai, anthropic, command | [characters.md](characters.md#the-elements-of-this-layer) |
| Slot | [`slot.tries`](../reference/architecture.md#slot.tries) | built | provider tries: 3 | [characters.md](characters.md#the-elements-of-this-layer) |
| Who changes what | [`place.runtime.bind`](../reference/architecture.md#place.runtime.bind) | built | Letting an answer give the space it writes into rules and reflexes, never asks. | [characters.md](characters.md#answers-that-are-pages) |
| Who changes what | [`place.runtime.detect`](../reference/architecture.md#place.runtime.detect) | built | Choosing a model when none is named. | [characters.md](characters.md#the-elements-of-this-layer) |
| Who changes what | [`place.runtime.limit`](../reference/architecture.md#place.runtime.limit) | built | Enforcing the limits of an answer that is pages. | [characters.md](characters.md#answers-that-are-pages) |
| Who changes what | [`place.runtime.plain`](../reference/architecture.md#place.runtime.plain) | built | Writing a plain sentence when no model answers. | [characters.md](characters.md#the-elements-of-this-layer) |
| Who changes what | [`place.runtime.budget`](../reference/architecture.md#place.runtime.budget) | building | Counting a page's asks from the history and stopping the one past its budget. | [characters.md](characters.md#the-elements-of-this-layer) |
| Who changes what | [`place.beside.cache`](../reference/architecture.md#place.beside.cache) | built | Cached answers: derived data outside every vault, deletable. | [characters.md](characters.md#the-elements-of-this-layer) |
| Who changes what | [`place.beside.command`](../reference/architecture.md#place.beside.command) | built | Command lines, from the environment or the key directory, never from a page. | [characters.md](characters.md#the-elements-of-this-layer) |
| Who changes what | [`place.beside.secret`](../reference/architecture.md#place.beside.secret) | built | Secrets, by name, from the environment or the key directory. | [characters.md](characters.md#the-elements-of-this-layer) |
| Stage | [`stage.attention.drift`](../reference/architecture.md#stage.attention.drift) | idea | Activity is read against a goal page as in phase, drifting or out of phase. | [characters.md](characters.md) |
| Stage | [`stage.attention.measure`](../reference/architecture.md#stage.attention.measure) | idea | One measure mechanism could serve attention, decay and metrics. | [characters.md](characters.md) |
| Stage | [`stage.attention.mind`](../reference/architecture.md#stage.attention.mind) | idea | Four budgeted pages: doubt reviews what was done, curiosity notices something nearby worth a look, tidying relieves crowded or stale pages. | [characters.md](characters.md) |
| Stage | [`stage.attention.stale`](../reference/architecture.md#stage.attention.stale) | idea | A page can carry a measure of how long it has gone untouched. | [characters.md](characters.md) |
| Stage | [`stage.attention.strip`](../reference/architecture.md#stage.attention.strip) | idea | Plain-language notices for people, derived from Read, Cause and From trailers. | [characters.md](characters.md) |
| Stage | [`stage.think.ask`](../reference/architecture.md#stage.think.ask) | built | A prompt whose embeds are resolved and recorded as Read. | [characters.md](characters.md#the-elements-of-this-layer) |
| Stage | [`stage.think.provider`](../reference/architecture.md#stage.think.provider) | built | A named page first, then detection, then a plain sentence. | [characters.md](characters.md#the-elements-of-this-layer) |
| Stage | [`stage.think.retry`](../reference/architecture.md#stage.think.retry) | built | An answer refused for a rule or its shape is asked again once, with the reason; a second refusal writes the entry's otherwise text or stops. | [characters.md](characters.md#the-elements-of-this-layer) |
| Stage | [`stage.think.budget`](../reference/architecture.md#stage.think.budget) | building | A page's asks are counted from the history, and an ask past its budget is refused for limit before any model is called. | [characters.md](characters.md#the-elements-of-this-layer) |
| Stage | [`stage.think.context`](../reference/architecture.md#stage.think.context) | idea | Context richer than the embeds of one prompt, and a model's answer marked as an unchecked claim, are open questions. | [characters.md](characters.md#the-elements-of-this-layer) |
| Stage | [`stage.act.field`](../reference/architecture.md#stage.act.field) | built | The answer is written to into by the asking page. | [characters.md](characters.md#answers-that-are-pages) |
| Stage | [`stage.act.page`](../reference/architecture.md#stage.act.page) | built | Each page is a write by the asker inside the named space. | [characters.md](characters.md#the-elements-of-this-layer) |
| Flow | [`flow.ask.model`](../reference/architecture.md#flow.ask.model) | built | Asking a model. | [characters.md](characters.md#the-elements-of-this-layer) |
| Flow | [`flow.ask.pages`](../reference/architecture.md#flow.ask.pages) | built | An answer that is pages. | [characters.md](characters.md#the-elements-of-this-layer) |
| Flow | [`flow.spend.conserve`](../reference/architecture.md#flow.spend.conserve) | building | Spending conserved down a space. | [characters.md](characters.md) |
| Flow | [`flow.pattern.rise`](../reference/architecture.md#flow.pattern.rise) | planned | A pattern rising by use. | [characters.md](characters.md) |

### 6. The edge

| Element | Id | State | Meaning | Explained in |
|---|---|---|---|---|
| Law | [`law.post.pinned`](../reference/architecture.md#law.post.pinned) | built | Nothing unverified is attributed to a peer: every commit of a bundle is signed by the one key pinned on the peer page. | [edge.md](edge.md#philosophy) |
| Part | [`part.cli.command`](../reference/architecture.md#part.cli.command) | built | init write ask model read log verify rebuild connect demo assimilate cache export. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.cli.demo`](../reference/architecture.md#part.cli.demo) | built | A narrated example vault built with the real write path. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.cli.present`](../reference/architecture.md#part.cli.present) | built | One result, two presenters: plain for scripts, styled for people. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.connect.post`](../reference/architecture.md#part.connect.post) | built | The post connector: a letter crosses between two theatres, taken in as a write. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.connect.terminal`](../reference/architecture.md#part.connect.terminal) | built | The terminal connector, eyes and hands on a program. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.export.notion`](../reference/architecture.md#part.export.notion) | built | The committed pages as Markdown notes for Notion's import, as a folder and a zip. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.export.obsidian`](../reference/architecture.md#part.export.obsidian) | built | The committed pages as an Obsidian folder of notes, two JSON Canvas files and who.md. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.theatre`](../reference/architecture.md#part.theatre) | built | A vault and the settings true only on this machine, from marionette.md. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.vault.assimilate`](../reference/architecture.md#part.vault.assimilate) | built | Take over a stopped vault from its folder alone. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.connect.protocol`](../reference/architecture.md#part.connect.protocol) | planned | Connectors for the protocols people already use, each a door and not a room. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.screen`](../reference/architecture.md#part.screen) | planned | A screen derived from the pages as A2UI messages, drawn by a renderer. | [edge.md](edge.md#planned-parts) |
| Part | [`part.screen.page`](../reference/architecture.md#part.screen.page) | planned | One static page that renders the messages, with no server. | [edge.md](edge.md#planned-parts) |
| Part | [`part.screen.update`](../reference/architecture.md#part.screen.update) | planned | The screen updated as the history grows. | [edge.md](edge.md#planned-parts) |
| Part | [`part.test.bench`](../reference/architecture.md#part.test.bench) | planned | Scenarios, adapters and raw traces, with the trail trial first. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.test.resume`](../reference/architecture.md#part.test.resume) | planned | The model-backed resume test: a fresh model-driven consumer handed only a stopped vault. | [edge.md](edge.md#planned-parts) |
| Part | [`part.test.trial`](../reference/architecture.md#part.test.trial) | planned | The exploratory trail trial: a party plays a text Oregon Trail through the terminal connector. | [edge.md](edge.md#planned-parts) |
| Part | [`part.docs.pages`](../reference/architecture.md#part.docs.pages) | idea | Each entry of the architecture index written as a page in a vault of the project's own, by a script outside the runtime. | [edge.md](edge.md#planned-parts) |
| Part | [`part.history.said`](../reference/architecture.md#part.history.said) | idea | What is happening and not yet recorded is said as a line in a file beside the vault by whoever watches. | [edge.md](edge.md#the-elements-of-this-layer) |
| Part | [`part.screen.desktop`](../reference/architecture.md#part.screen.desktop) | idea | A desktop drawn from what one character read, said and did, live from the history and the lines said beside it, or replayed from them. | [edge.md](edge.md#planned-parts) |
| Part | [`part.screen.live`](../reference/architecture.md#part.screen.live) | idea | A model's answer shown to a person while it arrives, as derived data, with only the finished answer written. | [edge.md](edge.md#planned-parts) |
| Kind of page | [`kind.hands`](../reference/architecture.md#kind.hands) | built | keys, turn and enter: what to type. | [edge.md](edge.md#the-elements-of-this-layer) |
| Kind of page | [`kind.screen`](../reference/architecture.md#kind.screen) | built | What a program shows, with turn and ended. | [edge.md](edge.md#the-elements-of-this-layer) |
| Kind of page | [`kind.clock`](../reference/architecture.md#kind.clock) | planned | A page written as time passes, watched by anything that depends on time. | [edge.md](edge.md#planned-parts) |
| Kind of page | [`kind.layout`](../reference/architecture.md#kind.layout) | planned | How the screen is composed, asked for once. | [edge.md](edge.md#planned-parts) |
| Kind of page | [`kind.shelf`](../reference/architecture.md#kind.shelf) | planned | A space of tool pages or of patterns. | [edge.md](edge.md#planned-parts) |
| Kind of page | [`kind.tool`](../reference/architecture.md#kind.tool) | planned | One page per tool of a tool server. A call is a write to it. | [edge.md](edge.md#planned-parts) |
| Kind of page | [`kind.feed`](../reference/architecture.md#kind.feed) | idea | A page for each outside source a vault follows, read on the clock by a connector that writes each new item as a page. | [edge.md](edge.md#planned-parts) |
| Slot | [`slot.carrier`](../reference/architecture.md#slot.carrier) | built | carrier: Carrier | [edge.md](edge.md#the-elements-of-this-layer) |
| Slot | [`slot.connector`](../reference/architecture.md#slot.connector) | built | connector kind: terminal | [edge.md](edge.md#the-elements-of-this-layer) |
| Data kind | [`data.engine`](../reference/architecture.md#data.engine) | idea | A query engine such as DuckDB is an optional reader beside the vault, reached like any tool. | [edge.md](edge.md) |
| Who changes what | [`place.runtime.clock`](../reference/architecture.md#place.runtime.clock) | built | Reading the clock, in this one place, to stamp each write. | [edge.md](edge.md#the-elements-of-this-layer) |
| Who changes what | [`place.beside.connector`](../reference/architecture.md#place.beside.connector) | built | Connectors: processes that hold no state and write as their own actor. | [edge.md](edge.md#the-terminal-connector) |
| Who changes what | [`place.beside.post`](../reference/architecture.md#place.beside.post) | built | A peer page, which pins the key of another theatre and is the space its letters land in. | [edge.md](edge.md#the-elements-of-this-layer) |
| Who changes what | [`place.beside.send`](../reference/architecture.md#place.beside.send) | built | An outbox filled from the pages written within a peer's space: the out-tray. | [edge.md](edge.md#the-elements-of-this-layer) |
| Stage | [`stage.stimulus.connector`](../reference/architecture.md#stage.stimulus.connector) | built | The terminal connector writes the screen page. | [edge.md](edge.md#the-terminal-connector) |
| Stage | [`stage.stimulus.person`](../reference/architecture.md#stage.stimulus.person) | built | conky write and conky ask. | [edge.md](edge.md#the-elements-of-this-layer) |
| Stage | [`stage.stimulus.clock`](../reference/architecture.md#stage.stimulus.clock) | planned | A write to a clock page. | [edge.md](edge.md#planned-parts) |
| Stage | [`stage.stimulus.prompt`](../reference/architecture.md#stage.stimulus.prompt) | planned | A request typed at the screen becomes an ordinary write. | [edge.md](edge.md) |
| Stage | [`stage.act.hands`](../reference/architecture.md#stage.act.hands) | built | The connector types what a hands page says. | [edge.md](edge.md#the-terminal-connector) |
| Stage | [`stage.act.tool`](../reference/architecture.md#stage.act.tool) | planned | A write to a tool page that a connector performs. | [edge.md](edge.md) |
| Flow | [`flow.connect.sense`](../reference/architecture.md#flow.connect.sense) | built | Perception in through the terminal connector. | [edge.md](edge.md#the-elements-of-this-layer) |
| Flow | [`flow.connect.act`](../reference/architecture.md#flow.connect.act) | built | Action out through the hands page. | [edge.md](edge.md#the-elements-of-this-layer) |
| Flow | [`flow.vault.assimilate`](../reference/architecture.md#flow.vault.assimilate) | built | Assimilate, a stranger resumes a stopped vault. | [edge.md](edge.md#the-elements-of-this-layer) |
| Flow | [`flow.clock.tick`](../reference/architecture.md#flow.clock.tick) | planned | A clock tick. | [edge.md](edge.md) |
| Flow | [`flow.tool.call`](../reference/architecture.md#flow.tool.call) | planned | A tool call through a connector space. | [edge.md](edge.md) |
| Flow | [`flow.screen.prompt`](../reference/architecture.md#flow.screen.prompt) | planned | The screen for people and a prompt coming back. | [edge.md](edge.md) |
| Flow | [`flow.engine.query`](../reference/architecture.md#flow.engine.query) | planned | A query through an engine. | [edge.md](edge.md) |

### Across the layers

| Element | Id | State | Meaning | Explained in |
|---|---|---|---|---|
| Law | [`law.debt.none`](../reference/architecture.md#law.debt.none) | built | No fix-later notes, shims or dead code. | [architecture](../reference/architecture.md#law.debt.none) |
| Law | [`law.docs.check`](../reference/architecture.md#law.docs.check) | built | Ideas climb rungs, and the documents, links and this index are checked. | [architecture](../reference/architecture.md#law.docs.check) |
| Law | [`law.output.out`](../reference/architecture.md#law.output.out) | built | Runtime output never enters the repository, except the golden vault. | [architecture](../reference/architecture.md#law.output.out) |
| Law | [`law.scope.out`](../reference/architecture.md#law.scope.out) | built | No batching to hide, no second authority, no hidden state, no control by instruction. | [architecture](../reference/architecture.md#law.scope.out) |
| Law | [`law.word.exist`](../reference/architecture.md#law.word.exist) | built | The vocabulary is what exists, checked against the code both ways. | [architecture](../reference/architecture.md#law.word.exist) |


## Where to go next

| You want | Read |
|---|---|
| The reasons behind every layer | [Philosophy](../philosophy.md) |
| The mental models | [Paradigms](../paradigms.md) |
| The exact formats | [Vault format](../reference/vault.md), [rules and reactions](../reference/rules.md), [providers](../reference/providers.md), [connectors](../reference/connectors.md), [CLI](../reference/cli.md) |
| Every name the runtime exposes | [Vocabulary](../reference/vocabulary.md) |
| The inventory the tables above come from | [Architecture index](../reference/architecture.md) |
| The decisions behind the design | [Decisions](../decisions/README.md) |
| Worked examples | [Examples](../examples/README.md) |
