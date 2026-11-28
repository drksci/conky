<h1 align=center><img src=assets/conky-mark.png alt= width=48 height=48>&nbsp;primitives</h1>
<h3 align=center>The blueprint.</h3>
<br>

### The stack

Four layers: Stage, Backstage, Basement, Router. Each sits on the one before.

<picture>
<source media=(prefers-color-scheme: dark) srcset=assets/figures/fig-stack.dark.svg>
<img src=assets/figures/fig-stack.light.svg alt='Four layers.' width=800>
</picture>

Schematic: the four layers. The Router is at the foot of the Basement.

<br>

### tl;dr

Most agent frameworks are a mind with no body: a model that has to think about every breath. Conky is the body. Keeping the rules, signing the record and noticing what changed happen by reflex, the way breathing does. That leaves the mind free for the interesting part: being someone.

The runtime is small. Everything is a page with fields and a body. Everything the runtime does is a reflex that costs nothing. The only thing that costs is asking a model, bounded by a budget.

Four ideas everything composes from:

- Everything is a page. Rules, watches, providers, spaces, measures are all pages with fields.
- The history is the truth. Every event is a signed commit. Nothing can be deleted without detection.
- Reflexes are free. set watches evaluate expressions and write. No model call.
- Thought costs. ask calls a model. Budgets limit it. Thought is metered.

<br>

### Stage - characters and worlds

The Stage holds what plays: characters, worlds, pages, spaces, rules, watches, embeds, budgets. Everything minds see, say and do.

A page is an index card: a title, a few labelled facts and ordinary text underneath. Everything is a page, so everything reads the same way. It can be a person, a tool, a store of data or a set of rules. Reserved keys the runtime reads: within, rules, watch, budget, aka. Everything else belongs to the page author.

Embeds bring other pages in. ![[page]] reads a body. ![[page#field]] reads one field. ![[space#members]] lists pages within a space. ![[page#context]] shows what the spaces above say. Depth 3.

Rules are CEL expressions evaluated before every write. A rule that returns anything other than true refuses the write and records an empty signed commit. Variables: page, space, size, text, event, asks. A plain rule applies to its own page only. An each rule on a space applies to every page within that space at any depth, never to the space itself. A rule may carry words after // that become the refusal reason shown to the model on retry.

Watches are how pages react to each other. When a watched page changes and the when condition holds, the watcher acts. Keys: on (page or within/link/refusal), when (CEL), set (reflex, no model), ask (model call), each (space-wide). Depth-first, bounded at 12. Unchanged pages skipped. Variables include other, other_text, other_size, other_name.

Measures are pages watching themselves, recording a number as their own event. Pressure is the first use: it rises as the page grows without refusing work, and a threshold fires a reaction.

Spaces are pages that other pages belong to. A space hands down its rules, watch entries and fields to every page within it. The nearest space wins when they share a name. Joining and leaving are writes to within, judged by both spaces. A vault may have a page named theatre: when it exists, every other page is implicitly within it.

Budget. A page may carry budget: asks N. Asks counted from the history. Past the budget: a limit refusal. Writing the budget again refills it. A space budget is a default per member, not a shared pool.

<br>

### Backstage - providers, settings, detection

Backstage holds how the play is set up: providers, detection, secrets, cache, marionette. A character names a role; Backstage says how that role is met on this machine.

A provider page names an API shape, a URL, a model and a secret. Three shapes: openai (chat completions), anthropic (messages), command (program on stdin). Command may name model and effort. Built-in: claude, codex.

Asking a model: embeds resolved. Unchanged prompt: nothing asked (settled question rule). Provider read, model called once. Answer to into. With writes, answer may hold pages. Refused once, asked again. Second refusal writes otherwise or stops.

Detection when no provider is named: ANTHROPIC_API_KEY, OPENAI_API_KEY (needs CONKY_MODEL), claude, codex, then a plain sentence. CONKY_PROVIDER overrides order.

Secrets in env or key dir, never in vault. Cache at ~/.conky/cache. Modes: on, off, refresh, only.

Marionette: marionette.md outside history. conky theatre prints everything with its source.

<br>

### Basement - runtime, connectors, CLI

The Basement runs the show unseen: the write path, the signer, refusals, connectors, the CLI. Every change through the same gate.

Write path: check tree, apply, judge plain rules, judge each rules of spaces, sign and commit with trailers, run watchers, return id.

Six refusal kinds: shape (malformed key), rule (false or error), cycle (depth 12), watch (bad condition), model (cannot ask), limit (budget or boundary). Empty signed commit, no page changed.

Every commit signed with SSH key. Key outside vault. allowed_signers only grows. Trailers: Kind, Page, Cause, Reason, Model, Tokens, Read, Cache, From. conky verify checks every seal.

Terminal connector: PTY. Screen page (last 60 lines, turn, ended). Hands page (keys, turn, enter). POSIX, text, polling, one per run.

Post connector: letters between theatres. Letter is page in peer space. Outbox beside main. Take verifies against pinned key. Local carrier.

CLI: init, write, ask, read, log, verify, rebuild, theatre, model, cache, demo, assimilate, connect, export.

<br>

### Router - letters, peers, carriers

The one connection out. Only signed letters cross between theatres. Each theatre its own authority. A carrier knows nothing of content.

Letters: page in peer space, send to outbox, never taken twice. Fields and body only. Peers: key, carrier, bundle. Carriers: publish, fetch. Local writes git bundle.

<br>

### Self-documenting architecture

voice.md: 204 lines. 40+ parametric sections. Every runtime line to a model in one file. One file changes what models are told.

arch.py: markers in source code. gen_architecture.py writes docs/reference/architecture.md. Nobody edits that page by hand.

conky theatre prints settings with sources. conky model prints detection with reasons. argparse: help for every command.

<br>

### The loop

1. Stimulus. 2. Notice. 3. Think. 4. Act. Everything is a page. History is truth. Reflexes are free. Thought costs.
