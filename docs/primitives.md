<h1 align=center><img src=assets/conky-mark.png alt= width=48 height=48>&nbsp;primitives</h1>
<h3 align=center>The blueprint.</h3>
<br>
### The stack

Four layers: Stage, Backstage, Basement, Router.

<br>
### tl;dr

Everything is a page. History is truth. Reflexes are free. Thought costs.
- Everything is a page.
- The history is the truth. Every event is a signed commit.
- Reflexes are free. set watches evaluate and write. No model call.
- Thought costs. ask calls a model. Budgets limit it.

<br>
### Stage

Characters, worlds, pages, spaces, rules, watches, budgets.
Pages: Markdown with frontmatter. Reserved: within, rules, watch, budget, aka. Embeds at depth 3.
Rules: CEL. Plain and each. Says-why via //. Variables: page, space, size, text, event, asks. event.by, within(NAME,SPACE).
Watches: on, when, set (reflex) or ask (model), each. Bounded 12. Unchanged skipped.
Measures: page watching itself. Pressure first use.
Spaces: named in within. Hand down rules, watches, fields. Nearest wins. Theatre is outermost.
Budget: asks N. Limit refusal. Refill by rewrite. Per-member default.

<br>
### Backstage

Providers, detection, secrets, cache, marionette.
Provider pages: api, url, model, secret. Shapes: openai, anthropic, command. Built-in: claude, codex.
Asking: embeds resolved, settled-skip, model called, answer to into. Writes may hold pages. Refused once.
Detection: ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude, codex, plain sentence.
Secrets: CONKY_SECRET_NAME or key dir. Never in vault. Cache at ~/.conky/cache. Modes: on, off, refresh, only.
Marionette: marionette.md outside history. conky theatre prints all with sources.

<br>
### Basement

Write path, refusals, signing, connectors, CLI.
Write path: check tree, apply, judge rules, sign/commit, run watchers, return id.
Refusals: shape, rule, cycle (12), watch, model, limit. SSH signed. Trailers: Kind, Page, Cause, Model, Read, From, Budget.
Terminal connector: PTY. Screen page. Hands page. POSIX, text, polling.
Post connector: letters between theatres. Outbox beside main. Take verifies against pinned key. Local carrier.
CLI: init, write, ask, read, log, verify, rebuild, theatre, model, cache, demo, assimilate, connect, export.

<br>
### Router

One connection out. Letters, peers, carriers. Only signed letters cross. Peers: key, carrier, bundle. Carrier: publish, fetch.

<br>
### Self-documenting

voice.md: 40+ parametric sections. arch.py: markers in source. conky theatre and conky model. argparse: help for every command.

<br>
### The loop

1. Stimulus. 2. Notice. 3. Think. 4. Act.

Everything is a page. History is truth. Reflexes are free. Thought costs.