---
kind: reference
title: Primitives and architecture
---

# Conky: Primitive Reference and Architecture Guide

This is the complete reference for every primitive Conky exposes, how they compose, and the architectural layers they belong to. It is written for technical readers who need to understand the system in depth.

> Quick start: Get Conky running in 30 seconds with ```conky demo lemonade```. Read the [getting started guide](guide/getting-started). See [examples](examples/) for real use cases.

---

## 1 Architecture Overview

Conky has four layers, each sitting on the one before. From the stage the audience sees down to the road between theatres:

**Stage** holds what plays: characters, worlds, pages, spaces, rules, watches. This is what minds see, say and do.

**Backstage** holds how the play is set up: providers, detection, secrets, cache, marionette settings. A character names a role; Backstage says how that role is met on this machine.

**Basement** holds what runs the show unseen: the write path, the signer, refusals, connectors, the CLI.

**Router** is the one connection out: letters, peers, carriers that connect this theatre to others.

### 1.1 Design Philosophy

Conky is built on four principles that every mechanism follows:

1. **Everything is a page.** Rules, watches, providers, spaces, measures are all pages with fields. There is one format, one write path, one set of rules. A character that can write one page can write any of them.

2. **The history is the truth.** Every event, kept or refused, is a signed commit. Nothing can be edited or deleted without detection. The history is a Git repository that can be cloned, verified and audited anywhere.

3. **Reflexes are free.** Watches with ```set``` evaluate CEL expressions and write. No model call. The runtime is the body - it handles what follows from state by reflex. The model is the mind - it handles what state alone cannot answer.

4. **Thought costs.** Using ```ask``` calls a model. Budgets on pages limit how often. Thought is metered, recorded and bounded. The runtime never calls a model by itself.

### 1.2 Architectural Paradigms

**Small primitives, composed.** Conky has a handful of primitives (pages, fields, rules, watches, spaces, budgets, embeds, providers, connectors). Everything larger - a habit, an approval workflow, a recurring pattern - is composed from these by characters writing pages. Nothing is added to the runtime.

**One format, many uses.** A character, a rule set, a data store, a provider, a space, a letter all use the same format: Markdown with YAML frontmatter. Reserved keys (within, rules, watch, budget) are what the runtime reads; everything else belongs to the page author.

**Enforcement by runtime, not instruction.** Any constraint that must never be broken is a CEL rule the runtime evaluates before every write. Never ask a model to obey a constraint. The rule is checked and enforced whether the writer is a person, a model, or a reflex.

**Cheapest layer first.** When a stimulus arrives, the cheapest layer that can handle it does. A reflex (no model cost) handles routine cases. A small model on a metered budget (a faculty) handles familiar situations. The character personal expensive provider handles novel ones. Each layer records what it did.

**The vault travels, the settings stay.** A vault is an ordinary Git repository. Clone it, bundle it, post it. It carries its history and its public keys - and no private keys, no secrets, no machine-specific settings. Those stay in the key directory and marionette.md. A vault can be verified anywhere without the author.

---

## 2 Layer 0: The Store (Git)

A vault is a Git repository. Every change is a signed commit. The history is the truth: nothing happens outside it.

``````conky init my-vault
cd my-vault
conky write stand --body ```The stand holds 50 cups.```
conky verify``````

**init** creates an empty vault: a Git repository with the correct branch name, hooks and allowed_signers file. It is the only way to start a vault.

**verify** checks: the working tree matches the latest commit (no hand edits), every Git object passes git fsck, every commit is signed by a key listed in keys/allowed_signers and the signer matches the actor name in the commit, trailers are the correct shape, and no private key material is under the vault directory.

**rebuild** restores the working tree from the committed state, discarding any stray or hand-edited files. It uses git reset --hard and removes untracked files from pages/ and keys/.

**assimilate** takes over a stopped vault from its folder alone. It reads a directory, bundle or URL, checks it, and carries on as a new actor with a new key. It is the mechanical form of the resume test.

### Keys and Signing

Every author - a person, a reacting page, a connector - has an SSH key pair. The private key stays in the key directory (default ~/.conky/keys/). The public key is recorded in keys/allowed_signers by the first commit the author makes.

The signers list only grows: a name is claimed by first use and cannot be borrowed. A commit claiming to be by maya must be signed by the same key that first used maya.

A vault moves by plain Git: git clone, git push, git bundle. On the other side, conky verify checks every seal using only the public keys in the vault. No private key is needed to read, verify or audit a vault.

---

## 3 Layer 1: Pages and History

### Page Anatomy

A page is a file in pages/ named name.md. It has three parts: frontmatter (YAML between --- fences, containing fields and reserved keys), body (Markdown text after the frontmatter, shown to models) and name (the filename without .md, used for linking and watching).

Reserved keys the runtime reads:

within: string or list of strings. Spaces this page belongs to.
rules: list of strings or mappings. CEL conditions that must be true after every write.
watch: list of mappings. Entries that define reactions to other pages.
budget: mapping with asks. How many model calls this page may make.
aka: list of strings. Phrases that count as linking to this page.

