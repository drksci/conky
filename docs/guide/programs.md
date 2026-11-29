---
kind: guide
title: Playing a program
status: current
date: 2026-11-29
source: maintainers
---

# Playing a program

## Overview

A terminal program is a game, a prompt, a wizard or any command that prints, waits and reads a line. The terminal connector gives a vault eyes and hands on such a program. What the program shows is written to one page, the screen. Whatever a second page, the hands, says to type is typed back. Every screen and every key press is a signed change in the history, under the same rules as any other write. This page runs one for real, then shows the pieces you can change.

<p align="center"><img src="../assets/figures/screenhands.svg" alt="A program on the left, the connector in the middle and the vault on the right. Output flows through the connector to the screen page; a player, which may be a reflex, a person or a model, reads the screen and writes the hands page; a rule on the hands may refuse; the connector types the keys back into the program." width="760"></p>

Schematic: teal is heard, yellow is added. The connector is the only part that touches the program, and it holds no state.

## Philosophy

The connector follows the [edge layer's philosophy](../primitives/edge.md): an outside thing reaches the vault as pages, written by an actor with its own key, and nothing is built into the core for it ([decision 0021](../decisions/0021-the-outside-arrives-as-pages.md)). So a program's screen is a page like any other, a refused key is a refused write like any other, and stopping the connector loses nothing, because everything it did is in the history. The tenets at work are [history is the truth](../philosophy.md#history-is-the-truth), [rules, not requests](../philosophy.md#rules-not-requests) and [it always works](../philosophy.md#it-always-works): a rule on the hands page limits what can be typed without asking anyone to behave.

## Paradigms

| Paradigm | In this page |
|---|---|
| Sense and act through pages | The program's output becomes the `screen` page. The `hands` page becomes the program's input. |
| Whoever plays is a page | A reflex, a person with `conky write`, or a page that asks a model can all play, because all of them only write `hands`. |
| Turns make it safe | `screen` has a `turn` that counts up. `hands` must name the turn it answers, so an old or repeated answer is ignored. |
| A rule is the house rule | A rule on the hands page, or on a space it is in, forbids keys before they reach the program. |

## Before you start

You need a POSIX system, such as Linux or macOS, because the program runs in a pseudo-terminal. On Windows the command stops with `error: conky connect terminal needs a POSIX system: run it on Linux or macOS`.

The program here is `tests/games/trail.py`, a small trail game in the repository: five stretches of road with three numbered choices at each, and no randomness. It reads a line at a time. The commands below ran from a folder holding a copy of `tests/games`, with `HOME` set to an empty folder, so conky made fresh keys. Commit ids and times differ on every run.

> [!TIP]
> `tests/games/` also holds `stand_in.py` and `purchases.py`, two stand-ins with the same shape as a real game. They exist so the benchmark tests can run a program with no game data. Try the connector on either of them or on your own program.

## Play by hand first

Make a vault and start the connector. Everything after `--` is the program, so its own options are not read as conky's.

```console
$ conky init manual
initialised manual
$ conky --vault manual connect terminal --max-steps 2 -- python3 games/trail.py
```

The connector makes two pages, `screen` and `hands`, both as writes by its actor `terminal`, then starts the game. It writes the screen when the program has been quiet for 0.3 seconds. In a second terminal, read the screen:

```console
$ conky --vault manual read screen | head -14
---
ended: ''
turn: 1
---
THE LONG ROAD WEST
A wagon, four people, thirty sacks of supplies and five stretches of road.

Stretch 1 of 5: The farm road. Fences, fields and a dog that follows the wagon for a mile.
Day 0, supplies 30. The party is comfortable.
  1. Push on
  2. Rest a day
  3. Hunt
>
```

The game waits. You are the player, so answer by writing the hands page. Say which screen you are answering with `turn`:

```console
$ conky --vault manual write hands 'keys="3"' turn=1 --as maya
written (commit 0f4911e)
```

The first terminal reports what happened, then stops at the screen limit:

```text
screen 1 written (commit d9bf884)
keys sent for screen 1: 3
screen 2 written (commit 0f8af68)
ended: stopped after 2 screens
```

> [!WARNING]
> Quote `keys` so it stays text: `'keys="3"'`. An unquoted `keys=3` is the number 3, and the connector sends only text. The shell needs the single quotes so the double quotes reach conky.

```console
$ conky --vault manual log
22c5f8e 2026-11-29T04:38:58Z terminal write screen
e503359 2026-11-29T04:38:58Z terminal write hands
d9bf884 2026-11-29T04:38:58Z terminal write screen
0f4911e 2026-11-29T04:39:00Z maya write hands
0f8af68 2026-11-29T04:39:00Z terminal write screen
f789a0d 2026-11-29T04:39:00Z terminal write screen
```

The first two lines are the connector making its pages. The next is the first screen. Maya's write answered it, and the connector typed her `3`. The last screen write is the end of the run, which writes the field `ended`.

## Let a page play

A person at the keyboard is the slowest player. The page `hands` can carry a reflex that answers every screen. This one is the dullest possible player: it types `1` whatever the game shows.

```console
$ conky init trail-vault
initialised trail-vault
$ conky --vault trail-vault write hands 'watch=[{on: screen, when: "true", set: {keys: "\"1\"", turn: "other.turn"}}]' --as maya
written (commit ddd4d23)
```

The entry reads: when `screen` is written, set `keys` to `1` and set `turn` to the screen's `turn` (`other` is the page that was just written). It never reads the screen.

```console
$ conky --vault trail-vault connect terminal -- python3 games/trail.py
screen 1 written (commit 4ebe961)
keys sent for screen 1: 1
screen 2 written (commit c39d1f1)
keys sent for screen 2: 1
screen 3 written (commit 371312d)
keys sent for screen 3: 1
screen 4 written (commit b6fbc02)
keys sent for screen 4: 1
screen 5 written (commit c792b73)
keys sent for screen 5: 1
screen 6 written (commit 10ee1d4)
ended: the program exited with status 0
```

The game ends after five stretches, so the program exits and the connector writes `ended`. The exit code of `conky connect terminal` is 0 for every way the run can end.

### The history

```console
$ conky --vault trail-vault log
ddd4d23 2026-11-29T04:32:21Z maya write hands
f13a36e 2026-11-29T04:32:22Z terminal write screen
38bd4d1 2026-11-29T04:32:22Z hands write hands cause f13a36e
4ebe961 2026-11-29T04:32:22Z terminal write screen
cdac021 2026-11-29T04:32:22Z hands write hands cause 4ebe961
c39d1f1 2026-11-29T04:32:22Z terminal write screen
735af87 2026-11-29T04:32:22Z hands write hands cause c39d1f1
371312d 2026-11-29T04:32:23Z terminal write screen
af8fa6c 2026-11-29T04:32:23Z hands write hands cause 371312d
b6fbc02 2026-11-29T04:32:23Z terminal write screen
46579aa 2026-11-29T04:32:23Z hands write hands cause b6fbc02
c792b73 2026-11-29T04:32:23Z terminal write screen
01a5457 2026-11-29T04:32:24Z hands write hands cause c792b73
10ee1d4 2026-11-29T04:32:24Z terminal write screen
f5820f0 2026-11-29T04:32:24Z hands write hands cause 10ee1d4
f660810 2026-11-29T04:32:24Z terminal write screen
```

Each screen is a write by `terminal`. Each reply is a write by `hands`, caused by the screen. Two lines deserve a note:

- `f13a36e` is the connector creating the empty `screen` page. The reflex answers it with turn 0, which belongs to no screen, so nothing is typed.
- `f660810` is the `ended` write. The reflex still answered the last screen (`f5820f0`), but the program had gone, so nothing read it.

The finished screen page holds the last text the program showed, with the fields saying how the run ended:

```console
$ conky --vault trail-vault read screen | head -12
---
ended: the program exited with status 0
turn: 6
---
THE LONG ROAD WEST
A wagon, four people, thirty sacks of supplies and five stretches of road.

Stretch 1 of 5: The farm road. Fences, fields and a dog that follows the wagon for a mile.
Day 0, supplies 30. The party is comfortable.
  1. Push on
  2. Rest a day
  3. Hunt
> 1
```

The vault is ordinary, so it verifies, and so does a clone of it:

```console
$ conky --vault trail-vault verify
ok: 16 commits verified
```

## Screen and hands

### The screen page

| Part | Meaning |
|---|---|
| Body | The last 60 lines of the program's output as plain text. Colour and cursor movement are removed, and a carriage return overwrites the line. |
| `turn` | The number of screens written, starting at 1. The page is created with `turn: 0`. |
| `ended` | Empty until the run ends, then the reason: `the program exited with status N`, `stopped after N screens` or `interrupted`. |

A screen is written when the output has been quiet for the settle time. A screen with the same text as the last one is not written again.

### The hands page

| Field | Meaning |
|---|---|
| `keys` | The text to type. It must be text. |
| `turn` | The number of the screen the keys answer. |
| `enter` | When `false`, no newline follows the keys. Any other value, or no field, sends one. |

The connector types the keys when the hands page changes, `keys` holds text, and `turn` equals the current screen and has not been answered yet. A hands write for an old turn is ignored, and so is a second write for a turn already answered. The connector notices a hands write by polling the history about twenty times a second.

### Options at a glance

| Option | Default | Use it to |
|---|---|---|
| `--as NAME` | `terminal` | Change the actor that signs the connector's writes. |
| `--screen PAGE`, `--hands PAGE` | `screen`, `hands` | Use other page names, for example to run two programs in one vault. The two names must differ. |
| `--settle SECONDS` | 0.3 | Wait longer for a slow program before a screen is written. |
| `--max-steps N` | 200 | Stop a run after N screens. |
| `--first-line` | off | Type only the first non-empty line of `keys`, so a page can write its reasoning after its answer. |

The full list, with the errors, is in the [command line reference](../reference/cli.md#connect-terminal).

### First line only

A player that thinks aloud writes more than one line. With `--first-line` the connector types only the first non-empty line, and the page keeps the rest:

```console
$ conky --vault fl write hands 'watch=[{on: screen, when: "other.turn == 1", set: {keys: "\"2\\nResting is wise.\"", turn: "other.turn"}}]' --as maya
written (commit d9770b4)
$ conky --vault fl connect terminal --first-line --max-steps 2 -- python3 games/trail.py
screen 1 written (commit d4e2dcc)
keys sent for screen 1: 2
screen 2 written (commit f393e25)
ended: stopped after 2 screens
```

The game received `2` and nothing else. The sentence `Resting is wise.` stays in `keys`, in the history.

## House rules

A rule on the hands page, or an `each` rule on a space it belongs to, turns a write away before the program sees it. This run puts a rule on `hands` that forbids the key `3`, and a reflex that types the turn number as the key, so it reaches `3` at the third screen:

```console
$ conky init v2
$ conky --vault v2 write hands 'watch=[{on: screen, when: "other.turn > 0", set: {keys: "string(other.turn)", turn: "other.turn"}}]' 'rules=["!has(page.keys) || page.keys != \"3\""]' --as maya
$ conky --vault v2 connect terminal -- python3 games/trail.py
screen 1 written (commit a6a2100)
keys sent for screen 1: 1
screen 2 written (commit a64d62d)
keys sent for screen 2: 2
screen 3 written (commit b838263)
```

Then nothing happens. The refusal is in the history, and the program is still waiting for a line:

```console
$ conky --vault v2 log | tail -3
be3f6f5 2026-11-29T04:34:39Z hands write hands cause a64d62d
b838263 2026-11-29T04:34:39Z terminal write screen
b01ea9f 2026-11-29T04:34:39Z hands refused hands rule: !has(page.keys) || page.keys != "3" (from hands) is false
```

> [!IMPORTANT]
> A refused key is not retried and nothing else is typed, so the program waits and the run does not end by itself. Press Ctrl+C to stop it. The connector writes `ended: interrupted`, and prints `ended: interrupted`. A player that is refused should change its answer and write `hands` again for the same turn, which is still unanswered.

Because the refusal is an event, another page can watch for it with `on: refusal` and react, for example by writing a different key.

## A model as the player

A page that asks a model plays the same way once a provider is set up. It watches `screen`, asks the model what to type and writes the answer into `keys` with the turn it answers. See [asking a model](../reference/rules.md#asking-a-model) and [providers](../reference/providers.md). The prompt embeds the screen text with `![[screen]]`, which reads the body of a page, and `![[screen#turn]]` reads a field:

```yaml
watch:
- on: screen
  when: "true"
  ask:
    provider: helper
    prompt: "The program shows:\n![[screen]]\nWhich key should be typed next?"
    into: keys
```

The question is asked again only when the screen text changed. No model was called for this page, and no output of one is shown here. The runtime has a test that plays a page this way with a stand-in provider.

## Limits and pitfalls

- POSIX only, text only. A program that draws by moving the cursor shows as the text it leaves behind.
- The screen is the tail of the output (60 lines), not a model of a terminal window.
- The program gets the terminal on its standard streams but not as its controlling terminal. A program that opens `/dev/tty` directly may not work.
- One program and one pair of pages per run. To play two programs, run two connectors with different `--screen`, `--hands` and `--as`.
- A rule that refuses writes to the `--screen` page stops screens from being recorded. The refusal is recorded and printed.
- Errors name what to do next: `cannot start 'nosuchprog': ...: check the command and that it is on PATH`, and `--screen and --hands name the same page: give each its own page`.

## Where to go next

- The connector's contract, page by page: [connectors](../reference/connectors.md#the-terminal-connector).
- Every flag: [connect terminal](../reference/cli.md#connect-terminal).
- A whole game played through a vault: [Oregon Trail](../examples/oregon.md).
- How the connector sits beside the vault: [topology](topology.md).
