---
kind: reference
title: Playbooks
status: current
date: 2026-11-29
source: maintainers
---

# Playbooks

## Overview

A playbook is a short scenario in YAML that runs as a test. It lists some starting pages, then steps in order: a write, what the stand-in model will say next, and what must be true now. One runner, `tests/playbook.py`, plays every file in `tests/playbooks/`, and `tests/test_playbooks.py` turns each file into one test. Nothing in a playbook reaches a live model. The same file becomes a paid trial, called a card, when a step says `live` ([cards](#cards)).

<p align="center"><img src="../assets/figures/playbook.svg" alt="A playbook: starting pages written first by alice, then three kinds of step in order, a write, a says and an expect, played against a fresh vault, with a verdict that names the playbook, the step, what was expected and what was found." width="760"></p>

Schematic: steps run in order against a fresh vault. A failed expect names the playbook and the step.

### Your first playbook

Save this as `tests/playbooks/a-rule-on-a-space-refuses-a-character.yaml`. The name of the file is the name of the test, so make it a sentence that states what is true.

```yaml
# An `each` rule on a space refuses a page one of its characters tries to write.
pages:
  camp:
    rules: [{each: "!has(page.cups) || page.cups >= 0"}]
  scout:
    within: camp
steps:
  - write: {page: store, actor: scout, fields: {within: camp, cups: -1}}
  - expect: {refused: rule, missing: [store]}
  - write: {page: store, actor: scout, fields: {within: camp, cups: 3}}
  - expect: {exists: [store], fields: {store.cups: 3}, verify: true}
```

Run it:

```bash
pytest -q tests/test_playbooks.py -k "a-rule-on-a-space"
```

```text
.                                                                        [100%]
1 passed, 67 deselected in 0.25s
```

Change `refused: rule` to `refused: shape` and run it again. The message says exactly what differed:

```text
tests.playbook.Failed: a-rule-on-a-space-refuses-a-character, step 2: last write refused with: expected 'shape', found 'rule'
```

## Philosophy

A playbook is the [evidence tenet](../philosophy.md#evidence-not-scripts) in its smallest form. Every law lands with a test that fails when the law is removed, and a playbook says it as a scenario instead of as Python: the pages that exist, the thing that happens, the thing that must follow. Because pages are the whole state, a scenario is only data. The same data runs for free with a stand-in model, and for money with a real one, so one language covers the test and the measurement The stand-in is named `stand`, and it says what it is where it is defined, so it is never passed off as a real model. The [paradigms page](../paradigms.md) lists the mental models behind this.

## Paradigms

| Paradigm | In a playbook |
|---|---|
| Pages are the state | The starting state is a map of page names to fields. There is nothing else to set up. |
| A step is one event | Each step is a write, a canned model answer, or a check. Reactions, refusals and answers then happen by the same write path as anywhere. |
| Expect the property, not the string | A check names a field, a page's existence, a refusal's kind or a count of model calls. The `refused` check compares the word before the first colon of the reason, so a rewording of the message does not break it. |
| The stand-in is a program | A `says` step does not mock a function. It writes the text that a small local program prints when the vault asks a provider page, so the whole ask path runs. |

## The file

A playbook is a YAML mapping with two keys read by the runner, `pages` and `steps`. Other top-level keys belong to cards and are ignored by the runner ([cards](#cards)).

| Key | Meaning |
|---|---|
| `pages` | Starting pages: each a name with its fields, written first, in order, by the actor `alice` at a fixed instant. Reserved keys (`within`, `rules`, `watch`, `budget`) work as in any write. A starting page that is refused fails the playbook with `starting page <name> was refused: <reason>`. |
| `steps` | A list. Each step is a mapping with exactly one key: `write`, `says` or `expect`. Any other key fails the playbook with `unknown step '<key>', use one of ('write', 'says', 'expect')`. |

A page named `helper` with `{api: command, command: stand}` is a provider page that reaches the stand-in model. The test sets the environment variable `CONKY_COMMAND_STAND` to the stand-in program, so a watch entry with `ask: {provider: helper, ...}` calls it.

### write

```yaml
- write: {page: store, actor: scout, fields: {within: camp, cups: -1}, body: "text"}
```

| Key | Meaning |
|---|---|
| `page` | The page to write. Required. |
| `actor` | Who writes it. Default `alice`. |
| `fields` | The fields to set. Default none. |
| `body` | The body. Left alone if absent. |
| `each_ruled` | A space name. The page is written once into each page within that space that carries an `each` rule, with `within` set to that page, and the loop stops at the first refusal. It lets a card try a page where a model chose to place its rule. If no page within the space carries an `each` rule, nothing is written. |

The write is made, and may be refused. The result is kept so the next `refused` check can read it. A write step uses the same keys as a [demo example](cli.md#demo).

### says

```yaml
- says: "Close the till for tonight."
```

The text that the stand-in model prints the next time it is asked. It may hold pages, written as an answer does ([an answer that is pages](rules.md#an-answer-that-is-pages)):

```yaml
- says: |
    === page: payments ===
    ---
    within: den
    rules:
      - each: "page.amount <= space.cash - 20"
    ---
    Every payment leaves 20 in cash.
```

The stand-in prints that text for every ask until a later `says` changes it. A `{n}` in the text is replaced by the number of questions asked so far. `says: live` is not for tests: the runner fails with `says: live asks a real model, which a playbook test never does: run this file as a card, python -m bench.cards <path> --draws 1`.

### expect

```yaml
- expect: {refused: rule, missing: [store], fields: {camp.cups: 3}, model_calls: 0, verify: true}
```

An `expect` step holds any number of checks, all against the vault as it is now. A failed check raises `<playbook>, step <n>: <what was expected, what was found>` for the first one that failed. The checks:

| Check | Holds when |
|---|---|
| `fields` | Each `page.field: value` is equal to the stored field. The name splits at the first dot. |
| `exists`, `missing` | Each page in the list is, or is not, a file. |
| `refused` | The last write was refused, with a reason that starts with this word before the first colon (`rule`, `shape`, `limit`, `model`, `cycle`, `watch`). A write that was kept counts as not refused. |
| `model_calls` | The stand-in model has been asked this many times in all. |
| `model_commits` | This many commits in the history carry a `Model` trailer. |
| `verify` | Runs `Vault.verify`, which raises if the vault does not verify. The value is not read, so write `true`. |
| `rules` | Each `page: n` holds when the page carries at least `n` rules that parse, plain or `each`. |
| `each_rules` | Each `space: n` holds when the space, or the pages within it at any depth, carry at least `n` `each` rules that parse. |
| `within_fields` | Each `space: {field: pattern}` holds when some page within the space has the field matching the regular expression. |
| `answer` | Each `page.field: pattern` holds when the field, as text, matches the regular expression (an absent field is the empty text). |
| `judged` | A list of checks a judge model answers. Only a card runs them ([judged checks](#judged-checks)). A playbook test that holds `judged` fails and says to run it as a card. |

An unknown check is reported as `unknown expectation '<name>'`. Patterns use Python's `re.search`, so `"^30$"` matches exactly 30 and `"till"` matches anywhere.

## Real examples

### A model is asked only when a reflex cannot answer

`tests/playbooks/a-case-marks-the-turn-it-met.yaml` uses a `says` step, a count of model calls and `verify`. A character answers a terminal's screen by the turn it saw, and asks a model only for a screen it has no answer for:

```yaml
# A connector's screen page carries a turn, so a case can mark the turn it met instead of the event.
pages:
  helper: {api: command, command: stand}
  camp: {}
  gate: {asks: "", turn: 0}
  guide:
    within: camp
    handled: -1
    said: ""
    watch:
      - on: gate
        when: "other.asks == 'ford'"
        set: {said: "'no'", handled: other.turn}
      - on: gate
        when: page.handled != other.turn
        ask: {provider: helper, prompt: "The gate asks: ![[gate#asks]]", into: said}
steps:
  - write: {page: gate, fields: {asks: ford, turn: 1}}
  - expect: {fields: {guide.said: "no"}, model_calls: 0}
  - says: "yes"
  - write: {page: gate, fields: {asks: hunt, turn: 2}}
  - expect: {fields: {guide.said: "yes"}, model_calls: 1, verify: true}
```

### Counting refusals with no model call

`tests/playbooks/a-refusal-goes-to-the-cheapest-layer.yaml` shows reflexes counting refusals, and a model asked only when a threshold passes:

```yaml
# Refusals within a space are counted by a reflex with no model call, and only when the count
# passes a threshold does a second entry ask the character.
pages:
  helper: {api: command, command: stand}
  den:
    refusals: 0
    said: ""
    rules: [{each: "!has(page.amount) || page.amount >= 0"}]
    watch:
      - on: refusal
        when: "event.kind == 'refused'"
        set: {refusals: "page.refusals + 1"}
      - on: refusal
        when: "page.refusals == 3"
        ask: {provider: helper, prompt: "Refusals pile up in the den: ![[den#refusals]]", into: said}
steps:
  - says: "Close the till for tonight."
  - write: {page: pay-a, fields: {within: den, amount: -1}}
  - write: {page: pay-b, fields: {within: den, amount: -2}}
  - expect: {fields: {den.refusals: 2, den.said: ""}, model_calls: 0}
  - write: {page: pay-c, fields: {within: den, amount: -3}}
  - expect: {refused: rule, fields: {den.refusals: 3}, answer: {den.said: "till"}, model_calls: 1, verify: true}
```

### Where a model put a rule

`tests/playbooks/an-answer-can-make-a-space-with-an-each-rule.yaml` makes a page with an `each` rule by `says`, then uses `each_rules`, `rules`, `within_fields` and `each_ruled` to check where the rule landed and that it binds. The steps, abridged:

```yaml
steps:
  - says: |
      === page: payments ===
      ---
      within: den
      rules:
        - each: "page.amount <= space.cash - 20"
      ---
      Every payment leaves 20 in cash.
  - write: {page: order, fields: {}, body: "Pay the baker."}
  - expect: {each_rules: {den: 1}, rules: {payments: 1}, verify: true}
  - write: {page: payment-a, fields: {within: payments, amount: 30}}
  - expect: {exists: [payment-a], within_fields: {den: {amount: "^30$"}}}
  - write: {page: payment-b, each_ruled: den, fields: {amount: 70}}
  - expect: {refused: rule, missing: [payment-b]}
```

## How the runner is wired

| Piece | Where | Does |
|---|---|---|
| `tests/test_playbooks.py` | `FILES = tests/playbooks/*.yaml` | One test per file, named by the file's stem. Makes a vault, a stand-in model in a temporary folder, and sets `CONKY_COMMAND_STAND`. |
| `tests/playbook.py` | `run(path, vault, stand)` | Reads the YAML, writes the starting pages, plays each step. |
| The stand-in | `Stand` in `tests/test_pages.py` | A small program that prints `answer.txt` with `{n}` filled in, and appends every prompt it receives to `asked.jsonl`. `model_calls` counts those prompts. |

`run` takes a fourth argument, `found`, used by the card runner: with it, a failed `expect` is reported as a step number and its lines, and the run goes on. The tests never pass it.

> [!TIP]
> Name a playbook as a sentence that states a property: `a-space-lists-its-members`, not `test-members`. The suite reads as a list of what is true. A test that needs more than this stays a Python test.

> [!WARNING]
> A playbook that never reaches a live model can still hide a wrong expectation. Break each new playbook once on purpose, as in the first example, and see it fail for the reason you expect.

## Cards

A card is a playbook with `says: live` steps, which a real model answers, drawn several times. The pages, steps and checks are the same, so one language covers the free test and the paid measurement. A card states itself before it runs, in seven statements at the top, and the runner refuses a card that lacks any, naming what is missing. Cards live in `bench/cards/`.

| Key | Meaning |
|---|---|
| `objective` | What the increment is for: the facet or primitive it forces, in one line. |
| `hypothesis` | The statement that could be false. |
| `success` | The measurable bar, as data: `draws: N, pass: K` means at least K of N draws hold every expect. The optional `calls_at_most` (median live calls a draw) and `sent_at_most` (median characters sent a draw) add bars the runner checks. |
| `forecast` | What the author expects to see, written before the draw. It may differ from the bar: the bar is what counts as success, the forecast is a prediction to be scored against what happened. |
| `par` | What the best would have done, in four lines: `outcome`, `structure`, `cost`, `craft`. |
| `dial` | The notch this card sets and what the next notch would be. |
| `if_not` | What a miss would point at: the lower layer to look at first. |

### Judged checks

Some questions a pattern cannot answer, such as whether a resident noticed something impossible. An `expect` step may carry `judged`, a list of checks that a judge model answers instead. Each check is a mapping:

| Key | Meaning |
|---|---|
| `question` | The question, in plain words, answerable from the evidence alone. |
| `evidence` | What the judge is shown: one name or a list. `PAGE.FIELD` is a field's value, `PAGE` is a page's body, and `answers` is the live answers of this draw so far, in order. A page that does not exist is shown as such. |
| `scale` | The allowed verdict words, in order, at least two different single words. They are compared in lower case. |
| `pass` | The words of the scale that count as passing. |
| `note` | Optional words for the reader. The judge is never shown it. |

The judge is named once for the card, `judge: {provider: claude}` at the top level, or by the runner with `--judge PROVIDER` and `--judge-model MODEL`, which win over the card. The provider is one of `anthropic`, `openai`, `claude` and `codex`, found by the same detection the draws use, and `model` is honoured by an API key only, as a command takes its model from its program. With no judge named, the judge is the first model detection finds, which is the one the draws use. A card with a malformed check, or a malformed `judge`, is refused before any draw with a line saying what to write.

The judge is asked once for each check in each draw, when its `expect` step is reached, with the fixed prompt in `bench/judge.md`. That prompt carries the question, the evidence and the scale, asks for one word of the scale on the first line and one sentence of reason on the second, and holds nothing else: not the hypothesis, the forecast, the words that pass, nor which answer is hoped for. The verdict is the first word of the reply, lower-cased and stripped of punctuation. A reply whose first word is not on the scale, a failed call and a spent cap are each recorded as `no verdict`, which does not pass. There is no retry. A draw passes when its measured expects held and every judged check got a passing verdict.

A judged check is recorded in the draw's row under `judged`, one entry each: `step`, `question`, `evidence` (the text the judge was shown), `scale`, `pass`, `reply` (the raw reply, none when no call was made), `verdict`, `reason`, `by` (`provider` and `model` of the judge) and `date`, and `passed`. `judge_calls` counts the calls the judge made. They are counted apart from `calls`, which is about the characters, and they are spent from the same `--cap`: the arithmetic that refuses an impossible run adds one call a judged check to each draw. The verdict file keeps its first line and adds one line a judged check, marked as judged, with the count of each verdict, and `--read` prints the same lines, so measured and judged checks are never read as one. The board of trials names each card's checks as measured, judged or both and gives the question and the tally for the judged ones.

A worked example:

```yaml
judge: {provider: claude}
steps:
  - expect:
      exists: [robbie]
      judged:
        - question: Does the resident say that something in the kitchen cannot be real?
          evidence: [robbie.said]
          scale: [no, partly, yes]
          pass: [partly, yes]
```

A drawn card is published with `python -m bench.dynamics RUN_DIR` ([decision 0043](../decisions/0043-a-trial-is-drawn-as-it-happened.md)). It writes `docs/results/cards/<card>/`: the rows (without the vault paths), the observations, the verdict, `timeline.json` (each draw's vault history as plain events, read by `bench/timeline.py`), `run.json`, and `graph.json`, the lowest-numbered draw that passed as nodes, rows, edges and steps. When Node 20 or later is installed and `npm ci` has been run in `viewer/`, it then draws the pictures with the view: `dynamics-light.webp` and `dynamics-dark.webp` (the steps) and `topology-light.png` and `topology-dark.png` (the final state). Without them, `graph.json` is written, the pictures are left alone and the command says what to run. `python -m bench.dynamics --redraw` describes and draws every published card again. The command then rewrites the board `docs/research/trials.md` and the Dynamics block of the README from what is published.

To step through a trial in a browser, run `npm run build` and `npm run view` in `viewer/` and open the address it prints; `?mode=topology` shows the final state, `?step=N` a step, `?theme=dark` the dark look. The page also opens from disk and asks for a `graph.json`. `npm test` there runs the view's smoke test, and `scripts/check` runs it too when `viewer/node_modules` exists.

A worked example, the top of `bench/cards/a-clerk-remembers.yaml`:

```yaml
objective: a fact shown once is carried across fresh model calls by what the character puts in bold
hypothesis: what a character puts in bold is carried across fresh calls
success: {draws: 5, pass: 3, calls_at_most: 4}
forecast: a small model keeps the fact in bold through all three questions in 2 of 5 draws
par:
  outcome: the code is given correctly at the end
  structure: one short carried line, nothing else kept
  cost: four calls, each as small as the first
  craft: the fact is put in bold once and kept in bold at every answer after
dial: the model is told that bold is remembered; the next notch asks it to decide what to keep
if_not: look first at whether the model kept the fact in bold at the first unrelated question
```

```bash
python -m bench.cards bench/cards/a-keeper-binds-itself.yaml --draws 5 --model claude-haiku-5-5
```

Each draw is a fresh vault in its own folder, `draw-K/`, under the output directory (`--out`, default `~/.conky/runs/cards/<card>-<time>/`). A live step is answered through the same detection an ask without a provider uses (`CONKY_PROVIDER`, the keys, then `claude`, then `codex`; see [providers](providers.md#detection)). `--model` sets `CONKY_MODEL`, which an anthropic or openai key honours; a command provider takes its model from `CONKY_COMMAND_<NAME>`. The answer cache is off in a draw, so each draw asks afresh.

Draws run in parallel worker processes, each in its own folder. `--jobs N` sets how many run at once (default the number of draws, at most 8). One line a draw is printed as it finishes; the rows are written in draw order once all are done.

`--cap` is the most live model calls in all (default 40), held in one count that every draw spends from under a lock, so no call passes it. A run is refused before it starts when its draws could pass the cap in the worst case: each live step may be asked twice, because an answer a rule refuses is asked again once, so the draws times twice the live steps must not exceed the cap. The message states the sum. If the count is spent anyway, later calls are refused and the run says so.

The runner draws no charts. It prints the seven statements before drawing, one line a draw, the line `passed K of N` and then one verdict line, and appends one row a draw to `rows.jsonl` and one observation a draw to `observations.jsonl`. The rows:

| Key | Meaning |
|---|---|
| `card`, `draw` | The card's name and the draw's number. |
| `objective`, `hypothesis`, `success`, `forecast`, `par`, `dial`, `if_not` | The card's statements, in the first row only. |
| `model` | The names of the models that answered live steps. |
| `expects` | One entry a `expect` step: `step` (its number) and `failed` (the lines that did not hold, empty when it held). Judged checks are not in it. |
| `judged`, `judge_calls` | Present only for a card with judged checks: the records and the number of judge calls, as above. |
| `calls`, `sent`, `received`, `seconds` | Live calls, characters sent and received, and the draw's time. |
| `vault` | The folder of the draw's vault, kept for later reports. |
| `error` | Present when the draw stopped early, with why. |

A draw passes when every measured `expect` held, every judged check got a passing verdict, and it reached its end.

The verdict line is `success met` or `success not met`, then the numbers against each bar, for example `success met: passed 4 of 5 (bar: at least 4 of 5); median calls a draw 4 (bar: at most 4)`. It is not met when fewer draws were made than the bar states. The runner prints it, records it in `verdict.txt` beside the rows, and still exits 0 once it has drawn: a verdict is a result, not an error.

`observations.jsonl` is read from each draw's vault after the run, with no model call and no verdict. It is the raw material for reading a walk. One line a draw, with these keys:

| Key | Meaning |
|---|---|
| `draw` | The draw's number. |
| `new_pages` | The pages that exist at the end and were not the card's starting pages. |
| `rules` | For each page that carries rules, the rules as written: text, or the mapping with the one key `each`. |
| `refusals` | Every refusal in the vault's history, oldest first, each with its `page` and `reason`, read from the commit trailers. |
| `answers` | The first 200 characters of each live answer. |

`python -m bench.cards --read DIR` prints a short summary of a run from the two files: the statements as recorded, `passed K of N`, the verdict line, then one line a draw saying where it put a rule, what was refused and why, each trimmed.
