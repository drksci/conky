---
kind: primitive
title: Characters
status: current
date: 2026-11-29
source: maintainers
---

# Characters

> [!NOTE]
> Layer 5 of 6 in the [stack](README.md). It sits on [spaces](spaces.md) and under [the edge](edge.md). Every name used here with a dotted id, such as `part.answer.cache`, is a row of the [architecture index](../reference/architecture.md).

## Overview

A character is a page that can think. Most pages in a vault only hold fields, and the runtime reacts for them. A character page also carries an `ask`: a question for a model, with the answer written back into a field of its own page, or into new pages. Everything around that one idea is in this layer: how the question is assembled from other pages, which model answers and how one is found when none is named, what happens when none answers, how an answer can itself be pages, how a repeated question is paid for once, how a failed call is tried again, and how many times a page may ask at all.

The shortest path to see it work needs no key and no network. A command provider can be any program that reads a prompt on standard input and prints an answer, so a three-line script stands in for a model:

```bash
cat > echo.py <<'EOF'
import sys
print("A short reply to: " + sys.stdin.read().strip()[:40])
EOF
K="$PWD/keys"                                  # an absolute path: keys are made here on first use
conky --keys "$K" init v
export CONKY_COMMAND_ECHO="python3 $PWD/echo.py"
conky --vault v --keys "$K" write helper api=command command=echo --as maya
conky --vault v --keys "$K" write ticket status=new --body "The printer jams." --as maya
conky --vault v --keys "$K" write clerk --as maya \
  'watch=[{on: ticket, when: "true", ask: {provider: helper, into: said, prompt: "Summarise: ![[ticket]]"}}]'
conky --vault v --keys "$K" write ticket status=open --as maya   # the clerk reacts and asks
conky --vault v --keys "$K" read clerk
```

The last command prints the clerk with `said: 'A short reply to: Summarise: The printer jams.'`. In `conky log` the answer is one more signed commit, by `clerk`, caused by the write to `ticket`, with the trailers `Model: helper` and `Read: ticket`. The prompt as it was sent is in the commit message, so the history holds the question beside the answer.

<p align="center"><img src="../assets/figures/asklife.svg" alt="Two rows of boxes. The top row runs from a watch entry firing through the resolved prompt, the settled check, the budget and the cache to the provider. The second row shows the answer being cut, written as a signed write, pages landing, a refused answer asked again once, and reactions following. A dashed branch leads to a plain sentence when no model answers. A dot travels the path." width="760"></p>

Schematic: the life of one ask, from the watch entry that fires to the write that records the answer. The dot follows one question.

## Philosophy

The philosophy of this layer descends from the [philosophy of the stack](README.md) and from the [root philosophy](../philosophy.md). The layers below make a page lively without making it dangerous. This layer is where the liveliness comes from, so each of its choices is a way of keeping thought inside limits that hold.

- **Everything is somebody.** A character has an identity, a voice and a signing key, and nothing a model is shown says whether another page was written by a person or by a model. Every "I" and "you" a model reads is somebody's ([decision 0020](../decisions/0020-everything-is-somebody.md), law `law.embed.anonymous`). The runtime itself is nobody: its lines to a model are told in the third person, as stage directions, and live on one page ([decision 0040](../decisions/0040-the-runtime-narrates-and-pages-speak.md)).
- **A model sees its prompt and nothing else.** There is no hidden context, no tool, no file and no memory except what the prompt embeds. A program that stands in for a model starts in an empty folder with its tools off. The prompt as sent is kept in the commit, so what the model knew is exactly what the history shows.
- **Autonomy inside limits that hold.** A character is free to write pages, rules and reactions, but only inside the space it was given, never a secret or a command, and never more asks than its budget allows. These limits are code the runtime evaluates, so no prompt has to be obeyed ([decision 0029](../decisions/0029-autonomy-inside-limits-that-hold.md), laws `law.answer.pages` and `law.reach.down`).
- **A provider is a page.** Changing a vault's model means editing one page, and a secret is never written to a vault ([decision 0019](../decisions/0019-providers-are-pages.md), law `law.provider.page`). A role is named on a page and a model is met backstage.
- **Thought costs, so pay once and count.** An answer is cached by content and keyed to the moment, so a character answers afresh after a new event but never pays twice for the same one ([decision 0030](../decisions/0030-pay-once.md)). A page may carry a budget of asks, counted from the history ([decision 0058](../decisions/0058-a-budget-the-runtime-holds.md)).
- **It always works.** A missing, failing or absent model lowers the result and says so in the record. It never blocks a write, breaks a vault or stops a run ([decision 0026](../decisions/0026-it-always-works.md), law `law.fallback.always`). The ladder ends in a sentence that needs nothing.
- **Reflexes are free, thought is spent where it counts.** Whatever follows from state is a reflex with no model call, so that thought goes into character, judgement and conversation. Avoiding the model is never the aim.

## Paradigms

These are the habits of thought a developer uses with this layer.

| Habit | What it looks like |
|---|---|
| **Reflex first, think when state cannot answer.** | Write a `set` reaction for anything state can decide. Add an `ask` only for what needs judgement, such as a summary, a choice of words or a decision between unlike things. |
| **Compose the prompt with embeds.** | A prompt is text with `![[page#field]]` in it. To change what a model knows, change which pages the prompt embeds, never the model. To show a character what its space holds, embed `![[space#members]]`. |
| **Name a role, meet a model backstage.** | A watch entry names `provider: helper`. The `helper` page says which model, which effort and which secret. The same vault runs on a hosted model, a local server or a program, by editing one page. |
| **Let an answer be pages, inside a wall.** | With `writes: den`, a character can make notes, characters and rules, and every one lands as its own signed write inside `den`. The wall is code, not instruction. |
| **Budget the thought.** | Give a page, a space or the theatre `budget: {asks: N}`. The runtime counts the asks from the history and refuses past the number. Write the budget again to refill it. |
| **Stand in for the model while building.** | A command provider is a program on the machine, so a stub script drives a whole vault in a test with no network, no key and no cost. Draw a live model only after a step has been walked with the stub. |
| **Assume the model may be absent.** | Write an `otherwise` sentence for every ask whose field a person reads, so an absent model leaves something useful and a later model replaces it. |

## The elements of this layer

