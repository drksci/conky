---
kind: reference
title: Primitives and architecture

# primitives

<picture>
<source media=(prefers-color-scheme: dark) srcset=assets/figures/fig-stack.dark.svg>
<img src=assets/figures/fig-stack.light.svg alt=Four bands. width=800>
</picture>

## Overview

Four layers: Stage, Backstage, Basement, Router.

## Philosophy

Small runtime. Everything is a page. Reflexes free. Thought costs.

## Paradigms

Everything is a page. History is truth. Reflexes free. Thought costs.

## Stage

### Overview
Characters, worlds, pages, spaces, rules, watches, embeds, budgets.

### Philosophy
Page is the unit of everything. One format for characters, data, rules, spaces.

### Paradigms
Pages: Markdown with frontmatter. Reserved keys: within, rules, watch, budget.
Embeds: ![[page]], ![[page#field]], ![[space#members]], ![[page#context]]. Depth 3.
Rules: CEL. Plain (own page) and each (space-wide). Variables: page, space, size, text, event, asks.
Watches: on, when, set (reflex, no model) or ask. Bounded at 12. Unchanged skipped.
Measures: page watching itself. Pressure first use.
Spaces: named in within. Hand down rules and fields. Nearest wins.
Budget: asks N. Counted from history. Limit refusal. Refill by rewrite.

## Backstage

### Overview
Providers, detection, secrets, cache, marionette.

### Philosophy
A page names a role; the machine says how the role is met. Vault travels, settings stay.

### Paradigms
Provider pages: api, url, model, secret. Shapes: openai, anthropic, command.
Asking: embeds resolved, settled skip, model called, answer to into.
Answer can hold pages (writes). Refused once, asked again.
Detection: ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude, codex, plain.
Cache: ~/.conky/cache. Modes on, off, refresh, only.
Marionette: marionette.md outside history. conky theatre prints all with sources.

## Basement

### Overview
Write path, refusals, signing, connectors, CLI.

### Philosophy
Every change through the same gate. Connectors hold no state. Empty folder, tools off.

### Paradigms
Write path: check, apply, judge, sign, commit, react, return id.
Refusals: shape, rule, cycle 12, watch, model, limit. SSH signed. Trailers record everything.
Terminal connector: PTY. Screen page. Hands page. POSIX, text, polling.
Post connector: letters, outbox, take verifies against pinned key. Local carrier.
CLI: 14 commands (init, write, ask, read, log, verify, rebuild, theatre, model, cache, demo, assimilate, connect, export).

## Router

### Overview
One connection out. Letters, peers, carriers.

### Philosophy
Nothing crosses but signed letters. Each theatre its own authority.

### Paradigms
Letters: page within peer space. Send to outbox. Take verifies against pinned key.
Peers: key, carrier, bundle. Carriers: publish and fetch. Local writes Git bundle.

## Self-documenting

### Overview
voice.md, arch.py, conky theatre, conky model, argparse.

### Philosophy
Docs beside code, checked against it. Generated pages stay in sync. Runtime narrates.

### Paradigms
voice.md: 40+ parametric sections. One file changes what models are told.
arch.py: markers in source. gen_architecture.py writes reference. No hand edits.
conky theatre and conky model: print settings with sources, detection with reasons.

## Loop

1. Stimulus. 2. Notice. 3. Think. 4. Act.

Everything is a page. History is truth. Reflexes are free. Thought costs.