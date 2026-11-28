---
kind: reference
title: Primitives and architecture
---

# Primitives

The blueprint. Everything from the ground up.

## The stack

Four layers: Stage, Backstage, Basement, Router. Each sits on the one before.

## tl;dr

Most agent frameworks are a mind with no body. Conky is the body. Reflexes are breathing. The model is the thinking.

Everything is a page. History is truth. Reflexes are free. Thought costs.

## Stage - characters and worlds

Characters, worlds, pages, spaces, rules, watches, budgets. A page is an index card with fields and a body. Everything is a page.

Embeds bring pages in: `![[page]]`, `![[page#field]]`, `![[space#members]]`, `![[page#context]]`. Depth 3.

Rules: CEL. Plain (own page) and each (space-wide). Says-why via //. Variables: page, space, size, text, event, asks. Who may write: event.by, within(NAME, SPACE).

Watches: on (page or within/link/refusal), when (CEL), set (reflex) or ask (model), each (space-wide). Depth 12. Unchanged skipped.

Measures: page watching itself, number recorded as event. Pressure first use.

Spaces: hand down rules, watches, fields. Nearest wins. Joining/leaving judged by both. Theatre is outermost.

Budget: asks N. Limit refusal. Refill by rewrite. Per-member default.

## Backstage - providers, settings, detection

Providers, detection, secrets, cache, marionette. Role named on stage, met backstage.

Provider pages: api, url, model, secret. Shapes: openai, anthropic, command. Built-in: claude, codex.

Asking: embeds resolved, settled-skip, model called, answer to into. Writes may hold pages. Refused once.

Detection: ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude, codex, plain sentence.

Secrets in env or key dir, never in vault. Cache at ~/.conky/cache. Modes: on, off, refresh, only.

Marionette: marionette.md outside history. conky theatre prints all with sources.

## Basement - runtime, connectors, CLI

Write path, refusals, signing, connectors, CLI. Every change through the same gate.

Write path: check tree, apply, judge rules, sign/commit, run watchers, return id. Six refusals: shape, rule, cycle (12), watch, model, limit. Empty signed commit.

SSH signing. allowed_signers grows. Trailers: Kind, Page, Cause, Model, Read, From, Budget.

Terminal connector: PTY. Screen page. Hands page. POSIX, text, polling, one per run.

Post connector: letters between theatres. Outbox beside main. Take verifies against pinned key. Local carrier.

CLI: init, write, ask, read, log, verify, rebuild, theatre, model, cache, demo, assimilate, connect, export.

## Router - letters, peers, carriers

One connection out. Only signed letters cross. Each theatre its own authority. Letters: page in peer space, send to outbox, never taken twice. Peers: key, carrier, bundle. Carriers: publish, fetch. Local writes git bundle.

## Self-documenting

voice.md: 40+ parametric sections. arch.py: markers in source, generated architecture.md. conky theatre and conky model. argparse for every command.

## The loop

1. Stimulus. 2. Notice. 3. Think. 4. Act.

Everything is a page. History is truth. Reflexes are free. Thought costs.