Each element below has its own section. The table gives the architecture id, what it is and where it lives in the code.

| Element | Architecture id | Code |
|---|---|---|
| [The character page](#the-character-page) | [`kind.character`](../reference/architecture.md#kind.character) | `conky.vault.Vault._react` |
| [Asking](#asking) | [`slot.ask`](../reference/architecture.md#slot.ask), [`stage.think.ask`](../reference/architecture.md#stage.think.ask), [`flow.ask.model`](../reference/architecture.md#flow.ask.model) | `conky.vault.Vault._ask` |
| [How a prompt is assembled](#how-a-prompt-is-assembled) | [`part.embed`](../reference/architecture.md#part.embed), [`stage.think.context`](../reference/architecture.md#stage.think.context) | `conky.page.resolve_text` |
| [The runtime's voice](#the-runtimes-voice) | [`law.embed.anonymous`](../reference/architecture.md#law.embed.anonymous) | `conky.voice` |
| [Answers that are pages](#answers-that-are-pages) | [`part.answer.format`](../reference/architecture.md#part.answer.format), [`law.answer.pages`](../reference/architecture.md#law.answer.pages), [`stage.act.page`](../reference/architecture.md#stage.act.page), [`flow.ask.pages`](../reference/architecture.md#flow.ask.pages) | `conky.answer`, `conky.vault.Vault._land` |
| [An answer refused is asked again once](#an-answer-refused-is-asked-again-once) | [`stage.think.retry`](../reference/architecture.md#stage.think.retry) | `conky.vault.Vault._ask` |
| [Providers as pages](#providers-as-pages) | [`kind.provider`](../reference/architecture.md#kind.provider), [`slot.shape`](../reference/architecture.md#slot.shape), [`law.provider.page`](../reference/architecture.md#law.provider.page) | `conky.model.provider` |
| [Built-in commands, model and effort](#built-in-commands-model-and-effort) | [`slot.command`](../reference/architecture.md#slot.command), [`slot.command.option`](../reference/architecture.md#slot.command.option) | `conky.model.find_command` |
| [Secrets](#secrets) | [`place.beside.secret`](../reference/architecture.md#place.beside.secret), [`place.beside.command`](../reference/architecture.md#place.beside.command) | `conky.model.find_secret` |
| [Detection](#detection) | [`part.provider.detect`](../reference/architecture.md#part.provider.detect), [`slot.choice`](../reference/architecture.md#slot.choice), [`slot.probe`](../reference/architecture.md#slot.probe), [`place.runtime.detect`](../reference/architecture.md#place.runtime.detect) | `conky.model.detect` |
| [The plain sentence](#the-plain-sentence) | [`place.runtime.plain`](../reference/architecture.md#place.runtime.plain), [`stage.think.provider`](../reference/architecture.md#stage.think.provider), [`law.fallback.always`](../reference/architecture.md#law.fallback.always) | `conky.vault.Vault._plain` |
| [The cache](#the-cache) | [`part.answer.cache`](../reference/architecture.md#part.answer.cache), [`place.beside.cache`](../reference/architecture.md#place.beside.cache) | `conky.cache.Cache` |
| [Retries](#retries) | [`slot.tries`](../reference/architecture.md#slot.tries) | `conky.model.TRIES`, `conky.model.WAITS` |
| [Budgets](#budgets) | [`law.budget.held`](../reference/architecture.md#law.budget.held), [`stage.think.budget`](../reference/architecture.md#stage.think.budget), [`place.runtime.budget`](../reference/architecture.md#place.runtime.budget) | `conky.vault.Vault._budget` |
| [Born with a memory and a sense for what changed](#born-with-a-memory-and-a-sense-for-what-changed) | [`kind.mind`](../reference/architecture.md#kind.mind) | `bench/cards/a-clerk-notices-what-changed.yaml` |
| [Planned parts](#planned-parts) | `part.character.self`, `part.character.face`, `part.pattern.make`, `part.character.habit` | not built |

The words in the table are defined in [vocabulary](../reference/vocabulary.md). The exact specifications are in [providers](../reference/providers.md) and [rules and reactions](../reference/rules.md#asking-a-model).

## The character page

**Architecture:** [`kind.character`](../reference/architecture.md#kind.character), built.

The runtime has no type called character. A character is any page that has `watch` entries or an `ask`, and the word names a way a page is used, not a kind of object ([decision 0020](../decisions/0020-everything-is-somebody.md)). A person can write one by hand, and so can another character.

```markdown
---
within: stand
voice: "Dry and careful, a little weary, and kind to the people at the counter."
said: ""
watch:
  - on: desk
    when: "true"
    ask:
      provider: dear
      into: said
      prompt: |
        You are the clerk at this desk. ![[the-clerk#voice]]
        The desk says: ![[desk]]
---
The clerk at the post-office counter.
```

What makes it somebody is made of plain parts:

| Part of a character | Where it lives |
|---|---|
| A name | The page name: lowercase letters, digits, `-` and `_`, up to 64 characters. |
| A key | A private key beside the vault, made on first use and listed in `keys/allowed_signers`. Every write the character makes is signed with it. |
| A voice | Whatever the author writes. The `voice` field in the example is an ordinary field that the prompt embeds. The runtime reads no field called `voice`. |
| A body of words | The page body, which a prompt may embed, and which the spaces the character lies within may add to with their own words. |
| Reflexes and asks | The `watch` entries. Reflexes (`set`) are free. An `ask` costs a model call. |
| A place | `within`, so the spaces above it hand down rules, context and, when they carry a budget, asks. |

A character cannot change the runtime, only pages ([law `law.runtime.fixed`](../reference/architecture.md#law.runtime.fixed)). It improves the system by writing pages, so every improvement is signed, visible and reversible. A character's temperament, a drawn face and a stable seed are not built: see [planned parts](#planned-parts).

## Asking

**Architecture:** [`slot.ask`](../reference/architecture.md#slot.ask), [`stage.think.ask`](../reference/architecture.md#stage.think.ask), [`flow.ask.model`](../reference/architecture.md#flow.ask.model), built.

An ask is the question a page puts to a model. It comes from two places: an `ask` in a watch entry, which fires when its `when` is true, and the command `conky ask`, which asks once as a named actor. Both build the same `Ask` and run through `Vault._ask`.

### The ask keys

The keys of an ask are `prompt`, `into`, `provider`, `otherwise` and `writes`. The list is the constant `conky.page.ASK_KEYS`, and `tests/test_house.py` holds it equal to [vocabulary](../reference/vocabulary.md#ask-keys).

| Key | Required | Meaning |
|---|---|---|
| `prompt` | Yes | The question, as text. Embeds in it are resolved before it is sent. |
| `into` | One of `into` or `writes` | The field of the asking page that receives the answer's text. Must be non-empty text. |
| `writes` | One of `into` or `writes` | A space the answer may write pages into. It is a page name. See [answers that are pages](#answers-that-are-pages). |
| `provider` | No | The name of a provider page. Without it a model is [detected](#detection). |
| `otherwise` | No | The sentence to write to `into` when no model answers. Embeds in it are resolved. |

An entry has `set`, `ask` or `codec`, never more than one. An `ask` with no `prompt`, with neither `into` nor `writes`, with any other key, or with a value that is not text is refused for `shape` when the page is written, and the reason says what to write ([watch-shape in voice.md](#the-runtimes-voice)). The same check applies to an `ask` inside an `each` entry that a space hands down.

### Asking from the command line

```bash
conky ask PAGE [INTO-FIELD] --prompt TEXT --as ACTOR [--provider PAGE] [--writes SPACE]
```

The command asks once and writes the answer into `INTO-FIELD` of `PAGE`. It needs `INTO-FIELD`, `--writes` or both, and has no `otherwise`. With no model it writes the [plain sentence](#the-plain-sentence), prints it on standard output, prints a one-line hint on standard error and exits 0. The command line is specified in [the command line reference](../reference/cli.md#ask).

### When an ask is skipped

A watch entry that asks can fire many times for the same state. To keep a loop from asking forever, the asking page keeps one more field next to the answer: `<into>_asked`, or `writes_asked` when the entry has no `into`. It holds the SHA-256 digest of the resolved prompt together with the answer it got. When the entry fires again and the field matches the resolved prompt and the answer now in `into`, nothing is asked and nothing is written.

A question is settled only while its answer is still in place. If another write changed `into`, the same prompt is asked again. If an embedded page changed, the resolved prompt changed, so the question is a new one. The plain sentence does not write `<into>_asked`, so a question that got only a sentence stays unsettled, and a later model replaces the sentence ([plain sentence](#the-plain-sentence)). `conky ask` never skips: it asks every time it is run.

### The order of one ask

Reading `Vault._ask` and `Vault._think` in order, one ask does this:

1. If the reaction chain is already deeper than 12, record a `cycle` refusal and stop.
2. Resolve the embeds of `prompt` ([how a prompt is assembled](#how-a-prompt-is-assembled)).
3. With `writes`, put the fixed page instruction in front of the resolved prompt.
4. For a watch entry, skip the ask if its question is already settled.
5. If the page has spent its budget, record a `limit` refusal and stop. No model is called and the cache is not looked at ([budgets](#budgets)).
6. Take the moment: the id of the event that caused the ask, or the latest commit for `conky ask`.
7. If a provider page is named, try it, with [retries](#retries) and the [cache](#the-cache). A failure is recorded once as a `model:` refusal.
8. Try each [detected](#detection) model in order, with the same retries and no refusal recorded.
9. If nothing answered, write the [plain sentence](#the-plain-sentence).
10. Write the answer as a signed write by the asking page, with trailers that record the model, the pages read and the cache. With `writes`, write each page block of the answer in order.
11. If a rule or the shape of the answer refused a write, ask once more with the reason ([asked again once](#an-answer-refused-is-asked-again-once)).

## How a prompt is assembled

**Architecture:** [`part.embed`](../reference/architecture.md#part.embed), [`law.embed.anonymous`](../reference/architecture.md#law.embed.anonymous), [`law.embed.followed`](../reference/architecture.md#law.embed.followed), [`law.embed.context`](../reference/architecture.md#law.embed.context), built. The embed grammar itself is specified in [vault format](../reference/vault.md#pages).

A prompt is text, and a model reads exactly the text that results. Nothing about the page that asked, the vault it lives in or the history behind it is added.

<p align="center"><img src="../assets/figures/prompt.svg" alt="On the left, the prompt as one stack of three parts: stage directions from the runtime, the author's prompt with its embeds replaced by the words they name, and on a second try one line saying why the first answer was turned away. On the right, a table of the five embed forms and a list of what the model is never shown." width="760"></p>

Schematic: what goes into the prompt, what an embed can bring in, and what a model never sees.

### Embeds

An embed is `![[name]]` or `![[name#part]]`. It is replaced by the words it names when the prompt is resolved, and by nothing when what it names is not there.

| Embed | Replaced by |
|---|---|
| `![[page]]` | The body of the page. Nothing when the page does not exist or its body is empty. |
| `![[page#field]]` | The value of one field. Text as it is, a boolean as `true` or `false`, anything else as compact JSON, nothing when the field is absent. |
| `![[space#members]]` | One line for each page within the space, `name: first line of its body`, sorted by name and cut at 20 lines with a line that counts the rest. A space that carries `shows` orders them by its `first` expression and cuts at its `most`. |
| `![[page#context]]` | What the spaces above the page say: for each space with a body, `NAME says:` and the body, nearest space first, at most 5 spaces with a line that counts the rest. The theatre, when it speaks, is always the last block. |
| `![[page#asks]]` | `3 of 5 asks left` for a page that has a budget. For a page with none, the field called `asks` is read as any field. |

An embed inside the text an embed brought in is followed too, to a depth of 3: an embed written in the prompt is at depth 1, one written in the text it brought in is at depth 2, and so on. An embed that would repeat a page and part already being resolved is replaced by a stage direction that says so, and so is one that lies deeper. What was cut is not read, and is not recorded as read.

Embeds read pages as they are now, so a prompt that embeds a page that changed is a different prompt. This is what makes the [settled check](#when-an-ask-is-skipped) work, and what makes a [cache](#the-cache) entry depend on the moment.

### What the model is and is not shown

The model is shown the resolved prompt. Before it, with `writes`, comes the fixed [page instruction](#the-page-instruction). After it, on the one second try, comes the [retry note](#an-answer-refused-is-asked-again-once). That is all.

| Shown | Not shown |
|---|---|
| The words an embed brings in: field values, bodies, member lines, what the spaces say, the count of asks left. | Who wrote any of those words. A person, a character and a model look the same. |
| The page instruction, when the ask has `writes`. | The `Model`, `Model-Name`, `Effort` or provider marks. They stay in the history for people. |
| The retry note, on the second try only. | The vault, its history, its files, its other pages and its keys. |
| Nothing else. | Tools. A command provider starts in an empty folder with its tools off, and the built-in `claude` runs with tools, tool servers, slash commands, settings and session saving off. |

The history records which pages were read. For each distinct page whose words appeared, in order of first use, the commit has one `Read` trailer. `conky log` shows them as `read a, b`.

### The page instruction

When the ask has `writes`, the runtime puts a fixed instruction ahead of the prompt, so the author's own question is the last thing the model reads. It says what the page can keep and where, gives one worked example of a page block, says that a page can carry a rule or a reaction, gives a worked example of an `each` rule on the space, says that the page is shown what the space holds when the prompt embeds `![[space#members]]`, and says that the page cannot write anywhere else. It is built from the same constants that parse the reply, so the example it shows is one the parser accepts.

## The runtime's voice

**Architecture:** [`law.embed.anonymous`](../reference/architecture.md#law.embed.anonymous), built. Code: `src/conky/voice.py` and `src/conky/voice.md`.

The runtime is nobody, so when it has something to say to a model it does not say "I" or "you". It narrates, in the third person, and names pages by name. A model answers in the voice it is spoken to in, so a line written as mechanism ("Your last answer was refused") produced answers written as mechanism. Speech, with its "I" and "you", comes only from pages ([decision 0040](../decisions/0040-the-runtime-narrates-and-pages-speak.md)).

`voice.md` is one page with 43 sections. Each section is a heading and one line, and the line is read by name:

| Function | What it does |
|---|---|
| `voice.line(key, **values)` | Returns the section called `key`, with each word in braces filled from `values`. A literal brace is written doubled. |
| `voice.told(key, **values)` | Returns the same line wrapped in Markdown italics, as a stage direction. |
| `voice.names()` | The names of the sections, which `tests/test_house.py` holds equal to the names the code uses. |

The reader drops the page's frontmatter and the fences around a worked example, and keeps the lines inside the fence. A heading inside a fence is not a heading.

The sections fall into three groups:

| Group | Sections | Wrapped as a stage direction |
|---|---|---|
| What a model is told | `page-keeps`, `page-example`, `page-rule`, `page-each`, `page-each-example`, `page-shown`, `page-limits`, `retry`, `embed-depth`, `embed-loop` | The narrated ones, yes. The two worked examples and `plain` are not. |
| The plain line for a program | `plain` | No. A program takes it as its instructions, as the `--system-prompt` of the built-in `claude`. |
| The sentence of a refusal | `rule-shape`, `rule-words`, `watch-shape`, `each-watch-shape`, `each-watch-ask`, `within-shape`, `within-entry`, `within-repeat`, `breach-several`, `budget-shape`, `budget-spent`, `budget-bound`, `shows-shape`, `shows-most`, `shows-first`, `shows-scores`, `shows-unordered`, `model-shape`, `effort-shape`, `effort-levels`, `effort-not-command`, `aka-shape`, `event-field`, `missing-elsewhere`, `missing-guard`, `missing-unknown`, `members-name`, `context-name`, `theatre-within`, `theatre-name`, `page-header`, `asks-left` | No. The refusal keeps its leading kind word (`rule:`, `shape:`, `limit:`), which code and tests read, and only its sentence is on the page. |

> [!NOTE]
> Not every refusal sentence is on the page yet. Several are written in code: the `model:` reasons built in `model.py` (provider page missing or malformed, secret or command not found, program cannot start, no answer in 120 seconds, exit status, HTTP status, no answer text), the `limit` reasons in `Vault._breach` and `Vault._bind` (page not within the space, page outside the space, a secret or command named, a watch entry that writes outside the space), the plain sentence in `model.plain_sentence`, the `model: no model from <page> answered` line and the cycle line in `vault.py`, and several shape messages in `page.py`. Moving them is not done. This page documents them as they are.

## Answers that are pages

**Architecture:** [`part.answer.format`](../reference/architecture.md#part.answer.format), [`law.answer.pages`](../reference/architecture.md#law.answer.pages), [`stage.act.page`](../reference/architecture.md#stage.act.page), [`stage.act.field`](../reference/architecture.md#stage.act.field), [`place.runtime.bind`](../reference/architecture.md#place.runtime.bind), [`place.runtime.limit`](../reference/architecture.md#place.runtime.limit), [`flow.ask.pages`](../reference/architecture.md#flow.ask.pages), built ([decision 0028](../decisions/0028-a-character-writes-pages.md), [decision 0035](../decisions/0035-a-character-binds-its-own-space.md)). Specified in [rules and reactions](../reference/rules.md#an-answer-that-is-pages).

With `writes`, an answer can hold pages as well as text, so a character can organise itself: make notes, other characters, spaces and rules. The key names a space, and the character may write only inside it.

### The format

The reply is cut into lines. A line that reads exactly `=== page: <name> ===` starts a page and names it. The page is Markdown with frontmatter, as in [vault format](../reference/vault.md#pages), and runs to the next header line or to a line that reads exactly `=== end ===`. Text before the first header, and text after an end line, is the plain answer.

```text
The note is made.
=== page: parcel ===
---
within: den
shelf: 12
---
Mrs Okafor's parcel is on shelf 12.
=== end ===
```

The plain answer, `The note is made.`, goes to `into`, or the empty string when there is none. The block becomes a page named `parcel`. `conky.answer.split(reply)` returns the plain text and the list of blocks, each with its name, its text and what was wrong with its header, if anything. A header whose name is not a valid page name is a block with a problem, and it becomes a `shape` refusal that says how a header is written ([page-header](#the-runtimes-voice)). The constants `HEADER` and `END` in `answer.py` are the ones both the parser and the page instruction use.

### How the pages are applied

The answer text is written first, as any ask is. If that write held, each block is applied in order as an ordinary write, one commit per page, by the actor that asked and so signed by its key. Each carries `Cause`, the id of the commit of the answer. A block sets the keys its frontmatter names, and its body replaces the body when it has any. A key it leaves out stays as it was, so a page can change its own `watch` and keep its `within`. If the answer write was refused, nothing is applied.

### The limits

Each limit is enforced by the runtime and none depends on the prompt:

1. A page must lie within the named space after the write, and a page that already exists must lie within it before as well, so an answer cannot take hold of a page outside the wall by naming it.
2. The space page itself is outside, with one exception: a block that names it may hold `rules`, `watch` or both and nothing else. The entries are added to what the space has, never replacing them, and are judged like any write. An added reaction that asks is accepted only when the space has a budget to hand down ([budgets](#budgets), [decision 0070](../decisions/0070-a-space-with-a-budget-hands-asks-down.md)).
3. Every write is judged by the rules of every space involved, exactly as any write is. A rule a character adds to a space it made binds the writes that follow.
4. A page written by an answer may not carry `secret` or `command`, and may not set `budget`. Those stay with the person who sets the provider up.
5. A watch entry on a page written by an answer may not write into a space outside the named space, so a character cannot widen its reach by rewriting a `writes` value.
6. Each page is written one level deeper than the answer, and the cap of 12 applies as to any chain of reactions. A page whose entry asks again and writes pages whose entries ask again stops with a `cycle` refusal.
7. A malformed block is one recorded `shape` refusal that says what was wrong. The blocks before and after it still apply.

When no model answers, the plain sentence goes to `into` and no pages are written. An ask with `writes` and no `into` has nowhere to put the sentence, so the failure is one `model` refusal.

## An answer refused is asked again once

**Architecture:** [`stage.think.retry`](../reference/architecture.md#stage.think.retry), built ([decision 0067](../decisions/0067-an-answer-refused-for-its-shape-is-asked-again.md)).

A refusal says what to write instead, and a model that is shown the reason can often do it. When a rule refuses the write of an answer, or the answer is refused for its shape, whether in the write to `into` or in a page block it holds, the same question is sent once more. The second prompt is the first, a blank line, and one stage direction from the `retry` section of `voice.md`:

```text
*clerk's last answer was turned away: rule: page.said.size() <= 5 (from desk) is false.
clerk may answer again so that it holds.*
```

The history of a retried answer reads in this order: the write that triggered the entry, the refusal of the first answer, then the second answer, whose `Cause` is the refusal. The second prompt differs from the first, so it is a different moment for the [cache](#the-cache) and never hits the first answer. The `<into>_asked` field holds the digest of the entry's own prompt, so the question settles as if it had been asked once.

The retry is one, and no more:

- A second refusal for a rule or its shape writes the entry's `otherwise` text to `into`, as an ordinary write that the rules judge. When that is refused it is recorded and the asking stops.
- With no `otherwise` text, or no `into`, the asking stops with the second refusal recorded, and the field keeps its value.
- A refusal for `limit`, `cycle` or `model` is not asked again. Neither is a failure to ask.
- The second ask is an ordinary ask. A [budget](#budgets) counts it and, when spent, stops it with a `limit` refusal.

`tests/test_retry.py` and `tests/test_asked_again.py` hold these properties with stand-in programs. Whether a live small model does better on the second try is not measured.

## Providers as pages

**Architecture:** [`kind.provider`](../reference/architecture.md#kind.provider), [`slot.shape`](../reference/architecture.md#slot.shape), [`law.provider.page`](../reference/architecture.md#law.provider.page), [`place.page.known`](../reference/architecture.md#place.page.known), built ([decision 0019](../decisions/0019-providers-are-pages.md), [decision 0024](../decisions/0024-a-model-is-reached-by-a-key-or-a-local-program.md)). Every field is specified in [providers](../reference/providers.md#the-provider-page).

A provider page says how to reach a model. It is an ordinary page, so rules constrain it like any page, a space can allow only approved model names, and its history says who changed the model and when.

```yaml
---
api: anthropic
url: https://api.anthropic.com/v1/messages
model: claude-sonnet-5-5
secret: anthropic
max_tokens: 400
---
```

There are three shapes. The field `api` names one:

| `api` | Reaches | Needs |
|---|---|---|
| `openai` | The chat completions format, used by most hosted services and local servers. | `url`, `model`, optionally `secret` and `max_tokens`. |
| `anthropic` | The Anthropic messages format. | `url`, `model`, optionally `secret` and `max_tokens` (1024 when absent). |
| `command` | A program on the machine. | `command`, optionally `model` and `effort`. |

For `openai` and `anthropic`, one POST with a JSON body is sent per try. The prompt is one user message, with no system prompt or tools, and nothing streams. The request times out after 60 seconds. The answer is read from `choices[0].message.content` for `openai` and from the first `text` block of `content` for `anthropic`, and the token counts from `usage` when the service reports them.

For `command`, the page names a program, never a command line. The prompt goes to the program's standard input, the answer is its standard output with trailing white space trimmed, and the call times out after 120 seconds. The program and its arguments come from outside the vault ([secrets](#secrets)), so a vault cannot make a machine run anything.

A page that is missing, or a field that is malformed, is recorded as a refusal whose reason starts `model:` and names the field to correct. The provider page is checked in part when it is written (`model`, `effort` and the `api` of an `effort`) and in the rest when it is asked.

> [!TIP]
> The fastest provider for a test is a stub: `CONKY_COMMAND_STAND='python3 stand.py'` with a page of `api: command` and `command: stand`. `tests/test_pages.py` has a `Stand` that does this with an HTTP server, and the benchmark cards use a command stand-in. Name the stub `stub` or `stand` where it is defined, and say so there.

## Built-in commands, model and effort

**Architecture:** [`slot.command`](../reference/architecture.md#slot.command), [`slot.command.option`](../reference/architecture.md#slot.command.option), built ([decision 0065](../decisions/0065-a-command-provider-page-names-its-model-and-effort.md)). Specified in [providers](../reference/providers.md#command).

Two command names are built in and need no setup when the program is on the PATH:

| Name | Started as | Model | Effort |
|---|---|---|---|
| `claude` | `claude -p --tools "" --strict-mcp-config --disable-slash-commands --no-session-persistence --setting-sources "" --system-prompt <plain line>` | `--model` with the page's `model`, else `ANTHROPIC_DEFAULT_MODEL` (`claude-sonnet-5-5`). | `--effort` with `low`, `medium`, `high`, `xhigh` or `max`. |
| `codex` | `codex exec` | Not passed. | None accepted. An `effort` on a `codex` page is a `model:` failure that says to remove it. |

A command given through the environment (`CONKY_COMMAND_<NAME>`) or a file (`<name>.command` in the key directory) wins over the built-in. It is split into words with shell quoting and run directly, never through a shell, so whoever sets one is responsible for switching its tools off.

Every command provider is started in an empty temporary folder, so the program finds no project files or instructions where it starts. Two variables are set for that one process: `CONKY_ASK_MODEL`, the page's `model`, and `CONKY_ASK_EFFORT`, the page's `effort`, each only when the page names one. A wrapper that is given no option for either reads them. Two provider pages that name two models or two efforts are answered by two different runs, so a cheap page and a dear one answer in one vault in one run.

The commit of an answer records `Model` as the provider page's name, `Model-Name` as the model passed to a built-in `claude` or else the page's model or the command name, and `Effort` when the page named one. A command provider reports no token counts, so `Tokens-In` and `Tokens-Out` are left out.

## Secrets

**Architecture:** [`place.beside.secret`](../reference/architecture.md#place.beside.secret), [`place.beside.command`](../reference/architecture.md#place.beside.command), built. Specified in [providers](../reference/providers.md#secrets).

A secret is looked up by name, and its name is all a provider page holds. In order:

1. The environment variable `CONKY_SECRET_<NAME>`, with the name in upper case.
2. The file `<name>.secret` in the key directory (`--keys`, default `~/.conky/keys`), with surrounding white space trimmed.

The secret never enters the vault: not a page, a trailer, a commit message or a refusal. A cloned vault carries no secret and verifies and reads without one ([law `law.vault.travel`](../reference/architecture.md#law.vault.travel)). If a secret cannot be found, the question is refused with a reason that names both places. A key directory that does not exist means no secret, not an error. The detected `anthropic` and `openai` choices read their key straight from `ANTHROPIC_API_KEY` and `OPENAI_API_KEY`, so it is never copied anywhere.

The same rule keeps a character out of the provider's secrets: a page written by an answer may not carry `secret` or `command`, and `marionette.md` refuses a key whose name looks like a secret ([the theatre](edge.md#the-theatre-and-marionette)).

## Detection

**Architecture:** [`part.provider.detect`](../reference/architecture.md#part.provider.detect), [`slot.choice`](../reference/architecture.md#slot.choice), [`slot.probe`](../reference/architecture.md#slot.probe), [`place.runtime.detect`](../reference/architecture.md#place.runtime.detect), built ([decision 0026](../decisions/0026-it-always-works.md)). Specified in [providers](../reference/providers.md#detection).

When an ask names no provider, the runtime detects the models the environment offers, from the environment and the PATH alone. It never reads the vault. The order is:

1. `CONKY_PROVIDER`, when it is `anthropic`, `openai`, `claude` or `codex`: that choice goes first, if it is available. `none` turns detection off, so it lists nothing. Any other value is ignored with a note that `conky model` shows.
2. `ANTHROPIC_API_KEY` set: the `anthropic` shape against `https://api.anthropic.com/v1/messages`, with `CONKY_MODEL` or else `claude-sonnet-5-5`.
3. `OPENAI_API_KEY` set and `CONKY_MODEL` set: the `openai` shape against `https://api.openai.com/v1/chat/completions`. No default OpenAI model is verified, so without `CONKY_MODEL` this step is skipped and `conky model` says why.
4. `claude` on the PATH: the built-in `claude` command.
5. `codex` on the PATH: the built-in `codex` command.

A detected answer records `Model` as `detected:<kind>`, for example `detected:claude`. `conky model` prints the order that applies now and calls nothing, then prints what the machine offers: a read-only look that asks only whether `ANTHROPIC_API_KEY` or `OPENAI_API_KEY` is set (by name, never the value), whether `claude`, `codex`, `llm`, `ollama`, `bwrap`, `docker` or `podman` is on the PATH, whether `CLAUDECODE` is set, and whether `127.0.0.1:11434` answers within 0.3 seconds. The look installs nothing, starts nothing, sends nothing off the machine and writes no file. `llm`, `ollama` and the sandbox programs are shown as found and are not used.

## The plain sentence

**Architecture:** [`place.runtime.plain`](../reference/architecture.md#place.runtime.plain), [`stage.think.provider`](../reference/architecture.md#stage.think.provider), [`law.fallback.always`](../reference/architecture.md#law.fallback.always), built. Tested in `tests/test_command.py` and `tests/test_model.py`.

Asking never blocks work. The runtime tries models in a stated order and ends with one that needs nothing:

<p align="center"><img src="../assets/figures/fallback.svg" alt="A vertical ladder of six rungs. A named provider page is tried first, up to three times. Then four detected models are tried in order: an Anthropic key, an OpenAI key with a model name, the claude program and the codex program. The last rung is a plain sentence that needs nothing and always works. A dot walks down the ladder." width="760"></p>

Schematic: the fallback ladder. Each rung is tried only when the one above did not answer.

| Case | What happens |
|---|---|
| A named provider page answers | Its answer is written. Detection is not used. |
| A named provider page fails: page missing or malformed, secret or command not found, network error, timeout, non-zero exit, empty answer | A `model:` refusal is recorded after its last failed try. Then the detected models are tried in order. |
| No provider is named and a detected model fails | The next detected model is tried. Nothing is recorded for the failed one. |
| Every model failed, or none is available (nothing configured, no key, no client on the PATH, or `CONKY_PROVIDER=none`) | A plain sentence is written to `into`. |

`CONKY_PROVIDER=none` turns off detection only. A provider page that an ask names is still tried.

The sentence is the entry's `otherwise` text with embeds resolved, when the entry has one. Otherwise it is the built-in sentence, `No model was around to answer "<question>", so <page> keeps this line in <field> until one is.` The question is the resolved prompt on one line, cut to 60 characters at a word boundary with `...` when longer. The sentence is an ordinary signed write with the trailer `Model: none`, the resolved prompt as the commit body and the usual `Read` trailers, and no `Model-Name`.

The field `<into>_asked` is not written, so the question is not settled. The next time the entry fires and a model is available, it is asked for real and the answer replaces the sentence. A reaction that would write the sentence the page already holds writes nothing. An ask with no `into` has nowhere to put a sentence, so the failure is recorded as one `model:` refusal and no page is written.

## The cache

**Architecture:** [`part.answer.cache`](../reference/architecture.md#part.answer.cache), [`place.beside.cache`](../reference/architecture.md#place.beside.cache), built ([decision 0030](../decisions/0030-pay-once.md), [decision 0017](../decisions/0017-derived-data.md)). Specified in [providers](../reference/providers.md#cache). Code: `src/conky/cache.py`, `tests/test_cache.py`.

A question is paid for once. Before a provider is called, the runtime looks for the answer in a cache of costly answers. The cache is derived data: it lives in `~/.conky/cache` beside the keys, never inside a vault and never in its history, and it can be deleted at any time. A vault verifies and behaves the same without it, and only the cost of asking again changes.

### The key

The key of an entry is the hash of the provider's shape, its `url` or command name, its `model`, its `effort` when it names one, the most tokens it may write (1024 for `anthropic` when the page sets none), the whole prompt as sent, and the cause of the question: the commit that made a watch entry react, or for `conky ask` the latest commit of the vault. Each part is length-prefixed, so no two lists of parts collide.

The page's name and the secret's name are not in the key. Because the cause is in it, the same words asked after a new event are asked afresh, and a character does not repeat itself. The same question for the same event, as in a retry after a crash, a replay or a test, is not paid for twice. The plain sentence and a failed call are never cached. A retried prompt differs from the first, so it never hits the first answer.

A commit made from a hit has the usual trailers and one more, `Cache: hit`. It has no `Tokens-In` or `Tokens-Out`, since nothing was spent, so a sum of the token trailers over a history is what was spent.

### Modes

| Mode | Reads | Writes | Use |
|---|---|---|---|
| `on` | Yes | Yes | The default. |
| `off` | No | No | Always call. |
| `refresh` | No | Yes | Ignore existing entries and keep the new answers. |
| `only` | Yes | No | Never call a provider. A miss falls through the ladder to the plain sentence. |

The mode is `--cache-mode` or `CONKY_CACHE`, and an unknown value says what to use. The directory is `--cache-dir` or `CONKY_CACHE_DIR`, then the `cache` key of `marionette.md`, then `~/.conky/cache`. `CONKY_CACHE_MAX` is the most megabytes to keep (default 64).

An entry is a JSON file named by its hash. A write is atomic, and an entry that cannot be read is a miss that the next live call replaces. When the cache is over its bound, the oldest entries go first, a hit renews an entry, and the newest entry stays even when it alone is over the bound. A cache that cannot be written is skipped. `conky cache` shows the entries, their size and the mode, and `conky cache clear` empties it.

> [!NOTE]
> In mode `only`, a miss for a named provider is not silent. The try counts as a failure to answer, so one refusal `model: no model from <page> answered: all tries failed` is recorded before the detected models, which also miss, and the plain sentence is written. The provider is never called.

## Retries

**Architecture:** [`slot.tries`](../reference/architecture.md#slot.tries), [`stage.think.provider`](../reference/architecture.md#stage.think.provider), built ([decision 0069](../decisions/0069-a-failed-provider-is-asked-again.md)). Specified in [providers](../reference/providers.md#when-a-provider-fails). Code: `conky.model.TRIES`, `conky.model.WAITS`, `Vault._try_provider`. Tests: `tests/test_asked_again.py`.

A provider that fails for a passing reason is asked again. A failure is passing when it is the provider's own and may succeed later. Each provider, named or detected, is tried up to `TRIES` (3) times, with `WAITS` (2 seconds before the second try, 8 seconds before the third) slept in the runtime, never in a rule, a measure or a watch expression, which stay pure. The waits are the same in every run, with no randomness.

| Failure | Passing | Retried |
|---|---|---|
| A command exits non-zero | Yes | Yes |
| A command prints no answer | Yes | Yes |
| HTTP: the service is unreachable, or the request times out | Yes | Yes |
| HTTP 408, 429 and 5xx | Yes | Yes |
| A command runs longer than 120 seconds | No | No |
| A program that cannot be started, a command not set up, a secret not found | No | No |
| A provider page that is missing or malformed | No | No |
| A reply that is not JSON, or has no answer text | No | No |
| HTTP 4xx other than 408 and 429 | No | No |

> [!IMPORTANT]
> A timeout is retried for a service and not for a program. An HTTP request that times out surfaces as an operating-system error, which `model.ask` treats as unreachable and so as passing: it is tried again, up to `TRIES`. A command that runs past `COMMAND_TIMEOUT` raises a `ModelError` that is not passing, so it is not tried again. The reason for the second is that it has already spent its whole wait, and three of them would hold a character for six minutes.

The moment of the question is taken once, before the first try, so a try that answers is cached under the key a replay of the same event looks up. A failed try is never cached and is not an ask under a budget, because it records no answer. For a named provider, one `model:` refusal is recorded after its last failed try, with the reason of the last failure. A failed try of a detected choice is not recorded. The constants are set to zero by the test fixture, so no test sleeps.

## Budgets

**Architecture:** [`law.budget.held`](../reference/architecture.md#law.budget.held), [`stage.think.budget`](../reference/architecture.md#stage.think.budget), [`place.runtime.budget`](../reference/architecture.md#place.runtime.budget), built ([decision 0058](../decisions/0058-a-budget-the-runtime-holds.md), [decision 0070](../decisions/0070-a-space-with-a-budget-hands-asks-down.md)). Specified in [rules and reactions](../reference/rules.md#a-budget). Tests: `tests/test_budget.py`.

A page may carry `budget: {asks: 5}`, the most times it may ask a model since the budget was last written. The only key is `asks`, a whole number of zero or more.

- **Counted from the history.** An ask is spent when a commit of the page, kept or refused, records a model's answer: a `Model` trailer that is not `none`, and no `Cache` trailer. An answer refused for a rule or its shape is spent, and so is the ask repeated after it. A replayed answer, a plain sentence, a failed provider and a `limit` refusal are not spent. Nothing is stored for the count.
- **Refilled by a write.** The count starts again at the last write that set `budget`, on the page or on the space that holds the budget it lives under, even to the same value. Such a write carries the `Budget` trailer. No clock is involved.
- **Past it, a refusal.** When the asks spent reach `asks`, no model is called and the cache is not looked at. A `limit` refusal is recorded on the page and says how many asks were allowed and that writing the budget again refills it. An entry with `on: refusal` hears it like any refusal.
- **Handed down.** A page with no budget of its own takes that of the nearest space above it that has one, the theatre last. The budget of a space is a default for each member, not a pool: two members of a space with `asks: 1` ask once each. A shared pool is not built (`law.spend.conserve` is planned).
- **Handed-down asks.** A space that has a budget, its own or inherited, may carry `each` watch entries that ask, and a member carries one only when it has a budget too. A space without a budget is refused for `limit` when it is written with such an entry. The check is made when the entries are collected for a page.
- **Read.** A condition reads `asks.spent` and `asks.left`. With no budget they are 0 and 1000000. A prompt embeds `![[page#asks]]`, which says `3 of 5 asks left`.
- **Not lowered by an answer.** An answer may not set `budget` on a page it writes.

```yaml
budget: {asks: 20}
watch:
  - on: ticket
    when: "asks.left > 0"
    ask: {prompt: "Summarise ![[ticket#text]]. ![[scribe#asks]].", into: summary}
```

## Born with a memory and a sense for what changed

**Architecture:** [`kind.mind`](../reference/architecture.md#kind.mind), building ([decision 0066](../decisions/0066-a-character-is-born-with-a-memory-and-a-sense-for-what-changed.md)). Evidence: `bench/cards/a-clerk-notices-what-changed.yaml` and `tests/test_notices.py`.

A character can be given a memory and a sense for what changed with pages alone, and the runtime adds nothing. The card `a-clerk-notices-what-changed` is the worked example. Its clerk answers each moment at its desk in a fresh call and is told nothing about remembering or noticing. Two pages born within it do that for it, each asking a small model at a low effort, each under a budget.

| Page | What it does | Budget |
|---|---|---|
| `the-clerk` | The character. Its prompt embeds `front-of-mind` and the desk, and holds no word about keeping or noticing. | The theatre's, if any. |
| `memory` | Watches the clerk's answer and writes pages of its own into `book`, with `writes: book`, in the clerk's voice. | `asks: 7` |
| `noticing` | Watches the desk and writes only its own field: one sentence when what is in front of the clerk differs from what it knew, or the word `nothing`. A second entry, a reflex, empties the field on `nothing`. | `asks: 5` |
| `book` | The space of kept pages. It carries `shows`, so what bears most on the moment comes first, and `budget: {asks: 0}`, handed down to every page within it, so a kept page cannot ask. | `asks: 0` |
| `front-of-mind` | The one page the clerk's prompt embeds, gathering what the others wrote. | none |

The properties worth reading in the card:

- **The wall is `writes: book`.** The memory can only write pages within `book`, so it cannot touch the clerk or the desk.
- **The clerk is told nothing of how.** A test reads the prompt as the program received it and finds no word of keeping or noticing. The `Read` trailers name the pages, so the history shows what the clerk read.
- **One character and a prompt is a complete starting state.** The pages that ask lie within the character and are born with it.
- **Cost is bounded and recorded.** Fifteen calls in all for five moments, each a signed commit, metered by the budgets.

> [!WARNING]
> Two limits are stated in the decision. The pages that must act on a write before the character are named to sort before it, because reactions to one write are visited in order of page name, so a character born under another name keeps working only if its pages sort before it. And the card has not been drawn with a live model: the walls were walked with stand-in programs only, so whether a small model judges a parcel worth a page is unmeasured. "What bears most comes first" is built. "Unused things sink" is not, because a `first` expression cannot read how often a page was shown.

## Planned parts

These are planned or ideas. Nothing in this layer's code reads them, and each states what it would add.

| Id | What | State |
|---|---|---|
| [`part.character.self`](../reference/architecture.md#part.character.self) | A seed, a face, a temperament and a voice for every page, so a character is lively from its first write. Today a voice is a field that a prompt embeds. | planned, R23 |
| [`part.character.face`](../reference/architecture.md#part.character.face) | A fixed phrase per page, a stable identifier and a drawn face. | planned, R23 |
| [`part.pattern.make`](../reference/architecture.md#part.pattern.make) | A pattern maker, so domain structures are made on demand from worked examples and never built in. | planned, R6 |
| [`part.character.habit`](../reference/architecture.md#part.character.habit) | A kept conclusion on a page: when a guard holds, then a response, because of a source, expecting what should follow. | idea |
| [`kind.mind`](../reference/architecture.md#kind.mind) | Doubt, curiosity, tidying and orientation, each a budgeted model page. The memory and noticing pages above are its first two. | building, R17 |
| [`kind.router`](../reference/architecture.md#kind.router) | A page that orders the providers a space may use from cheapest up, with the recorded outcome that sends a question to the next. | idea, R34 |
| [`kind.reviewer`](../reference/architecture.md#kind.reviewer) | A model page that reads a proposed change and writes a signed verdict page, which a rule counts. | idea, R35 |
| [`kind.taste`](../reference/architecture.md#kind.taste) | How a vault looks and sounds, kept at the top space. | planned, R23 |
| [`kind.gatekeeper`](../reference/architecture.md#kind.gatekeeper) | A page a space names to answer a request for permission. | planned, R14 |

Streaming a model's answer to a person while it arrives ([`part.screen.live`](../reference/architecture.md#part.screen.live)) belongs to [the edge](edge.md#planned-parts).

## What to read next

- [providers](../reference/providers.md) and [connectors](../reference/connectors.md) for the exact lookup.
- [rules and reactions](../reference/rules.md#asking-a-model) for the asking rules and the refusal reasons.
- [Spaces](spaces.md), the layer below, for what a space hands down to a character.
- [The edge](edge.md), the layer above, for the connectors that give a character eyes and hands.
- [The examples](../examples/README.md) for whole systems that use characters, such as [the Sims](../examples/sims.md).
