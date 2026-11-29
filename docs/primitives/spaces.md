---
kind: primitive
title: Spaces
status: current
date: 2026-11-29
source: maintainers
---

# Spaces

Layer 4 of the [stack](README.md). A space is a page that other pages lie within. It hands down rules, words, reactions and, with a budget, asks, and it judges every page that joins or leaves.

## Overview

Think of a club. The club has bylaws on the wall, a notice that says "knock before you enter", a standing habit ("whoever is last out turns off the lights") and a petty-cash tin. Join the club and all of it applies to you. Join a second club and the rules of both apply. Leave, and the club's rules stop applying, but the club may refuse to let you go until you have paid your bill.

In conky the club is a page. Any page may name another in its `within` field, and the named page becomes a **space** for it. There is nothing to declare: a space is simply a page that somebody names.

```yaml
# pages/den.md
rules:
  - each: "!has(page.cups) || page.cups >= 0"
```

```yaml
# pages/kid.md
within: den
cups: 3
```

Now every write to `kid` is judged by the den's rule, and `cups: -1` is refused. The kid carries nothing: the rule lives on the den.

<p align="center"><img src="../assets/figures/spaces.svg" alt="A theatre contains a camp, which contains a den, which contains the pages kid and cook; rules, context and reactions travel inward from every space above a page, and asks travel only where a budget exists." width="760"></p>

Schematic: nested spaces. Rules, context and reactions flow inward from every space above a page, nearest first.

## Philosophy

