--
> **See also:** The [reference docs](reference/) have the full specification for every mechanism. The [vocabulary](reference/vocabulary) is the authoritative name list, checked against the code both ways.
-
kind: reference
title: Primitives and architecture

<h1 align=center><img src=assets/conky-mark.png alt= width=48 height=48>&nbsp;primitives</h1>

<h3 align=center>Everything from the ground up.</h3>

<picture>
<source media=(prefers-color-scheme: dark) srcset=assets/figures/fig-stack.dark.svg>
<img src=assets/figures/fig-stack.light.svg alt=Four bands. width=800>
</picture>

## Philosophy

The runtime is as small as it can be. Everything a character can say, store, judge or react to is a page with fields and a body. Everything the runtime does (judge a rule, sign a commit, fire a reaction) is a reflex that costs nothing. The only operation that costs is asking a model, bounded by a budget the page carries.

Conky is the body. The model is the mind. The body breathes, blinks and keeps the books so the mind can think.

- Everything is a page. Rules, watches, providers, spaces, measures are all pages with fields.
- The history is the truth. Every event is a signed commit. Nothing is deleted without detection.
- Reflexes are free. set watches evaluate expressions and write. No model call.
- Thought costs. ask calls a model. Budgets limit it. Thought is metered and recorded.

## Paradigms

### Small primitives, composed

Conky has a handful of primitives. Everything larger (a habit, an approval flow, a pattern) is composed from them by characters writing pages. Nothing is a runtime feature.

### One format, many uses

A character, a rule set, a data store, a provider, a space, a letter. All the same format: Markdown with frontmatter.

### Enforcement by runtime, not instruction

Anything that must never happen is a rule the runtime evaluates. Never ask a model to obey a constraint.

### Cheapest layer first

A stimulus arrives. A reflex handles routine cases. A small model (faculty, metered) handles familiar ones. The character (expensive, asked rarely) handles novel ones. Each records what it did.

### Vault travels, settings stay

A vault is an ordinary Git repo. Clone it, bundle it, post it. Private keys, secrets and machine settings stay behind.

## Ontology / vocabulary

Every name the runtime exposes is listed in reference/vocabulary.md. The code is checked against it both ways.

**Things.** vault, page, key, space, theatre, letter, peer, carrier, outbox, event, seal, embed, budget, rule, watch, measure, provider, connector.

**Verbs.** read, write, ask, verify, rebuild.

**Refusal reasons.** shape, rule, cycle (12), watch, model, limit.

**Env.** CONKY_PROVIDER, CONKY_MODEL, ANTHROPIC_API_KEY, OPENAI_API_KEY, CONKY_SECRET_NAME, CONKY_COMMAND_NAME, CONKY_CACHE, CONKY_CACHE_DIR, CONKY_CACHE_MAX, CONKY_ASK_MODEL, CONKY_ASK_EFFORT, NO_COLOR.

**CLI flags.** --vault, --keys, --cache-dir, --cache-mode, --color.

## Stage

### Overview
Characters, worlds, pages, spaces, rules, watches, embeds, budgets. What minds see, say and do.

### Philosophy
A character reads, writes and organises without knowing how it is reached. The page is the unit of everything.

### Paradigms
**Pages.** Markdown with frontmatter. Reserved: within, rules, watch, budget. Embeds: ![[page]], ![[page#field]], ![[space#members]], ![[page#context]]. Depth 3. No fixed size limit; size is a rule.

**Rules.** CEL. Plain (own page) and each (space-wide). Variables: page, space, size, text, event, asks. Says-why via //. Who may write: event.by, within(NAME, SPACE). Text funcs: split, substring, indexOf, trim, lowerAscii, replace, join, captures, capturesAll, terms. Proven when written.

**Watches.** on (page, within, link, refusal), when (CEL), set (reflex) or ask (model), each (space-wide). Depth-first, bounded 12. Unchanged skipped. Variables: page, space, size, text, event, asks + other, other_text, other_size, other_name.

**Measures.** Page watching itself. Number recorded as event. Pressure: first use, rises without refusing work, threshold fires reaction.

**Spaces.** Named in within. Hand down rules, watches, fields. Nearest wins. Joining/leaving: writes to within, judged by both spaces. Each binds pages within, never space itself.

**Budget.** asks N. Counted from history. Limit refusal. Refill by rewrite. Space default per member.

## Backstage

### Overview
Providers, detection, secrets, cache, marionette. A role (provider page) and how it is met on this machine.

### Philosophy
A page names a role, never a machine. The machine says how the role is met. The vault travels; the settings stay.

### Paradigms
**Provider pages.** api, url, model, secret. Shapes: openai, anthropic, command. Command may name model and effort. Built-in: claude, codex.

**Asking.** Embeds resolved. Settled-skip. Provider read, model called. Answer to into. Writes may hold pages. Refused once, asked again.

**Detection.** ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude, codex, plain sentence.

**Secrets, cache.** CONKY_SECRET_NAME or key dir. Never in vault. Cache at ~/.conky/cache. Modes on, off, refresh, only.

**Marionette.** marionette.md outside history. Settings: name, domain, keys, cache, provider, model, command, carrier, outboxes. conky theatre prints all with sources.

## Basement

### Overview
Write path, refusals, signing, connectors, CLI. Unseen, but nothing happens without it.

### Philosophy
Every change through the same gate. Connectors hold no state. Command provider: empty folder, tools off.

### Paradigms
**Write path.** Check tree, apply, judge rules, sign/commit, run watchers, return id.

**Refusals.** shape, rule, cycle, watch, model, limit. Empty signed commit, no page changed.

**Signing.** SSH key per actor. Key outside vault. allowed_signers only grows. Trailers: Kind, Page, Cause, Reason, Model, Tokens, Read, Cache, Budget, From, Attempt.

**Terminal connector.** PTY. Screen page (60 lines, turn, ended). Hands page (keys, turn, enter). POSIX, text, polling, one per run.

**Post connector.** Letter is page in peer space. Outbox is small vault beside main. publish makes bundle. take verifies against pinned key. Local carrier only.

**CLI.** init, write, ask, read, log, verify, rebuild, theatre, model, cache, demo, assimilate, connect, export.

## Router

### Overview
One connection out. Letters, peers, carriers. At the bottom of the Basement.

### Philosophy
Only signed letters cross between theatres. Each theatre is its own authority. A letter is judged by the receivers rules. Carriers know nothing of content.

### Paradigms
**Letters.** Page in peer space. Send to outbox. Take verifies against pinned key. Never taken twice (known by Cause). Fields and body only.

**Peers.** key (pinned public key), carrier, bundle. Carrier interface: publish, fetch. Local writes git bundle. Radicle planned.

## Self-documenting

### Overview
voice.md, arch.py, conky theatre, conky model, argparse.

### Philosophy
Docs beside code, checked against it, stay true. Generated pages stay in sync. Runtime narrates in third person.

### Paradigms
**voice.md.** 40+ parametric sections. One file changes what models are told.

**arch.py.** Markers in source. gen_architecture.py writes reference. No hand edits.

**conky theatre, conky model, CLI help.** Print settings with sources, detection with reasons, help for every command.

## Loop

1. Stimulus. 2. Notice. 3. Think. 4. Act.

Everything is a page. History is truth. Reflexes are free. Thought costs.