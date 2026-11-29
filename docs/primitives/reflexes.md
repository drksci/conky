---
kind: primitive
title: Reflexes
status: current
date: 2026-11-29
source: maintainers
---

# Reflexes

Layer 3 of the [stack](README.md). Rules that judge a write before it is kept, watches that react after it is kept, measures that count, pressure that notices, a codec that copies, and the budget and limits that keep all of it finite. Everything here runs with no model call.

## Overview

A reflex is what a body does without thinking: the hand leaves the hot pan before you have decided anything. In conky the body is a vault of pages, and a reflex is a small line of text on a page that the runtime carries out for you.

There are two kinds, and both sit on the page that owns them.

- A **rule** looks at a change *before* it is kept and says yes or no. "A cup stand sells 50 cups at most" is a rule.
- A **watch** looks at a change *after* it is kept and may answer with a change of its own. "When the cooler runs low, mark the supplier's page `reorder`" is a watch.

Both are written in CEL, a small expression language: `page.cups <= 50`, `other.stock < 10`. An expression only reads values and gives a value back. It cannot touch the clock, the network or the disk.

<p align="center"><img src="../assets/figures/ripple.svg" alt="A write to the cooler page makes supplier react, which makes courier react, which makes ledger react, each reaction a signed write caused by the one before and bounded at depth 12." width="760"></p>

Schematic: one write travelling through three watches, each reaction a commit of its own.

The smallest working example is two pages. The cooler has a stock, and the supplier watches it:

```yaml
# pages/supplier.md (frontmatter)
reorder: false
watch:
  - on: cooler
    when: other.stock < 10
    set:
      reorder: "true"
```

Write `stock: 4` to the cooler and the supplier page changes by itself. The change is a second commit, signed by the supplier's own key, with the first commit's id as its `Cause`. Nobody called a function. The page said what it cares about, and the runtime did the rest.