This layer descends from the [stack's](README.md) rule that autonomy is the point and the runtime supplies limits, not plans ([decision 0029](../decisions/0029-autonomy-inside-limits-that-hold.md), [philosophy](../philosophy.md)), and from the [reflex layer](reflexes.md): rules and reactions are handed down because **handing something down a space is better than adding a mechanism**. A new behaviour for a whole group of pages is one line on one page, not a feature.

Four ideas follow.

- **Structure is grown, not installed.** A character can make a space and give it rules, and then every page it puts inside is bound. The runtime does not know what a "shop" or a "choir" is. It knows `within`.
- **Limits that only tighten.** A member adds a rule and cannot remove one or leave one behind ([`law.rule.tighten`](../reference/architecture.md#law.rule.tighten)). A character writes only inside the space it was given and creates nothing wider ([`law.reach.down`](../reference/architecture.md#law.reach.down)).
- **Joining and leaving are writes.** Moving between spaces is an ordinary write, judged by the spaces involved and recorded in the history. There is no special membership operation to get wrong.
- **Everything is somebody.** A space speaks to its members in words, as a person in the room would, and it never says whether a member is a person or a model ([`law.embed.anonymous`](../reference/architecture.md#law.embed.anonymous)).

## Paradigms

| Paradigm | In one line | See |
|---|---|---|
| **Bylaw** | An `each` rule on a space binds every page within. | [Rules handed down](#rules-handed-down) |
| **Notice board** | The space's body is read by every member's prompt. | [Context handed down](#context-handed-down) |
| **House habit** | An `each` watch entry is a reflex every member has. | [Reactions handed down](#reactions-handed-down) |
| **Petty cash** | A space with a budget lets its members ask, each within its own limit. | [Asks handed down](#asks-handed-down-with-a-budget) |
| **Several hats** | A page within two spaces obeys both; the first listed is home. | [Several spaces](#several-spaces) |
| **Exit interview** | A space can refuse a member's leaving by a rule. | [Joining and leaving](#joining-and-leaving) |
| **House rules** | The `theatre` page is a space every page is in. | [The theatre](#the-theatre) |

## `within`

*Element: [`part.space`](../reference/architecture.md#part.space), archetype [`kind.space`](../reference/architecture.md#kind.space), a page that others lie within, handing down its rules, with leaving judged.*

`within` is one of the three reserved keys of a page, with `rules` and `watch`. It holds the name of one page, or a list of names ([decision 0045](../decisions/0045-a-page-may-be-within-several-spaces.md)). It is a name, so it must be a valid page name. A list of one is stored as the name, an empty list as no space, and a space named twice is refused for `shape` with a reason that says to write each space once.

The spaces above a page are found by climbing: the spaces it names are at distance 1, the spaces those lie within at distance 2, and so on. A space reached by two paths counts once, at its nearest distance. The result, nearest first, is what every handing-down below walks. A write is judged only when its page is written: changing a space does not re-judge its members, and their next write meets the new value.

```mermaid
flowchart BT
    kid["kid (within: den)"] --> den
    den["den (within: camp)"] --> camp
    camp["camp"] --> theatre
    kid -. "implicitly" .-> theatre
    classDef s fill:none,stroke:#888
    class den,camp,theatre s
```

Schematic: the order of spaces for `kid` is den, camp, theatre.

A space that does not exist is refused: `rule: space nospace does not exist`. A `within` chain that loops back to the page itself is refused too. A page that names no space is within none, and reads an empty `space`.

## Several spaces

A page may be within several spaces, and it is then bound by all of them. The rules of every space above it are judged, each space once however many paths lead to it, so belonging to one more space can only tighten.

```yaml
# a real test: a page within two spaces is bound by both
shift:  {rules: [{each: "!has(page.cups) || page.cups >= 0"}]}
choir:  {rules: [{each: "!has(page.cups) || page.cups <= 5"}]}
singer: {within: [shift, choir]}
```

`cups: -1` is refused by `shift`, `cups: 9` by `choir`, and `cups: 3` passes both. Move the singer to `within: shift` and `cups: 9` is kept: the choir's rule has stopped applying.

The list has an order, and the order matters in one place: the **first listed is the page's home**. When two spaces at the same distance hand down the same field or the same words, the first listed wins and its words are shown first.

## Nearest wins

*Law: [`law.context.down`](../reference/architecture.md#law.context.down).*

When two spaces hand down a field of the same name, the nearer space wins. For a page the runtime starts from the farthest space and overlays each nearer one in turn.

| Case | Winner |
|---|---|
| A space at distance 1 against one at distance 2 | The one at distance 1, whatever the order of the list |
| Two spaces at the same distance | The one listed first in `within` |
| A space reached by two paths | It counts at its nearest distance |
| The theatre | Always last, so lowest precedence |

```yaml
# a real test: an inner space overrides an outer one
camp:  {limit: 5, note: outer}
tent:  {within: camp, limit: 2}
scout: {within: tent, rules: ["!has(page.cups) || page.cups <= space.limit", "space.note == 'outer'"]}
```

`cups: 3` is refused because `space.limit` is 2, the tent's value, while `space.note` still reads `outer` from the camp. The two fields come from different distances in one `space`.

## Rules handed down

*Element: [`part.space`](../reference/architecture.md#part.space). Laws: [`law.rule.proven`](../reference/architecture.md#law.rule.proven), [`law.rule.tighten`](../reference/architecture.md#law.rule.tighten).*

A write to a page is judged by the page's own plain rules, then the `each` rules of every space above it, nearest first. An `each` rule binds every page within the space, at any depth, and never the space itself. The refusal names the space it came from, and the refused commit carries a `From` trailer with that name.

- **Guarded.** An `each` rule speaks only of pages that have the fields it reads, so a space can hold several bylaws about different kinds of act.
- **Proven.** An `each` rule that is added is tried on every page already within the space, so it lands only if it holds for them all.
- **Hands down who may write.** An `each` rule can read `event.by` and `within(event.by, 'staff')`, so a space can say who may write in it ([reflexes](reflexes.md#who-may-write)).
- **Says why.** Words after `//` become the refusal, for every page within ([reflexes](reflexes.md#the-says-why-comment)).

```yaml
# pages/stand.md
rules:
  - each: "!has(page.cups) || page.cups <= 50 // Sell 50 cups at most."
```

## Context handed down

*Law: [`law.context.down`](../reference/architecture.md#law.context.down), [`law.embed.context`](../reference/architecture.md#law.embed.context), [decision 0047](../decisions/0047-a-character-is-shown-what-its-spaces-say.md).*

A space hands down two kinds of context, and a page reads each in a different way.

**Its fields**, as the `space` variable in rules and watches. The fields of every space above the page are overlaid, nearest winning. `space.limit` above is one. Reading a field no space has is an error that says so, and a rule that may run where the context is missing guards it: `!has(space.limit) || page.cups <= space.limit`.

**Its words**, through the embed `![[page#context]]`. The body of each space above the page, nearest first, is shown as `NAME says:` and then the body as written, blocks separated by a blank line. A prompt that embeds a page's context tells its model what its spaces say, so joining a space changes what a character is told and leaving takes it away.

```yaml
# a real test: a page within two spaces is shown both bodies, home first
night:   {}   # body: Decline any large payment.\n\nKnock before you enter.
keepers: {}   # body: Count every coin twice.
reader:
  within: [night, keepers]
```

`![[reader#context]]` resolves to:

```text
night says:
Decline any large payment.

Knock before you enter.

keepers says:
Count every coin twice.
```

- At most five spaces are shown, then a line counts the rest, as `(2 more spaces not shown)`. When the theatre speaks and the cap cuts, it keeps the last place, so the house rules are read whatever the nearer spaces say.
- Nothing says who wrote a body. A model reading it cannot tell a person's words from another model's.
- Nothing is written: the context is worked out when a prompt is resolved. A page within no space is shown nothing.

A space also lists its members, with `![[space#members]]`, in the order and to the length its `shows` states ([vault format](../reference/vault.md#pages)).

## Reactions handed down

*Element: [`part.space.context`](../reference/architecture.md#part.space.context). Law: [`law.reflex.down`](../reference/architecture.md#law.reflex.down), [decision 0056](../decisions/0056-a-space-hands-down-reactions.md).*

A watch entry written `each: ENTRY` is carried by every page within the space as if the page had written it, at any depth and by any path.

```yaml
# a real test: every page within desk reacts to the bell
desk:
  watch:
    - each:
        on: bell
        when: has(page.cups)
        set:
          rang: other.n
note-a: {within: desk, cups: 1}
note-b: {within: desk, cups: 2}
```

Writing `n: 7` to `bell` sets `rang: 7` on `note-a` and `note-b`, each by its own write, signed by the member and caused by the bell's commit. The desk is untouched, and a page outside the desk is too. After `conky rebuild` the pages are identical.

Rules for what is handed down:

- **The space does not carry it.** A space does not react by its own `each` entries, and a page carries an entry from each space once however many paths lead to it.
- **Order.** A page reacts by its own entries first, in the order written, then by those handed down, from the nearest space outward, the theatre last. The test suite builds a theatre, camp, hall and den above a kid whose own entry appends a digit: the digits come out as `12394`, which is own (1), den (2), hall (3), camp (9), theatre (4).
- **`on` is relative to the member.** A page name, or `within`, `link` or `refusal` as the member sees them. A handed-down entry cannot say "when this page itself is written": no word names the member.
- **Guarded.** Like an `each` rule, the entry speaks only of members that have the fields it reads off `page`. For a member without one it does nothing and refuses nothing.
- **Bounded.** The cost is one evaluation per entry per member per event. A fan-out to twenty members settles. The depth limit of 12 applies to the whole chain, so a handed-down entry that feeds itself ends in a refusal for `cycle`.
- **Traceable.** A refusal of a handed-down `when` reads `watch: WHEN (on PAGE from SPACE) failed: ...`. To find which entry fired for a write, read the commit's `Cause` and the `watch` of the spaces the page lies within.

A character can give its own space reflexes by writing an answer that names the space with `watch` entries: the entries are added to what the space has and nothing is removed ([`place.runtime.bind`](../reference/architecture.md#place.runtime.bind)). A test does exactly this to make a den that counts later refusals with no model call.

## Asks handed down, with a budget

*Law: [`law.budget.held`](../reference/architecture.md#law.budget.held), [decision 0070](../decisions/0070-a-space-with-a-budget-hands-asks-down.md).*

An `each` entry may carry `ask` instead of `set`, on one condition: **the space has a budget**, its own or one it inherits. Without a budget nothing would stop an unbudgeted ask from running.

```yaml
sp3:
  budget: {asks: 3}
  watch:
    - each:
        on: x
        when: "true"
        ask: {prompt: "hi", into: y}
```

| Case | Result |
|---|---|
| The space has no budget and is written with an `each` ask | Refused for `limit`: give the space a budget, or put the ask on the page that should ask |
| A member has a budget, its own or a space's above it | It carries the entry, and its own budget meters it |
| A member has none | It does not receive the entry. `set` entries are handed down as before |
| An answer adds an `ask` entry to the space it writes into | Allowed only when the space has a budget to hand down |

The check is made when the entries are collected for a page, not during the reaction. A budget handed down is a default per member and not a pool: two members of a space with `asks: 1` ask once each ([budgets](reflexes.md#budgets-and-limits)).

## Joining and leaving

*Laws: [`law.rule.tighten`](../reference/architecture.md#law.rule.tighten), [decision 0022](../decisions/0022-leaving-a-space-is-a-write-the-space-can-refuse.md).*

Moving between spaces is a write that changes `within`. It is judged twice.

1. By the page's own rules and the `each` rules of the spaces it **will** be in, with the page as it would be after the write. Joining is refused by the space joined.
2. By the `each` rules of every space it **was** in and is not in now, again for the page as it would be after the write. Leaving is refused by the space left.

A space that says nothing about leaving lets its members go. A space that wants to bind states it as a rule. A refusal from a space the page is leaving names that space, as any refusal does.

```yaml
# a real test: a write that changes within is judged by the spaces joined and left
club:   {rules: [{each: "size <= 60"}]}
street: {}
gate:   {rules: [{each: "!has(page.badge)"}]}
member: {within: club}
```

Move `member` to `street` with a long body and it is refused by `club`, though it is leaving: the page as it would be is too big for the club's rule. Move it to `[street, gate]` with `badge: 1` and the gate refuses. Without the badge, the move is kept and `verify` passes.

What a page is told changes with its spaces. A page that leaves a space is no longer shown what the space says, and its next write is no longer judged by it.

## The theatre

*Law: [`law.space.theatre`](../reference/architecture.md#law.space.theatre), [decision 0051](../decisions/0051-the-theatre-is-a-page.md).*

A vault may have a page named `theatre`, the outermost space. Every other page lies within it implicitly, after every space it names and every space above those. So:

| What the theatre has | What it does |
|---|---|
| `each` rules | Judge every write, in the vault, last in order |
| Fields | Context at the lowest precedence |
| Body | The last block of every `![[page#context]]` |
| `each` watch entries, `on: within`, `on: refusal` | Hear every write and every refusal once |
| `budget` | The default for every page with none of its own |
| `![[theatre#members]]` | Lists every other page |

The theatre lies within nothing: a `within` on it is refused for `shape`, and naming it in another page's `within` changes nothing. A plain rule on the theatre binds only the theatre, so it says who may write the theatre itself. An answer with `writes: theatre` may add rules and reflexes to it, so a character can tighten the whole house and never loosen it. A vault with no such page has no outermost space.

## What is not built

- **A shared pool of asks.** A space's budget is a default for each member. Making more characters does not yet divide a budget ([`law.spend.conserve`](../reference/architecture.md#law.spend.conserve), still being built).
- **A word for "this page itself is written"** in a handed-down entry. A space cannot name a page it does not know.
- **Re-judging on change.** A change to a space does not re-judge its members. Their next write meets the new rule.
- **A test that fails when an unbudgeted member is given an `ask` entry.** Decision 0070 notes the case is held by review.
- **Rules that see the signature, the origin of content or the page as it was** ([reflexes](reflexes.md#not-built)).

## Where next

- [Reflexes](reflexes.md), the layer these are handed down from.
- [Rules and reactions](../reference/rules.md), the exact reference, including [Order of judgement](../reference/rules.md#order-of-judgement).
- [Examples](../examples/README.md), where spaces run inside a story.