Everything else in the frontmatter is a value the page author wrote.

### Embeds

Embeds are resolved when a page is read (for display) or when a prompt is assembled (for a model call). They follow a depth limit of 3: an embed inside an embed inside an embed is the last that is followed. A loop or deeper embed is replaced by a stage direction.

| Syntax | Resolves to |
|---|---|
| ![[page]] | The body of the named page |
| ![[page#field]] | The value of that field |
| ![[space#members]] | A list of pages within the space (name + first body line, sorted, max 20) |
| ![[page#context]] | What the spaces above say, each NAME says: |
| ![[page#asks]] | How many asks are left (e.g. 3 of 5 asks left) |

A clerk page that sees the body of a ticket and its remaining budget:

```yaml```ask:
  prompt: ```![[ticket]] ![[scribe#asks]]```
  provider: helper
  into: summary``````

### The Write Path

Every write goes through this sequence in order. A failure at any step stops the write and records a refusal:

1. Check clean tree. If any file under pages/ or keys/ differs from the last commit, the write is refused.
2. Load and apply. The page is loaded as it exists and the changes are applied in memory.
3. Judge plain rules. The page own rules are evaluated. All must return true.
4. Judge space rules. The each rules of every space above the page, nearest first.
5. Sign and commit. A signed Git commit is made with trailers recording the event.
6. Run watchers. Every page that watches the written page is visited, in name order. Each whose when condition holds reacts.
7. Return. The commit id is returned to the caller.

### Refusals

A write that fails any step is refused and recorded as an empty signed commit - it changes no page, but it is in the history. The refusal has a reason:

shape: A reserved key is malformed (e.g. within is a number).
rule: A rule is false or fails to evaluate (e.g. page.cups >= 0 is false for cups: -1).
cycle: Reactions nested deeper than 12 (A fires B fires A past limit).
watch: A watch condition or value fails (e.g. when references missing field).
model: A question could not be asked (no provider, network error).
limit: Budget exceeded or write outside named space.

### Trailers

Every commit carries trailers that make the history readable without calling a model:

Kind: write or refused. Page: the page the event concerns. Cause: the commit id that triggered this reaction. Reason: why a write was refused (e.g. rule: cups may not go negative). Model: which provider answered. Model-Name: the model name. Effort: the effort a command was told. Tokens-In, Tokens-Out: token counts from the provider. Read: each page embedded in the prompt. Cache: hit when the answer came from cache. Budget: the asks of the budget a write set. From: the space whose rule refused. Attempt: the refused change as compact JSON. Body-Bytes: the size of the body a refused write tried to set.

---

## 4 Layer 2: Reflexes (Rules, Watches, Measures)

### CEL Rules

Rules are written in Common Expression Language (CEL), a sandboxed expression language designed for policy evaluation. Variables in scope:

page: map of the fields as they would be after the write.
space: map of fields handed down by spaces above, nearest winning.
size: int, byte length of the serialised page.
text: string, the body of the page.
event: map, the write being judged (kind, by, reason, id).
asks: map, asks.spent and asks.left.

Kinds of rules:

Plain rule: applies only to the page that carries it. States an invariant of that page state.
```yaml```rules:
  - page.cash >= 0``````

Each rule: written on a space, applies to every page within that space at any depth. Never applies to the space itself.
```yaml```rules:
  - each: page.amount <= space.cash - 20``````

Rule with commentary: words after // become the refusal reason, shown to the model on retry.
```yaml```rules:
  - each: ```!has(page.cups) || page.cups <= 50 // Sell 50 cups at most.`````````

Who may write: event.by names the actor. within(NAME, SPACE) asks whether a page lies within a space.
```yaml```rules:
  - each: within(event.by, ```staff```) # only staff may write here``````

Text functions in expressions: split, substring, indexOf, trim, lowerAscii, replace, join, captures, capturesAll, terms.

### Watches (Reactions)

A watch entry defines how a page reacts to another page. When the watched page changes and the when condition holds, the watcher takes action.

Keys: on (page to watch, or within/link/refusal), when (CEL condition), set (fields to write, reflex, no model), ask (question to a model instead of set), each (wraps an entry of a space: every member carries it).

Variables in watches (in addition to rule variables): other (fields of the page just written), other_text (its body), other_size (its byte length), other_name (its name).

Reaction cascade: After every write, pages are visited in name order. Each matching watch entry fires. If the reaction writes to the watcher page, that write triggers its own watchers in turn, depth first. The cascade is bounded at 12. A reaction that would leave the page unchanged is skipped.

### Handed-Down Reactions

A space can hand down a watch entry to every page within it using the each wrapper. Every page within the space carries this entry. The page own entries fire first, then handed-down entries from the nearest space outward. Only set can be handed down; ask is refused (no cross-member budget exists yet).

### Measures (Self-Watches)

A measure is a page watching itself. It records a computed value as its own event, so reading history never evaluates an expression.

```yaml```watch:
  - on: stand
    when: ```true```
    set:
      pressure: ```size / 400```
  - on: stand
    when: page.pressure >= 2
    set:
      state: need_tidy``````

Pressure is the first use case. It rises as the page grows without refusing work. Other pages watch the state field and react. Nothing yet relieves pressure, but the mechanism allows it.

---

## 5 Layer 3: Spaces and Context

A space is an ordinary page that other pages name in their within field. Being within a space means the space rules, watch entries (via each), and fields (as space in expressions) apply to you.

A page can be in several spaces at once. The first listed is the home space. Fields from all spaces merge: the nearest space wins over a farther one; among equally near spaces, the first listed wins.

Joining or leaving a space is an ordinary write to within. The write is judged by the page own rules, the rules of the spaces it will be in, AND the rules of the spaces it is leaving. A space that says nothing about leaving lets its members go.

If the vault has a page named theatre, every other page is implicitly within it, after all explicit spaces. The theatre each rules judge every write in the vault. Its fields are context at the lowest precedence. Without a theatre page, nothing is outermost.

![[page#context]] shows what the spaces above say, each NAME says:, nearest first, nearest 5 shown. Joining a space adds its body to this list; leaving removes it.

---

## 6 Layer 4: Characters (Models, Providers, Budget)

A provider is a page that describes how to reach a model. Three shapes: openai (chat completions API), anthropic (messages API), command (a program reading the prompt on stdin). A command provider can also name model and effort (low, medium, high, xhigh, max). Built-in commands: claude -p, codex exec.

A watch entry with ask puts a question to a model. Sequence: 1. Embeds resolved (Read trailers). 2. If unchanged, nothing asked (settled question rule). 3. Provider read, model called. 4. Answer written to into with digest. 5. Prompt, model and tokens recorded.

With writes, the model answer may contain pages. Each is a write by the asker into the named space. Refused once, asked again with the reason. Second refusal writes otherwise or stops.

Detection order when no provider is named: ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude on PATH, codex on PATH, then plain sentence. CONKY_PROVIDER overrides order. CONKY_PROVIDER=none means no model.

Budget: asks N. Asks counted from history. Past it: limit refusal. Writing budget refills. Space budget is per-member default, not shared pool. asks.spent and asks.left readable in expressions.

Cache: ~/.conky/cache. Keyed to provider, full prompt, event. Modes: on (read+write), off, refresh (write only), only (read only). Cache hit records Cache: hit and charges no budget.

---

## 7 Layer 5: The Edge (Connectors, CLI, Theatre)

### Terminal Connector

Runs a program in a PTY. Screen page: last 60 lines of output, control sequences stripped, field turn counts screens, field ended says why the run stopped. Hands page: keys, turn, enter.

1. Connector starts the program in a PTY.
2. When the program is quiet for --settle seconds (default 0.3), a screen is written.
3. Connector polls vault history ~20 times/second for hands changes.
4. When hands.turn == screen.turn and hands.keys has text, keys are sent.
5. Program exits, --max-steps (200) reached, or user interrupt -> ended is written.

Limitations: POSIX only. Text only (no graphics, cursor movement stripped). Polling-based. One program per connector instance.

### Post Connector

Letters between theatres. Letter is page within peer space. Outbox is small vault beside main (derived data: deletable, rebuildable). publish makes Git bundle. take clones bundle, verifies every commit against pinned key, applies each letter as write by peer, judged by receiver rules. Only local carrier built.

### Theatre and Marionette

marionette.md at vault root, outside history. Settings: name, domain, keys, cache, provider, model, command, carrier, outboxes. conky theatre prints everything with source.

### CLI Commands

init: Create empty vault. write: Write fields and body. ask: Ask a model. read: Print page with embeds. log: Print history. verify: Check tree, seals, history. rebuild: Restore working tree. theatre: Print settings. model: Which model an ask uses. cache: Show or clear. demo: Build example vault. assimilate: Take over stopped vault. connect: Run connector (terminal, post). export: Show vault in another form (obsidian, notion).

Global options: --vault (vault dir), --keys (key dir), --cache-dir, --cache-mode (on, off, refresh, only), --color (auto, always, never). Also settable via CONKY_CACHE_DIR, CONKY_CACHE, NO_COLOR.

---

## 8 Layer 6: Cross-Theatre (Router)

Letters: page within peer space, carried by send to outbox. Never taken twice (known by Cause). Fields and body only, never rules or watch. Take verifies against pinned key.

Peers: key (public key), carrier, bundle. Carriers: publish and fetch. Local writes git bundle. Radicle planned as first real remote carrier.

---

## 9 The Stimulus-Act Loop

Through all layers runs the same loop:

1. Stimulus - connector writes or you type conky write. Free.
2. Notice - watch entries fire, reflexes run. Free.
3. Think - provider asked if state cannot answer. Budgeted.
4. Act - answer written as field or page, or connector sends keys. Free.

The history records every step: stimulus, notice, thought and act are all signed commits.

---

## 10 Self-Documenting Architecture

voice.md: 40+ parametric sections. One file changes what models are told.
arch.py: markers in source. gen_architecture.py writes reference/architecture.md. No hand edits.
conky theatre: prints settings with sources. conky model: prints detection with reasons.
Argparse CLI help: every command has help.