> [!NOTE]
> Rules and watches are **page content**. They are written, committed, read and changed like any other field, so every one of them has an author, a date and a history. The runtime itself, the code that evaluates them, is not a page and no character can change it ([`law.runtime.fixed`](../reference/architecture.md#law.runtime.fixed)).

## Philosophy

This layer descends from the stack's central claim: *everything is a page, history is truth, reflexes are free, thought costs* (see [primitives](README.md) and [philosophy](../philosophy.md)). Four ideas follow from it.

**Reflex before thought.** Whatever follows from state happens as a reflex with no model call ([`law.reflex.free`](../reference/architecture.md#law.reflex.free), [decision 0007](../decisions/0007-inference-for-real-thinking.md)). A reflex is exact, free, repeatable and fast. A model call is none of those. The saving is not the aim: the aim is that thought is spent on character, judgement and conversation, and never on bookkeeping that a line of CEL can do.

**Rules, not requests.** Anything that must never happen is a rule the runtime evaluates ([`law.rule.never`](../reference/architecture.md#law.rule.never), [decision 0005](../decisions/0005-rules-in-cel.md)). A model is never asked to obey a constraint, because a request can be ignored and a rule cannot. The essay [rules not requests](../essays/rules-not-requests.md) gives the argument.

**Pressure, not walls.** Anything that should be *noticed* rather than forbidden is a pressure that triggers a reaction ([`law.pressure.notice`](../reference/architecture.md#law.pressure.notice)). A wall stops work. A pressure records a rising number and lets something nearby decide what it means. See [pressure not walls](../essays/pressure-not-walls.md).

**Autonomy inside limits that hold.** A character may add rules and watches to the spaces it was given, and may never remove one ([`law.rule.tighten`](../reference/architecture.md#law.rule.tighten)). Every limit is enforced by the runtime, and none depends on a prompt ([decision 0029](../decisions/0029-autonomy-inside-limits-that-hold.md)).

Two smaller laws keep the layer honest. Rules and measures are pure ([`law.rule.pure`](../reference/architecture.md#law.rule.pure)), and a rule costs no more than the items it reads ([`law.rule.bounded`](../reference/architecture.md#law.rule.bounded)).

## Paradigms

These are the patterns a developer reaches for. Each has a short form here and a worked example further down.

| Paradigm | In one line | See |
|---|---|---|
| **Invariant** | State a thing that must hold as a plain rule on the page that owns it. | [Plain and each rules](#plain-and-each-rules) |
| **Bylaw** | Put an `each` rule on a space, and it binds every page within, without being carried by any of them. | [Plain and each rules](#plain-and-each-rules) |
| **Gatekeeper** | Ask who is writing (`event.by`) or whether the writer belongs somewhere (`within`). | [Who may write](#who-may-write) |
| **Says why** | Put the instruction in the rule: words after `//` become the refusal. | [The says-why comment](#the-says-why-comment) |
| **Tripwire** | A watch on `on: refusal` counts what the rules turn away. | [Relations](#relations-on-within-link-and-refusal) |
| **Ladder** | A reflex counts, a second entry asks a small model, a third reaches the character. The cheapest layer that can deal with it does. | [Watches](#watches) |
| **Gauge** | A page watches itself and writes a number. | [Measures](#measures) |
| **Threshold** | A second entry on the gauge fires when the number crosses a line. | [Pressure](#pressure) |
| **Adapter** | A codec copies named fields from one page to another. | [The codec reflex](#the-codec-reflex) |
| **Ration** | A budget caps the asks a page may make. | [Budgets and limits](#budgets-and-limits) |

A good rule of thumb: if you can say it as a condition on fields, it is a reflex. If it needs judgement about meaning, it is an `ask`, and the ask is the one place a model is called.

## Rules

*Element: [`part.rule`](../reference/architecture.md#part.rule), a CEL expression judged before a write is kept.*

A page may carry `rules`, a list of conditions. A write is kept only if every rule that applies to it evaluates to the boolean `true`. A result that is not `true`, including a number or a missing value, counts as false. An expression that does not parse or cannot be evaluated is refused under its own reason. The exact grammar is in [reference/rules](../reference/rules.md#expressions).

```yaml
# pages/stand.md
rules:
  - page.cash >= 0
  - size <= 2000
```

The first rule says the stand's cash may not go below zero. The second is the size limit: the runtime has no size limit of its own, so `size <= 2000` is an ordinary rule ([decision 0006](../decisions/0006-size-is-a-rule.md)).

### Plain and each rules

A rule entry is a condition, or a mapping with one key, `each`, whose value is a condition.

| Form | Binds | Does not bind |
|---|---|---|
| `- page.cash >= 0` | The page that carries it | Any other page |
| `- each: page.amount <= space.cash - 20` | Every page within the space, at any depth | The space itself |

A plain rule states an invariant of one page's own state ([decision 0036](../decisions/0036-a-plain-rule-stays-with-its-page.md)). An `each` rule is a bylaw: a space binds a whole kind of act without carrying the field itself ([decision 0034](../decisions/0034-a-rule-for-the-pages-within.md)).

```yaml
# a real test: a rule takes a number out of a line of text
pantry:
  rules: [{each: "!has(page.line) || int(page.line.captures('stock=(\\d+)')[0]) <= 10"}]
shelf: {within: pantry, line: "stock=4"}
```

Writing `line: "stock=40"` to `shelf` is refused for `rule`. Writing `line: "no number here"` is refused too, because indexing the empty list of captures is an evaluation error and an error is a refusal.

Three properties of `each` rules are worth knowing.

- **Guarded by the fields they read.** An `each` rule speaks only of pages that have every field it reads off `page`. That is why most `each` rules begin `!has(page.x) ||`, and why a page with no `amount` is not judged by a rule about `amount`.
- **Proven when written.** An `each` rule that is added is tried against every page already within the space, and the write is refused if it fails or cannot be evaluated for any of them ([`law.rule.proven`](../reference/architecture.md#law.rule.proven), [decision 0038](../decisions/0038-a-rule-is-proven-when-written.md)). A rule that could not run lands nowhere.
- **Tighten only.** A member of a space adds rules and cannot remove one ([`law.rule.tighten`](../reference/architecture.md#law.rule.tighten)). Being within one more space only ever tightens.

### Variables

A rule reads six names. A watch reads those and four more.

| Name | In | Meaning |
|---|---|---|
| `page` | rule, watch | The fields of the page as it would be after the write (a watch: the watching page now). Reserved keys are not fields. |
| `space` | rule, watch | The fields handed down by the spaces above, nearest winning. Empty for a page within none. |
| `size` | rule, watch | The byte length of the serialised page. |
| `text` | rule, watch | The body of the page, empty when there is none. |
| `event` | rule, watch | The write being judged or reacted to: `id`, `kind`, `by`, `reason`. |
| `asks` | rule, watch | `asks.spent` and `asks.left` of the page, from its [budget](#budgets-and-limits). |
| `other` | watch | The fields of the page that was just written. |
| `other_text` | watch | Its body. |
| `other_size` | watch | Its byte length. |
| `other_name` | watch | Its name. |

Reading a field that does not exist is an error, and an error in a rule is a refusal that says what to do: `other.zzz does not exist here: test for it first, as has(other.zzz)`. Names are checked when the rule is written, from the shape of the expression, so a rule that reads `foo` is refused as `shape` before it can ever run. The full table, with the `event` fields per context, is in [reference/rules](../reference/rules.md#variables-in-scope).

### Who may write

*Element: [`part.rule.within`](../reference/architecture.md#part.rule.within) and [`law.rule.who`](../reference/architecture.md#law.rule.who).*

A rule can see who is writing. `event.by` is the actor's name. `within(NAME, SPACE)` is true when a page called NAME exists and lies within SPACE, by any path. A name that is not a page is within nothing.

```yaml
# pages/shop.md
rules:
  - each: "event.by == 'owner' || !has(page.price)"   # only the owner writes a price
  - each: "within(event.by, 'staff')"                 # only staff write here
```

Tried against a real vault: the owner, a page within `staff`, writes `price: 3` and it is kept. Another actor writing `price: 4` is refused with `rule: event.by == 'owner' || !has(page.price) (from shop) is false`. A member who leaves `staff` stops being admitted at the next write, because the rule reads the pages as they are, and the answer comes from pages rather than from a list kept beside them. A name is bound to its key by `verify`, so `event.by` is the name the signature carries ([decision 0053](../decisions/0053-a-rule-sees-who-acts-and-a-name-cannot-be-borrowed.md)).

> [!WARNING]
> On a write being judged the commit does not exist yet, so `event.id` is empty text in a rule. It is filled in for a watch.

### The says-why comment

*Element: [`law.rule.says`](../reference/architecture.md#law.rule.says).*

CEL's own comment, `//`, carries what to do instead. When the rule is false, the refusal gives those words where it would have quoted the rule ([decision 0063](../decisions/0063-a-rule-says-why-in-its-own-words.md)).

```yaml
rules:
  - each: "!has(page.cups) || page.cups <= 50 // Sell 50 cups at most."
```

Writing `cups: 80` into the stand gives the refusal `rule: Sell 50 cups at most. (from stand)`. The same line is recorded on the refused commit and shown to a model in the note before its one retry, so a character that is told no is also told what to write instead.

<p align="center"><img src="../assets/figures/refusal.svg" alt="A write of eighty cups meets the rule of the space stand, is turned away with the words of the rule, and is recorded as an empty signed commit that names the reason and the space." width="760"></p>

Example: a refusal is a commit too. The page is unchanged, and the history says who tried, what, and why not.

A `//` inside a text literal, as in `'http://'`, is part of the text. A rule with `//` and no words, or words and no condition, is refused with reason `shape`. Only rules are read this way: in a watch, `//` is an ordinary comment.

### Text functions

The rule language has nine text functions beyond standard CEL. Seven follow the CEL strings extension and two, `captures` and `capturesAll`, are conky's own. Each can be called as a method (`text.split(',')`) or a function (`split(text, ',')`). Positions count characters from zero. Every function is pure, text over 65536 characters is an evaluation error, and so is a result over that length.

| Element | Signature | Gives |
|---|---|---|
| [`split`](#split) | `split(text, sep[, limit])` | list of text |
| [`substring`](#substring) | `substring(text, start[, end])` | text |
| [`indexOf`](#indexof) | `indexOf(text, find[, start])` | whole number |
| [`trim`](#trim) | `trim(text)` | text |
| [`lowerAscii`](#lowerascii) | `lowerAscii(text)` | text |
| [`replace`](#replace) | `replace(text, find, by[, limit])` | text |
| [`join`](#join) | `join(list[, sep])` | text |
| [`captures`](#captures) | `captures(text, pattern)` | list of text |
| [`capturesAll`](#capturesall) | `capturesAll(text, pattern)` | list of text |

#### `split`

*[`part.rule.split`](../reference/architecture.md#part.rule.split). Split text on a separator, with an optional limit on the pieces.*

`'a,b,c'.split(',')` is `['a', 'b', 'c']`. `'hello hello hello'.split(' ', 2)` is `['hello', 'hello hello']`. An empty separator splits into characters. A limit of 0 gives an empty list.

```yaml
rules:
  - page.tags.split(',').size() <= 3 // Keep at most three tags.
```

#### `substring`

*[`part.rule.substring`](../reference/architecture.md#part.rule.substring). Take the characters from a start to an optional end position.*

`'tacocat'.substring(0, 4)` is `'taco'` and `'tacocat'.substring(4)` is `'cat'`. A position out of range is an evaluation error. Together with `indexOf`, `page.line.substring(0, page.line.indexOf('='))` reads the part of `stock=40` before the equals sign: `'stock'`.

#### `indexOf`

*[`part.rule.indexof`](../reference/architecture.md#part.rule.indexof). The position of a substring from an optional start, or -1.*

`'hello mellow'.indexOf('ello', 2)` is `7`, and `'hello'.indexOf('z')` is `-1`. A negative start is an evaluation error. A common use is a test for a word: `page.note.indexOf('Refund') >= 0`.

#### `trim`

*[`part.rule.trim`](../reference/architecture.md#part.rule.trim). Remove leading and trailing whitespace.*

`'  x '.trim()` is `'x'`. Use it before comparing text that a person or a model typed.

#### `lowerAscii`

*[`part.rule.lowerascii`](../reference/architecture.md#part.rule.lowerascii). Lower-case the ASCII letters only.*

`'TacoCÆt'.lowerAscii()` is `'tacocÆt'`: letters outside ASCII are left as they are. `page.next.trim().lowerAscii() == c.lowerAscii()` compares two choices without regard to case.

#### `replace`

*[`part.rule.replace`](../reference/architecture.md#part.rule.replace). Replace occurrences of a substring, with an optional limit.*

`'hello hello'.replace('he', 'we', 1)` is `'wello hello'`. A limit of 0 replaces none. `page.name.lowerAscii().replace(' ', '-')` turns `Ada Lovelace` into `ada-lovelace`, which is also a valid page name.

#### `join`

*[`part.rule.join`](../reference/architecture.md#part.rule.join). Join a list of text with an optional separator.*

`['a', 'b'].join('/')` is `'a/b'`. It is the inverse of `split`, and the way to build a text out of a list of captures: `'**a**'.capturesAll('\\*\\*(.+?)\\*\\*').join('; ')`.

#### `captures`

*[`part.rule.captures`](../reference/architecture.md#part.rule.captures). The groups of the first match of a pattern, else an empty list.*

`'x=1 y=2.5'.captures('x=(\\d+) y=([0-9.]+)')` is `['1', '2.5']`. A pattern with no group gives the whole match, and a pattern that does not match gives `[]`. Indexing `[]` is an error, so a rule that reads a number out of a line also refuses a line that has none. `int(...)` and `double(...)` turn the captured text into a number. The pattern is a Python regular expression of at most 256 characters, and a bad pattern is an evaluation error.

#### `capturesAll`

*[`part.rule.capturesall`](../reference/architecture.md#part.rule.capturesall). The first group of every match of a pattern, else an empty list.*

`'**a** and **b**'.capturesAll('\\*\\*(.+?)\\*\\*')` is `['a', 'b']`, and `'a1 b22'.capturesAll('\\d+')` is `['1', '22']`. It is the function for reading every bold phrase, every number or every link out of a body.

> [!NOTE]
> The CEL standard has `regex.extract` and `regex.extractAll`. They need optional values and carry a namespaced name that cel-python cannot register as a method, so these two stand in until the standard form is needed.

A tenth function, `terms(text)`, reads the vault for the phrases pages are known by, and is described in [reference/rules](../reference/rules.md#functions-that-read-the-vault).

### What an expression costs

An expression is read left to right and stops as soon as its answer is known: `a || b` does not evaluate `b` when `a` is true, and `list.exists(x, ...)` stops at the first item that gives true. A rule over a list costs at most one evaluation of its inner expression per item ([`law.rule.bounded`](../reference/architecture.md#law.rule.bounded)). Two numbers of different kinds, a whole number and one with a fraction, do not mix in arithmetic: write `double(page.steps) - 0.5` ([decision 0062](../decisions/0062-an-order-that-fails-says-so.md)).

## Watches

*Element: [`part.watch`](../reference/architecture.md#part.watch), a page named so that its writes make this page react.*

A watch is the second reflex. Where a rule decides whether a write is kept, a watch decides what happens *because* a write was kept. A page lists watches under `watch`, each entry made of these keys.

| Key | Meaning | Required |
|---|---|---|
| `on` | The page to watch, or a relation: `within`, `link` or `refusal`. | yes |
| `when` | A condition. The entry fires only when it evaluates to the boolean `true`. | yes |
| `set` | A map of field to expression. The values are written to the watching page. | one of `set`, `ask`, `codec` |
| `ask` | A question to a model, whose answer is written back. | one of `set`, `ask`, `codec` |
| `codec` | Copy fields from one page to another by bindings. | one of `set`, `ask`, `codec` |
| `each` | Wraps an entry a space hands down to every page within it. | alone |

An entry with `set`, as the test suite writes it:

```yaml
watch:
  - on: cooler                 # the page watched
    when: other.stock < 10     # a condition
    set:                       # fields to set, each a value expression
      reorder: "true"
```

After a write is committed, the runtime visits every page in order of name. For each entry whose `on` matches and whose `when` is true, it evaluates the `set` values and writes them to the watching page. That reaction:

- is signed by the **watching page's own key**, created on first use;
- carries `Cause`, the id of the commit that triggered it;
- is judged by the same rules as any write, and can be refused;
- triggers, in turn, the pages that watch the watching page.

### `on`: a page

`on: cooler` fires when the page `cooler` is written. `on` may also name the watching page itself, which is what makes a [measure](#measures). A page name is lowercase letters, digits, `-` and `_`, at most 64 characters, and starts with a letter or digit.

### Relations: `on: within`, `link` and `refusal`

*Law: [`law.event.notice`](../reference/architecture.md#law.event.notice).*

A relation names a kind of write rather than a page ([decision 0037](../decisions/0037-a-watch-can-fire-on-a-relation.md), [decision 0039](../decisions/0039-an-event-can-be-noticed.md)).

| `on` | Fires when |
|---|---|
| `within` | Any page within the watching page, at any depth, is written. |
| `link` | A page whose body or text fields contain `[[NAME]]` for the watching page, or use a phrase it is known by in `aka`, is written. |
| `refusal` | A write is refused: to this page, by this page, or to a page within it. |

A page never reacts to its own write through a relation. The three words are reserved, so a page may not be named `within`, `link` or `refusal`: the write is refused for `shape`. `other_name` says which page was written.

```yaml
# a real test: a space counts what is written within it
den:
  count: 0
  watch:
    - on: within
      when: "true"
      set: {count: "page.count + 1"}
```

A refusal is noticed like any other event. In an `on: refusal` entry `event.kind` is `refused`, `event.reason` is the reason on one line, `event.by` is the actor and `other_name` is the page the write was to. The entry says what picks the refusal up, and that is the ladder paradigm in practice:

```yaml
# a real test: refusals are counted with no model call; only the third reaches a model
den:
  refusals: 0
  rules: [{each: "!has(page.amount) || page.amount >= 0"}]
  watch:
    - on: refusal
      when: "event.kind == 'refused'"
      set: {refusals: "page.refusals + 1"}
    - on: refusal
      when: "page.refusals == 3"
      ask: {provider: helper, prompt: "Refusals pile up in the den: ![[den#refusals]]", into: said}
```

Two refusals make no model call. The third calls the model once.

### `when`

`when` must be the boolean `true`. A `when` that fails to evaluate is recorded as a refusal against the watching page with reason `watch`, saying which expression failed and why, and the rest of the reactions go on. `when` reads the watcher's `page`, `space`, `size`, `text` and `asks`, and `other`, `other_text`, `other_size`, `other_name` and `event` for what happened.

### `set`

`set` is a map from a field to an expression, evaluated against the same names as `when`. Values must come out as plain data. If every value equals what the page already has, nothing is written (see [unchanged writes](#unchanged-writes-are-skipped)).

### `ask`

An entry with `ask` puts to a model a question that state cannot answer, and writes the answer back as an ordinary change. `ask` is the only place in this layer where a model is called, and it is bounded by [settling](#settled), the [budget](#budgets-and-limits) and the depth. Its keys, the prompt embeds, the provider order, the retry and the failure modes are specified in [reference/rules](../reference/rules.md#asking-a-model) and [providers](../reference/providers.md). An answer that holds pages is covered in [An answer that is pages](../reference/rules.md#an-answer-that-is-pages).

### `codec`

An entry with `codec` copies fields by a table of bindings. See [The codec reflex](#the-codec-reflex).

### `each`

An entry wrapped as `each: ENTRY` is carried by every page within a space. It is a space's reaction handed down, and is described with [spaces](spaces.md#reactions-handed-down).

### Order

Watchers are visited in order of page name, and the reactions to one reaction finish before the next watcher is visited. The order of commits is therefore the same on every run. A page that watches both `a-first` and `z-last` meets `a-first` first.

### The depth bound

*Stage: [`place.runtime.react`](../reference/architecture.md#place.runtime.react), running reactions after a write, depth first.*

Reactions nest to a depth of 12. A deeper write is refused with reason `cycle`. The test suite makes two pages that each set `n` to the other's `n + 1`, then writes `a: n = 100`. The history gets thirteen writes and one refusal, the refusal being `cycle: reactions nested deeper than 12`, and `verify` still passes. A refusal recorded past the limit tells nobody, so a loop of refusals ends too. The same bound covers asks, answer pages and codec writes.

### Unchanged writes are skipped

*Stage: [`stage.notice.unchanged`](../reference/architecture.md#stage.notice.unchanged).*

A reaction that would leave the watching page unchanged is not written. This is what ends a stable state: a counter that sets itself to its own value does nothing, and a chain of watches comes to rest when the last one has nothing new to say.

### Settled

*Stage: [`stage.notice.settled`](../reference/architecture.md#stage.notice.settled).*

A question is settled only while its recorded answer is still in place. The watching page keeps `<into>_asked`, a digest of the resolved prompt and the answer it got. While the field matches, the same prompt is not asked again, so a loop settles. When another entry or a write has changed the answer, the question is asked again. This makes a reflex of the second kind: the model is paid for once, and the history remembers.

### `event`

*Stage: [`stage.notice.event`](../reference/architecture.md#stage.notice.event). Text: [`stage.notice.text`](../reference/architecture.md#stage.notice.text).*

In a watch, `event.id` is the id of the commit being reacted to. A case can keep it in a field to mark what it has met, then test `page.met != event.id`. `event.kind` is `write` or `refused`, `event.by` is the actor and `event.reason` is empty for a kept write. `text` and `other_text` are the bodies of the watching page and of the page just written, so a watch can read what a page says.

## Measures

*Element: [`kind.measure`](../reference/architecture.md#kind.measure), law [`law.measure.watch`](../reference/architecture.md#law.measure.watch).*

A measure is a page watching itself: an entry whose `on` is the page's own name, with a `set` computed from the page's state. It is not a separate concept ([decision 0008](../decisions/0008-measures-are-self-watches.md)). In a self-watch, `size` and `other_size` are equal.

```yaml
# pages/ledger.md
pressure: 0
state: calm
watch:
  - on: ledger
    when: "true"
    set: {pressure: "size / 400"}
```

The computed value is a commit like any other, so **reading history never evaluates an expression**: the number is already there, with a cause and a date. The test suite writes 100,000 bytes into such a page and the field ends at 250 or more, with no refusal anywhere.

<p align="center"><img src="../assets/figures/measure.svg" alt="A ledger page carries two watch entries on itself: one computes pressure from its size, the other sets a state when pressure passes two, and a third page notices the state. Each step is its own commit." width="760"></p>

Schematic: a measure and the threshold above it. Each yellow-to-mint step is a recorded write.

## Pressure

*Element: [`law.pressure.notice`](../reference/architecture.md#law.pressure.notice), stage [`stage.notice.pressure`](../reference/architecture.md#stage.notice.pressure).*

Pressure is the first use of a measure. A page with no size rule takes a large write, and the self-watch records a rising number as its own commit. A second entry whose `when` reads that number crossing a line sets a state that other pages watch:

```yaml
watch:
  - on: ledger
    when: "true"
    set: {pressure: "size / 400"}
  - on: ledger
    when: "page.pressure >= 2"
    set: {state: "'crowded'"}
```

```yaml
# pages/tidy.md
watch:
  - on: ledger
    when: other.state == 'crowded'
    set: {seen: "true"}
```

Writing a 1,000 byte body to `ledger` gives, in order, the write, `pressure: 2`, `state: crowded` and `tidy.seen: true`, each its own commit with the one before as its `Cause`. The sequence settles in fewer than 12 commits and the second run of the same sequence produces the same number of commits.

Walls stay for what must never happen. Nothing yet acts to relieve pressure: a tidying reflex that shortens a crowded page is not built.

## The codec reflex

*Stage: [`stage.act.codec`](../reference/architecture.md#stage.act.codec), [decision 0071](../decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md).*

A codec is a page of bindings from one tree to another, written once (by a person or by thought) and applied by reflex. The pattern is an adapter: an outside program writes a page of raw readings, and a codec copies the ones a character cares about into a page the character reads.

```yaml
# pages/room-codec.md
kind: codec
bindings:
  - {from: /temp, to: temperature}
  - {from: /humidity, to: wetness}
```

```yaml
# pages/senses.md
temp: 72
humidity: 45
watch:
  - on: senses
    when: "true"
    codec: {from: senses, to: resident, by: room-codec}
```

Writing `temp: 75` to `senses` writes `resident.temperature = 75` and `resident.wetness = 45`. Each binding's `from` is a JSON Pointer into the source page's fields and `to` is a field name on the target. Only bindings whose value differs are written, so a codec settles. The write is one ordinary write by the watching page, with `Cause` set to the commit that fired the entry, `Read` naming the source and `From` naming the codec page, so the history shows which source change drove each copy.

Without `by`, the entry uses the nearest space above the source whose `kind` is `codec`. A pointer that leads nowhere is skipped, and a missing source or codec page does nothing and refuses nothing. A binding cannot compute: values that need computing are computed by a `set` entry on the target afterwards. The complete rules are in [reference/rules](../reference/rules.md#the-codec-reflex).

> [!NOTE]
> [Decision 0071](../decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md) says only bindings whose source changed are re-run, by comparing the page with how it was before the write. The code compares each binding's value with what the *target* already holds, which gives the same writes in the common case. The architecture index still lists [`kind.codec`](../reference/architecture.md#kind.codec) as an idea although the reflex is built.

## Budgets and limits

*Element: [`law.budget.held`](../reference/architecture.md#law.budget.held), [decision 0058](../decisions/0058-a-budget-the-runtime-holds.md), [decision 0070](../decisions/0070-a-space-with-a-budget-hands-asks-down.md).*

Two things keep a reflex finite: the depth bound described above, and the budget. A budget applies to the one reflex that costs money, the `ask`.

```yaml
budget: {asks: 20}
watch:
  - on: ticket
    when: "asks.left > 0"
    ask: {prompt: "Summarise ![[ticket#text]]. ![[scribe#asks]].", into: summary}
```

- **Counted from the history.** An ask is spent when a commit of the page records a model's answer, whether kept or refused, unless it was replayed from the cache. Nothing extra is stored.
- **Refilled by a write.** Writing `budget` again refills it, even to the same value. No clock is involved.
- **Past it, a refusal.** At the limit no model is called and a `limit` refusal is recorded, saying how many asks were allowed.
- **Read by conditions.** `asks.spent` and `asks.left` are available to rules and watches. With no budget, `asks.left` is 1000000.
- **Handed down.** A page with no budget takes the nearest space's, the theatre last. It is a default per member, not a pool.

| Limit | Value | Past it |
|---|---|---|
| Reaction depth | 12 | `cycle` refusal |
| Text and results in a function | 65536 characters | evaluation error |
| Pattern | 256 characters | evaluation error |
| Asks | the budget | `limit` refusal |
| Retries of a refused answer | 1 | the `otherwise` text, or stop |

The full list is in [reference/rules](../reference/rules.md#limits). The law that a space's budget is shared among what is inside it ([`law.spend.conserve`](../reference/architecture.md#law.spend.conserve)) and the one that all background work is metered ([`law.spend.meter`](../reference/architecture.md#law.spend.meter)) are still being built.

## Refusals from this layer

A rule, a watch, a depth or a budget that stops something is a refusal, and a refusal is a commit ([`law.refusal.record`](../reference/architecture.md#law.refusal.record)). The reason starts with one of six words.

| Word | This layer's cause |
|---|---|
| `shape` | An expression that does not parse, or reads a name its place does not have; a malformed `watch`, `rules`, `budget` or codec. |
| `rule` | A rule is false or cannot be evaluated. |
| `cycle` | Reactions nested deeper than 12. |
| `watch` | A `when` or `set` failed to evaluate. Recorded against the watching page. |
| `limit` | A budget is spent, or a bound write went outside its space. |
| `model` | An `ask` could not be answered. |

Every string, in the order they are checked, is in [reference/rules](../reference/rules.md#order-of-judgement).

## Not built

- **Rules that see who signed and how a change arose** ([`part.seal.signer`](../reference/architecture.md#part.seal.signer)), **where content came from** ([`part.rule.origin`](../reference/architecture.md#part.rule.origin)) and **the page as it was** ([`part.rule.was`](../reference/architecture.md#part.rule.was)). A rule can see `event.by`, the name, but not the signature, a model's reading or the fields before the write.
- **A word for "this page itself is written"** in a handed-down entry.
- **A tidying reflex** that relieves pressure.
- **A pool of asks** shared by a space.
- **The model's instruction teaches the `//` form.** The words a model is given for writing pages do not mention it yet.

## Where next

- [Spaces](spaces.md), the layer above: how rules and watches are handed down.
- [Rules and reactions](../reference/rules.md), the exact reference.
- [Examples](../examples/README.md), where these reflexes run inside a story.
