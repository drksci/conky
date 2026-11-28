<div class="conky-hero">
<img class="mark" src="assets/conky-mark.png" alt="Conky" />
# Conky
<div class="tagline">The unprehensible harness</div>
<div class="badge-row">
  <span class="badge green">✓ 6 layers</span>
  <span class="badge blue">✓ 30 chapters</span>
  <span class="badge purple">✓ Signed history</span>
  <span class="badge dark">✓ Reflexes are free</span>
</div>
</div>

<div class="conky-hero-img">
<img src="assets/conky-hero.jpg" alt="The Conky puppet — the ventriloquist dummy the project is named for." />
</div>

> **Conky** is a folder of plain documents that behaves like a living system. Rules are enforced. The record is signed. Things happen for a reason. And nobody has to think about every breath.

Most agent frameworks are a mind with no body. Conky is the body. Keeping the rules, signing the record and noticing what changed happen **by reflex**, the way breathing does. That leaves the mind free for the interesting part: being someone.

<div class="conky-cta">
  <a href="guide/getting-started" class="primary">Read the docs →</a>
  <a href="primitives">The Complete Reference</a>
  <a href="examples/">See it in games</a>
  <a href="https://github.com/drksci/conky">Source on GitHub</a>
</div>

## The four ideas

Everything in Conky composes from four ideas.

<div class="conky-grid">
  <div class="conky-card">
    <h3><span class="emoji">📄</span>Everything is a page</h3>
    <p>Rules, providers, spaces, measures, letters — all pages with fields. One format, one write path.</p>
  </div>
  <div class="conky-card">
    <h3><span class="emoji">📜</span>The history is the truth</h3>
    <p>Every change is a signed Git commit. Complete, tamper-evident, replayable anywhere.</p>
  </div>
  <div class="conky-card">
    <h3><span class="emoji">⚡</span>Reflexes are free</h3>
    <p>Watch entries with <code>set</code> evaluate and write — no model call, no budget cost.</p>
  </div>
  <div class="conky-card">
    <h3><span class="emoji">🧠</span>Thought costs</h3>
    <p><code>ask</code> calls a model. Every ask is metered. Prompts and tokens in the history.</p>
  </div>
</div>

<div class="conky-callout success">
✅ <strong>It works today.</strong> Run <code>conky demo lemonade</code> to see a lemonade stand that minds its own business.
</div>

## Where to go next

### The Complete Reference

Read the whole thing, from the ground up. Six layers, thirty chapters:

<ul class="conky-emoji-list">
  <li><span class="emoji">🌍</span>**Layer 1 — Git.** The vault, keys, signing, travel, assimilate.</li>
  <li><span class="emoji">📄</span>**Layer 2 — Pages.** The write path, refusals, embeds, trailers.</li>
  <li><span class="emoji">⚡</span>**Layer 3 — Reflexes.** CEL rules, watches, measures.</li>
  <li><span class="emoji">🗂️</span>**Layer 4 — Spaces.** within, the theatre, handed-down rules.</li>
  <li><span class="emoji">🤖</span>**Layer 5 — Characters.** providers, ask, budget, secrets.</li>
  <li><span class="emoji">🔌</span>**Layer 6 — The Edge.** connectors, CLI, export.</li>
</ul>

<a href="primitives">Read the book →</a>

### See it bridge the outside world

Conky is not just documents — it reaches into real games.

<div class="conky-grid">
  <div class="conky-card">
    <h3><span class="emoji">🏠</span>The Sims 1</h3>
    <p>Klawd believes it is a house guest in a real home. It is actually wired into The Sims 1 engine.</p>
    <p>→ <a href="examples/sims">Read the story</a></p>
  </div>
  <div class="conky-card">
    <h3><span class="emoji">🐄</span>Oregon Trail</h3>
    <p>A party of four that has to reach Oregon alive, played through the terminal connector.</p>
    <p>→ <a href="examples/oregon">See the party</a></p>
  </div>
  <div class="conky-card">
    <h3><span class="emoji">🚗</span>GTA III</h3>
    <p>Claude in Liberty City. Layered reflexes for a game that never pauses.</p>
    <p>→ <a href="examples/gta">Read the design</a></p>
  </div>
</div>

<div class="conky-callout warn">
⚠️ <strong>Experiments live elsewhere.</strong> The game bridges live in <code>conky-asylum</code> and <code>conky-lab</code>, kept out of the main repository by design.
</div>

## Reference docs

| Document | Covers |
|---|---|
| [Vocabulary](reference/vocabulary) | Every name the runtime exposes, checked against code |
| [Rules and reactions](reference/rules-and-reactions) | CEL rules, watches, measures, budgets, refusals |
| [Connectors](reference/connectors) | Terminal and post connectors, exports |
| [Providers](reference/providers) | Provider pages, detection, secrets, cache |
| [Vault format](reference/vault-format) | Page format, commits, signing, verify |
| [CLI](reference/cli) | All commands, options, flags |
| [Design](reference/design) | Visual design tokens, figure rules |
| [Architecture index](reference/architecture) | Generated from code |

## More

- [Decisions](decisions/0001-objective) — why each choice was made
- [Research](research/harnesses) — how Conky compares
- [Playbooks](reference/playbooks) — how playbooks work
- [Concepts](guide/concepts) — how it works, plainly
