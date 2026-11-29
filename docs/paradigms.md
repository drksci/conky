---
kind: foundation
title: Paradigms
status: current
date: 2026-11-29
source: maintainers
---

# Paradigms

## Overview

A paradigm is a mental model: a way of picturing the system that lets you predict what it will do. conky has thirteen. They are all consequences of the [tenets of the philosophy](philosophy.md), and each is small enough to hold in your head while you write pages.

If you learn only one thing, learn this: **you never call a function to change the world. You write a page, and the runtime decides what follows.** Everything else on this page is how that decision is made.

Each paradigm below has the same four parts: an overview, the model in a picture or table, a minimal example taken from the code or its tests, and the anti-patterns that show you are fighting the system.

| # | Paradigm | The model in a phrase |
|---|---|---|
| 1 | [Everything is a page](#1-everything-is-a-page) | One shape for people, tools, data and rules. |
| 2 | [History is the truth](#2-history-is-the-truth) | The folder is a view of the Git log. |
| 3 | [The write path is the one gate](#3-the-write-path-is-the-one-gate) | Every change, from anyone, goes through `write`. |
| 4 | [A refusal is a recorded event](#4-a-refusal-is-a-recorded-event) | A No is an empty commit that others can hear. |
| 5 | [Rules, not requests](#5-rules-not-requests) | Constraints are evaluated, never asked for. |
| 6 | [Pressure, not walls](#6-pressure-not-walls) | Notice first, forbid only when it must never happen. |
| 7 | [Reflex before thought](#7-reflex-before-thought) | Climb from rule to model only as far as the job needs. |
| 8 | [Spaces hand down](#8-spaces-hand-down) | Rules, fields, words, reactions and asks flow inward. |
| 9 | [A character is grown, not installed](#9-a-character-is-grown-not-installed) | Seed one page and a prompt, and let it write the rest. |
| 10 | [A connector beside the vault](#10-a-connector-beside-the-vault) | The world arrives as pages written by a named actor. |
| 11 | [Derived data is disposable](#11-derived-data-is-disposable) | Anything built for speed can be deleted and rebuilt. |
| 12 | [Fallback always works](#12-fallback-always-works) | Missing pieces lower the result and say so. |
| 13 | [Ideas climb rungs](#13-ideas-climb-rungs) | Idea, folded, enforced, proven, one at a time. |

## 1. Everything is a page

**Overview.** A page is a Markdown file with YAML frontmatter above and ordinary text below. A person, a tool, a counter, a diary, a provider and a set of house rules are all pages. There is no second kind of thing to learn.

**The model.** A page has three reserved keys and any number of fields.

| Part | Holds | Example |
|---|---|---|
| `within` | The space or spaces the page lies within. | `within: stand` |
| `rules` | What must hold after any write to this page or its members. | `- each: "page.cups >= 0"` |
| `watch` | How this page reacts to others. | `- on: cooler` |
| fields | Plain data: text, numbers, booleans, lists, maps. | `cups: 40` |
| body | Markdown. This is where a character's words live. | `The supplier is the farm down the road.` |

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/figures/fig-0-folder.dark.svg"><img src="assets/figures/fig-0-folder.light.svg" alt="An early Macintosh folder window titled Lemonade stand, holding six page icons named stand, cooler, supplier, daybook, maya and sam, with dashed arrows from stand to cooler to supplier and a loop from the daybook back to itself." width="760"></picture></p>

Schematic: a whole lemonade stand is six pages in one folder.

**Example.** This is `pages/supplier.md` from the lemonade demo, exactly as the runtime stored it after it reacted.

```markdown
---
watch:
- on: cooler
  when: other.cups < 10
  set:
    order: '"Two bags of lemons, please. We are nearly out."'
    ordered: 'true'
order: Two bags of lemons, please. We are nearly out.
ordered: true
---
The supplier is the farm down the road. Orders usually arrive within the hour, and the bags are always heavier than they look.
```

Serialisation is deterministic: reserved keys first, then fields sorted by name, so a diff shows only what changed. See [vault format](reference/vault.md#pages) and [pages and history](primitives/history.md).

**Anti-patterns.**

- Keeping state in a database or a side file because "a page is too small". Large or tabular data belongs beside a page, and the page names it.
- Putting a secret in a field. A provider page holds the *name* of a secret.
- A page that is a bare record with no words. A page should read as if a person wrote it.

## 2. History is the truth

**Overview.** The folder you see is a rendering of the Git log. If a change is not a commit, it did not happen, and a stray edit to `pages/` is refused by the next write or discarded by `conky rebuild`.

**The model.** An event is a commit, and a seal is its signature. Reading the history needs nothing but Git.

| Plain word | Git thing | Where to look |
|---|---|---|
| vault | a repository on branch `main` | `.git` |
| page | `pages/<name>.md` | the working tree |
| event | one signed commit | `git log` |
| seal | an SSH signature | `git log --show-signature` |
| actor | the commit's author, `<name>@conky` | `git log --format=%an` |
| cause | the `Cause:` trailer | `git log --format=%B` |

**Example.** `conky --vault DIR log` on the lemonade demo prints one line per event, oldest first. The fourth is a refusal, and the sixth is the supplier reacting by itself, caused by Sam's write.

```text
3227f29 2026-11-29T04:32:15Z maya write stand
cd42cd3 2026-11-29T04:32:15Z maya write cooler
db05ea5 2026-11-29T04:32:15Z maya write supplier
112208d 2026-11-29T04:32:16Z sam refused cooler rule: !has(page.cups) || page.cups >= 0 (from stand) is false from stand
03d8b41 2026-11-29T04:32:16Z sam write cooler
c32a075 2026-11-29T04:32:16Z supplier write supplier cause 03d8b41
```

Because the history is Git, everything Git does applies: `git blame pages/cooler.md` says who set a value and why, and `git clone` or `git bundle` moves the whole vault. See [Git](primitives/git.md) and [the log is the truth](essays/the-log-is-the-truth.md).

**Anti-patterns.**

- Editing `pages/` by hand and committing with plain Git. `conky verify` then fails, because the commit has no valid signature or `Kind` trailer. An uncommitted edit makes the next write refuse.
- Treating `log` as a debugging aid only. It is the data: measures, budgets and settled asks are all counted from it.
- Rewriting history to tidy it. Rules are not re-judged on commits made outside conky, so a rewrite can hide a violation.

## 3. The write path is the one gate

**Overview.** Every change, from a person at the command line, a character answering a model, a connector typing into a terminal or a reflex setting a field, is a call to `Vault.write`. There is no side door, so a law checked on the write path is checked for everyone.

**The model.**

<p align="center"><img src="assets/figures/gate.svg" alt="Four kinds of writer on the left send a change to one gate named write, which checks name and shape, the rules of every space and the signature. A kept change appends a green write commit to the history on the right; a refused change bounces back and appends a coral empty refused commit." width="760"></p>

Schematic: the write path. A kept change appends a `write` commit. A refused change appends an empty `refused` commit. Either way the history grows.

In order, `write` checks the names and that values are plain JSON, that the working tree is clean, that reactions are not nested deeper than 12, that the page name is not a reserved relation, the shape of every reserved key, the limits of a bound write, and then the rules: the page's own, then each space above, nearest first. Then it commits and runs reactions. See [`flow.write.accept`](reference/architecture.md#flow.write.accept) and [`flow.write.refuse`](reference/architecture.md#flow.write.refuse).

**Example.** From the command line, an actor is always named, because a write is always somebody's.

```bash
conky write cooler within=stand cups=40 --body 'Forty cups this morning.' --as maya
conky write cooler cups=-1 --as sam
```

From Python, the same call returns a `Result` and does not raise on a refusal:

```python
from conky import Vault

result = vault.write("cooler", {"cups": -1}, actor="sam", at="2026-11-29T09:00:00Z")
assert not result.ok
print(result.reason)  # rule: ... (from stand) is false
```

The clock is passed in as `at`. Only `cli.py` reads the wall clock, which keeps rules and tests deterministic.

**Anti-patterns.**

- Calling `git commit` yourself to "save time". The write path is where the laws live.
- Adding a second way in, such as a helper that edits files directly. A new entry point is a new connector writing as its own actor.
- Writing in bulk to hide a violation among many changes. One write changes one page, and one commit records one write.

## 4. A refusal is a recorded event

**Overview.** When a write is turned away, the runtime commits an empty signed commit saying so. The No is part of the record and can be heard by other pages.

**The model.** Six kinds of refusal, each with a reason that starts with the kind.

| Kind | Turned away because |
|---|---|
| `shape` | A reserved key or field is malformed, or a name is unknown. |
| `rule` | A rule is false, cannot be evaluated, or comes from a missing space. |
| `watch` | A watch expression failed to evaluate. |
| `model` | A named provider failed or did not answer. |
| `limit` | A bound write left its space, or a budget was spent. |
| `cycle` | Reactions nested deeper than 12. |

**Example.** The refused commit for Sam's `cups: -1` carries its reason and the attempt as trailers.

```text
refused cooler

Kind: refused
Page: cooler
Reason: rule: !has(page.cups) || page.cups >= 0 (from stand) is false
Attempt: {"cups":-1}
From: stand
```

A space can listen for a refusal with the `refusal` relation. A refusal is heard by the page that was written, the actor, and any space the written page lies within. This stand counts the No answers it gives:

```yaml
---
turned_away: 0
rules:
- each: "!has(page.cups) || page.cups >= 0"
watch:
- on: refusal
  when: event.kind == "refused"
  set:
    turned_away: page.turned_away + 1
---
```

After Sam's refused write to `cooler`, `stand` has `turned_away: 1`, written by the stand as itself.

**Anti-patterns.**

- Catching a refusal and retrying with the same change. The reason says what to write instead, and a model is told so ([decision 0067](decisions/0067-an-answer-refused-for-its-shape-is-asked-again.md)).
- Treating a refusal as an error to log elsewhere. It is already logged, in the one place that counts.

## 5. Rules, not requests

**Overview.** If something must never happen, write a rule. A rule is a short [CEL](decisions/0005-rules-in-cel.md) expression that the runtime evaluates before it keeps a write. A model is never asked to obey a constraint, because a request can be forgotten and a rule cannot.

**The model.**

| A rule on | Applies to | Written as |
|---|---|---|
| a plain entry | only the page that carries it | `"page.cups >= 0"` |
| an `each` entry | every page within the space, at any depth, never the space itself | `{each: "page.cups >= 0"}` |

Inside a rule you can read `page` (fields after the write), `space` (fields handed down), `size`, `text`, `event` (`by`, `kind`) and `asks`. Words after `//` are what a refusal says.

**Example.**

```yaml
rules:
- each: "!has(page.cups) || page.cups >= 0 // The cooler never holds less than nothing."
- each: "within(event.by, 'staff')"
```

The second rule lets only actors that are pages inside a space named `staff` write at all. A member can add rules to its own page and can never remove one a space handed down ([`law.rule.tighten`](reference/architecture.md#law.rule.tighten)). See [rules and reactions](reference/rules.md) and [reflexes](primitives/reflexes.md).

**Anti-patterns.**

- Writing "never sell more than you have" into a prompt.
- A rule that reads the clock, a random number or a file. Rules are pure.
- Using a rule for something that should only be noticed. That is the next paradigm.

## 6. Pressure, not walls

**Overview.** A wall stops work. A pressure gauge tells you work is piling up and lets something else decide. conky prefers gauges, and keeps walls for what must never happen.

**The model.** A measure is a page watching itself. Its value is a recorded event, and a second watch on that value is the reaction.

| Piece | Form |
|---|---|
| measure | `on: <itself>`, `when: "true"`, `set: {pressure: size / 400}` |
| pressure | a field the measure sets |
| reaction | another watch with `when: page.pressure >= 2` |

**Example.** The daybook of the lemonade stand, which notices its own weight.

```yaml
watch:
- on: daybook
  when: "true"
  set:
    pressure: size / 400
```

When the daybook grows past about 800 bytes, `pressure` reaches 2 and an event records it. A page that watches the daybook can act on that. Acting on pressure by itself, called relief, is planned and not built. See [pressure, not walls](essays/pressure-not-walls.md).

**Anti-patterns.**

- A hard rule where a nudge would do, such as refusing every entry over 2000 bytes when a measure could prompt a summary.
- Computing a measure at read time. Its value must be written as an event so history never evaluates anything.

## 7. Reflex before thought

**Overview.** Use the cheapest step that does the job. A rule and a reaction cost no model call. The cache costs one call, once. An ask is a model answering in character. Thought is for judgement, voice and surprise.

**The model.**

<p align="center"><img src="assets/figures/ladder.svg" alt="Four steps rising in height like a staircase: rule, reaction, cache and ask. The first two are free reflexes with no model call; the last two are thought, a model call that is cached by content." width="760"></p>

Schematic: the cost ladder. Climb only as far as the job needs.

**Example.** The supplier orders lemons by reflex. Only wording the order in a tired supplier's voice would need an `ask`:

```yaml
watch:
- on: cooler
  when: other.cups < 10
  ask:
    prompt: "Write the supplier's order for lemons. The cooler holds ![[cooler#cups]] cups."
    into: order
    otherwise: "Two bags of lemons, please."
```

`otherwise` is the fallback text, written when no model answers. A page may declare a `budget` of asks, counted from the history. An ask handed down by an `each` entry needs a budget on the space.

**Anti-patterns.**

- A model call to decide whether a number is less than ten.
- Avoiding the model on principle. Reflexes exist so that thought goes into character, and the point is to use thought where it counts.

## 8. Spaces hand down

**Overview.** A space is a page that other pages lie within. Whatever a space says flows inward to its members, so you write a thing once at the top and every page inside has it.

**The model.** Five things travel down. The order is nearest space first, and the `theatre` page, if the vault has one, is the outermost space of all.

| Hands down | How a member sees it | Built |
|---|---|---|
| rules | `each` rules judge every member write | yes |
| fields | `space.<field>` in expressions | yes |
| words | `![[page#context]]` in a prompt | yes |
| reactions | an `each` watch entry runs on every member | yes |
| asks | an `each` entry with `ask`, only if the space has a budget | yes ([decision 0070](decisions/0070-a-space-with-a-budget-hands-asks-down.md)) |

<p align="center"><img src="assets/figures/fig-2-spaces.svg" alt="A large sheet labelled space holds two pages and a smaller space, which holds two pages of its own. A rule is written once at the top of the large sheet, and thin lines carry it down to every page, including the pages in the smaller space." width="760"></p>

Schematic: a rule written once on a space reaches every page in it, including the pages of a space within it.

**Example.** One `each` rule and one `each` reaction on `desk`, and each note inside has both.

```yaml
# pages/desk.md
---
rules:
- each: "!has(page.cups) || page.cups >= 0"
watch:
- each:
    on: bell
    when: has(page.cups)
    set:
      rang: other.n
---
```

```yaml
# pages/note-a.md
---
within: desk
cups: 1
---
```

Writing `n: 7` to `bell` makes `note-a` write `rang: 7` as itself, caused by the bell's event. A page with no `cups` is passed over. A page may lie within several spaces (`within: [home, other]`), and the first is its home. See [spaces](primitives/spaces.md).

**Anti-patterns.**

- Copying a rule onto every member. Put it on the space.
- A member trying to remove a handed-down rule. It cannot, and the write is refused.
- Reaching for a new mechanism when a space could hand the thing down.

## 9. A character is grown, not installed

**Overview.** One character and a prompt is a complete starting state. The runtime supplies limits, not plans. When a character needs structure, it writes pages, and every page it writes is signed, visible and reversible.

**The model.** An ask with `writes` lets the answer hold pages. Each is applied as an ordinary write by the asking page, with a bound.

| A character may | A character may not |
|---|---|
| write pages within the space it was given | write outside it, or write the space itself, except to add `rules` or `watch` entries |
| add rules and reactions to that space | remove a rule, or add an `ask` to a space with no budget |
| make notes, characters and sub-spaces | carry a `secret` or `command` field, or set a `budget` |

**Example.** The shape of an answer that is pages, as the model is told to write it:

```markdown
=== page: ledger ===
---
within: shop
---
Sam owes four cups. I will remind him on Friday.
=== end ===
```

If the answer is refused for its shape or a rule, the model is asked once more with a note saying why. See [characters](primitives/characters.md) and [an answer that is pages](reference/rules.md#an-answer-that-is-pages).

**Anti-patterns.**

- Installing a roster of roles for the character. Let it write them.
- Giving a character the keys to the runtime. The runtime is not a page.

## 10. A connector beside the vault

**Overview.** The outside world, a terminal program or another vault, reaches the vault through a connector that sits beside it. A connector holds no state, writes as its own actor and obeys the same rules as everyone.

**The model.**

| Connector | Reads | Writes |
|---|---|---|
| `terminal` | the program's screen | a `screen` page; types what the `hands` page says |
| `post` | letters written within a peer's space | an outbox bundle, and letters taken from a peer's bundle |

**Example.**

```bash
conky connect terminal --as terminal --screen screen --hands hands -- python game.py
conky connect post send peer-b
```

The program's screen becomes a page. What to type is another page, written by a person or a character. A letter from another theatre is accepted only if its commits are signed by the key pinned on the `peer` page. See [the edge](primitives/edge.md) and [connectors](reference/connectors.md).

**Anti-patterns.**

- Building a protocol into the core. Put it in a connector.
- A connector that keeps its own state. Its state is pages.

## 11. Derived data is disposable

**Overview.** A cache, an index or an export is a convenience. It lives outside the history, it can be rebuilt from the vault alone, and deleting it loses nothing.

**The model.**

| Derived data | Where | Rebuild |
|---|---|---|
| answer cache | `~/.conky/cache` | ask again |
| outboxes | beside the vault | `conky connect post publish` |
| exports | `dist/<format>` | `conky export` |

**Example.**

```bash
conky cache          # show it
conky cache clear    # delete it, and lose nothing but time and money
conky export obsidian
```

The cache key includes the moment, the triggering commit or the head, so a character still answers afresh after a new event. See [decision 0017](decisions/0017-derived-data.md).

**Anti-patterns.**

- Reading a cache or an export as the truth.
- Committing derived data into a vault.

## 12. Fallback always works

**Overview.** Every optional part has a default. Anything that can be missing or fail has a fallback. A failure lowers the result and says so in the record, and never blocks a write or stops a run.

**The model.** Fallbacks are tried in a stated order that ends in one needing nothing.

| Step | A model is asked |
|---|---|
| 1 | The provider page named in the entry |
| 2 | `CONKY_PROVIDER`, then `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `claude`, `codex` |
| 3 | The entry's `otherwise` text |
| 4 | A plain sentence: `No model was around to answer ..., so <page> keeps this line ... until one is.` |

**Example.** With nothing configured:

```bash
conky ask stand note --prompt "Greet the day." --as maya
```

This writes the plain sentence, records `Model: none`, exits 0, and a later model answers for real because no settled marker was stored. A provider that is unreachable is tried up to three times. See [providers](reference/providers.md#when-a-provider-fails).

**Anti-patterns.**

- A setup step required before the first write.
- Relaxing a rule as a fallback. Rules stay strict, and only the optional parts degrade.

## 13. Ideas climb rungs

**Overview.** A new idea is a page in `docs/ideas/`. It climbs one rung at a time, and anywhere it is mentioned, its rung is stated.

| Rung | Means |
|---|---|
| idea | A page naming its source. |
| folded | In [the model in short](design.md): the law, what it composes from, what it removes, the test that would falsify it. |
| enforced | Runtime code plus a test that fails when the law is broken. |
| proven | Measured in a run that was not scripted. |

**Example.** The [codec idea](ideas/codec.md) has a larger design than what is built. The built part, the codec reflex of [decision 0071](decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md), has tests in `tests/test_codec.py`. The architecture index still lists `kind.codec` as an idea, which is the honest state for the larger idea.

**Anti-patterns.**

- Describing a planned thing in the present tense.
- Building before something consumes it.

## Where to go next

- [Philosophy](philosophy.md): why these models hold.
- [The stack](primitives/README.md): the six layers they run through.
- [Examples](examples/README.md): the models at work in four worlds.
