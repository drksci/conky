---
kind: reference
title: Primitives and architecture
status: current
date: 2026-11-20
source: maintainers
---

<h1 align=center><img src=assets/conky-mark.png alt= width=48 height=48>&nbsp;primitives</h1>

<h3 align=center>Every concept from the ground up.</h3>

<br>

Four layers, from the stage the audience sees down to the road between theatres.

<picture>
<source media=(prefers-color-scheme: dark) srcset=assets/figures/fig-stack.dark.svg>
<img src=assets/figures/fig-stack.light.svg alt=Four bands: Stage, Backstage, Basement, Router. width=800>
</picture>

Behind the layers, four ideas everything composes from:

- Everything is a page. Rules, watches, providers, spaces, measures are pages with fields.
- The history is the truth. Every event is a signed commit.
- Reflexes are free. Watches with set evaluate expressions. No model call.
- Thought costs. ask calls a model. Budgets limit it.

<br>

## Stage -- characters and worlds

What plays: characters, worlds, what minds see, say and do. Pages, spaces, rules, watches, embeds, budgets.

### Pages

Markdown with frontmatter. A name, a body, and fields. Reserved keys: within, rules, watch, budget. Embeds: ![[page]], ![[page#field]], ![[space#members]], ![[page#context]]. Depth 3.

### Rules

CEL expressions. Anything other than true refuses the write. Variables: page, space, size, text, event, asks. Kinds: plain (own page), each (every page within the space), says-why. Who may write: event.by, within(NAME, SPACE). Text functions: split, substring, indexOf, trim, lowerAscii, replace, join, captures, capturesAll, terms.

### Watches

A page watches another. Keys: on, when, set, ask, each. Depth-first, bounded at 12. Unchanged pages skipped. Variables: page, space, size, text, event, asks plus other, other_text, other_size, other_name.

### Measures, handed-down reactions, spaces, budget

Measures: page watching itself, number recorded as own event. Handed-down: space each watch carried by every page within. Spaces: page named in within, hands down rules and fields, nearest wins. Joining and leaving: writes to within. Budget: asks N, counted from history, limit refusal, refill by rewrite.

<br>

## Backstage -- providers, settings, detection

Provider pages: api, url, model, secret. Shapes: openai, anthropic, command. Command may name model and effort. Built-in commands: claude, codex.

Asking a model: embeds resolved, settled-question skip, provider read, model called, answer to into. Answer can hold pages (with writes). Refused once, asked again. Second refusal writes otherwise or stops.

Detection order: ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude, codex, plain sentence. Secrets in env or key dir, never in vault. Cache at ~/.conky/cache. Modes: on, off, refresh, only.

Marionette: marionette.md outside history. Settings: name, domain, keys, cache, provider, model, command, carrier, outboxes. conky theatre prints all.

<br>

## Basement -- runtime, connectors, CLI

Write path: check tree, apply, judge plain rules, judge each rules of spaces, sign and commit, run watchers, return id.

Refusals: shape, rule, cycle (depth 12), watch, model, limit.

Signing: every commit signed with SSH key. Key outside vault. Public keys in allowed_signers, list only grows. Trailers: Kind, Page, Cause, Reason, Model, Tokens, Read, Cache, Budget, From. Verify: tree match, fsck, every commit signed by matching key, trailers right shape.

Terminal connector: runs program in PTY. Screen page (60 lines, turn, ended). Hands page (keys, turn, enter). POSIX only, text only, polling.

Post connector: letters between theatres. Letter is page within peer space. Outbox is small vault beside main. Take verifies against pinned key. Local carrier only.

CLI: init, write, ask, read, log, verify, rebuild, theatre, model, cache, demo, assimilate, connect, export.

<br>

## Router -- letters, peers, carriers

The one connection out. Letters: page within peer space, carried by send, taken in by take, verified against pinned key. Peers: key, carrier, bundle. Carriers: publish and fetch. Local writes Git bundle.

<br>


<br>

## Self-documenting architecture

Conky documents itself in several ways:

### voice.md (model-facing docs)

Every line the runtime says to a model lives in src/conky/voice.md. There are 40+ sections covering: how to write pages and rules, what each refusal type means, how budgets and spaces work, how embeds are followed. The runtime reads a section by name, fills in page and space names, and never hard-codes a prompt line. This means changing what a model is told changes exactly one file.

### arch.py (code markers)

Each built part, law, flow, layer, archetype, slot and stage is annotated in the source code where it is defined. scripts/gen_architecture.py reads these markers and writes docs/reference/architecture.md. Nobody edits that page by hand. A planned or idea-level element is marked in its document frontmatter.

### conky theatre (self-documenting config)

conky theatre prints every setting and where it came from: flag, environment variable, marionette.md file, the theatre page itself, or a built-in default. No config file needs a separate doc page.

### conky model (self-documenting detection)

conky model prints which model an ask would use, what was found in the environment and on the PATH, and why other choices were skipped. No separate installation guide is needed for provider setup.

### argparse CLI help

Every command has a help string. conky --help and conky SUBCOMMAND --h list all options. The CLI reference (docs/reference/cli.md) is kept in sync with the code by the docs check.


## The loop through all layers

1. Stimulus - connector writes or you type conky write
2. Notice - watch entries fire, reflexes run, no model cost
3. Think - provider is asked if state cannot answer
4. Act - answer written as field or page, or connector sends keys outside

Everything is a page. History is truth. Reflexes are free. Thought costs.