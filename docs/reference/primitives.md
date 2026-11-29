---
kind: reference
title: Primitives and architecture
status: current
date: 2026-11-29
source: maintainers
---

# Primitives and architecture

Every primitive Conky exposes and how they compose, in four layers: stage, backstage, basement and router. Each section is a summary; the page it links to is the specification. The names are in the [vocabulary](vocabulary.md) and the generated inventory is the [architecture index](architecture.md).

## The stack

Four layers: Stage, Backstage, Basement, Router. Each sits on the one before. The [topology guide](../guide/topology.md) draws the same system as seven schematics.

## tl;dr

Most agent frameworks are a mind with no body. Conky is the body. Reflexes are breathing. The model is the thinking.

Everything is a page. History is truth. Reflexes are free. Thought costs.

## Stage - characters and worlds

Characters, worlds, pages, spaces, rules, watches, budgets. A page is an index card with fields and a body. Everything is a page.

Embeds bring pages in ([vault format](vault-format.md)): `![[page]]`, `![[page#field]]`, `![[space#members]]`, `![[page#context]]`. Depth 3.

Rules: CEL. Plain (own page) and each (space-wide). Says-why via //. Variables: page, space, size, text, event, asks. Who may write: event.by, within(NAME, SPACE).

Watches: on (page or within/link/refusal), when (CEL), set (reflex), ask (model) or codec (copy fields from one page to another by the bindings of a codec page), each (space-wide). Depth 12. Unchanged skipped. A space with a budget hands `ask` entries down to members that have a budget too; see [rules and reactions](rules-and-reactions.md).

Measures: page watching itself, number recorded as event. Pressure first use.

Spaces: hand down rules, watches, fields. Nearest wins. Joining/leaving judged by both. Theatre is outermost.

Budget: asks N. Limit refusal. Refill by rewrite. Per-member default.

## Backstage - providers, settings, detection

Providers, detection, secrets, cache, marionette. Role named on stage, met backstage.

Provider pages: api, url, model, effort, secret. Shapes: openai, anthropic, command. Built-in: claude, codex.

Asking: embeds resolved, settled-skip, model called, answer to into. Writes may hold pages. An answer refused for a rule or its shape is asked again once. A provider that fails for a passing reason is tried up to three times before the next ([providers](providers.md)).

Detection: ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude, codex, plain sentence.

Secrets in env or key dir, never in vault. Cache at ~/.conky/cache. Modes: on, off, refresh, only.

Marionette: marionette.md outside history. conky theatre prints all with sources.

## Basement - runtime, connectors, CLI

Write path, refusals, signing, connectors, CLI. Every change through the same gate.

Write path: check tree, apply, judge rules, sign/commit, run watchers, return id. Six refusals: shape, rule, cycle (12), watch, model, limit. Empty signed commit.

SSH signing. allowed_signers grows. Trailers include Kind, Page, Cause, Model, Effort, Read, From and Budget; the full list is in the [vocabulary](vocabulary.md).

Terminal connector: PTY. Screen page. Hands page. POSIX, text, polling, one per run.

Post connector: letters between theatres. Outbox beside main. Take verifies against pinned key. Local carrier.

CLI: init, write, ask, read, log, verify, rebuild, theatre, model, cache, demo, assimilate, connect, export ([command line](cli.md)).

## Router - letters, peers, carriers

One connection out. Only signed letters cross. Each theatre its own authority. Letters: page in peer space, send to outbox, never taken twice. Peers: key, carrier, bundle. Carriers: publish, fetch. Local writes git bundle.

## Self-documenting architecture

voice.md: 40+ parametric sections. arch.py: markers in source, generated architecture.md. conky theatre and conky model. argparse for every command.

## The loop

1. Stimulus.
2. Notice.
3. Think.
4. Act.

Everything is a page. History is truth. Reflexes are free. Thought costs.
