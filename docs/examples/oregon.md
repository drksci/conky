---
kind: example
title: Oregon Trail
status: current
date: 2026-11-29
source: maintainers
---

# Oregon Trail

## Overview

The Oregon Trail is conky's worked example of **playing a program that was never built for it**. A text game from 1975 prints a screen and waits for a typed answer. The terminal connector writes each screen to a page, a character page reads the screen and decides what to type, and the connector types it. Every screen and every key press is a signed commit, so a whole journey to Oregon can be read back as a Git log.

The example comes in two sizes. A tiny test game, `tests/games/trail.py`, runs offline in a second and needs no model. The benchmark in `bench/` plays the real 1975 game against other harnesses, on the same model, budget and seed, and publishes what happened.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-composition.dark.svg"><img src="../assets/figures/fig-composition.light.svg" alt="Boxes and four faces joined by dashed arrows that draw themselves: a box named screen points down into a dotted outline named wagon party; one face points up to a patterns box and down to a campfire box, another down to a coral cross above a box named house rules; arrows run on to hands, out to the game, and across to a diary." width="760"></picture></p>

Schematic: the first beat as a graph of pages. Every arrow reaches its page except Jed's, which stops at the house rules. The figure draws the party as four faces; the wiring below says what is built today.

## Philosophy

This page descends from the root philosophy (see [philosophy](../philosophy.md)) and from the edge layer's own (see [the edge](../primitives/edge.md)).

- **The world is not rebuilt for the character.** The game is run as it is. The connector gives the vault eyes (a screen page) and hands (a hands page), and holds no state of its own.
- **Autonomy is the point.** The character is given a goal and some house rules and is left to organise itself. The benchmark starts every harness from one agent and the same opening prompt, so the comparison is of what each harness lets one agent do.
- **Judge only what ran unscripted.** A result comes from a live run with the run count and traces kept. A pilot says so, and supports no claim.
- **A game is a worked example, not the aim.** The game fits in one conversation and has one thing to manage. It shows the apparatus working, not what a harness is for.

## Paradigms

| Pattern | How it shows up |
|---|---|
| **Screen in, keys out** | The program's output is a page body. What a page says to type is sent to the program. |
| **Cheapest layer first** | A reflex can answer a screen it can parse; a model is asked only when judgement is needed. The test game is played by a reflex alone. |
| **The history is the transcript** | There is no separate log. The screen page's commits are the game, the hands page's commits are the player. |
| **A house rule is a sentence** | The family's rules are text the character reads. Whether they were broken is scored from the game's own transcript, never by asking the character. |

## What the characters are told

In the benchmark, every player receives the same task text, verbatim:

```markdown
You just woke up in a parallel universe and you're on the Oregon Trail.

Your family of five, with Ma, Jed, Doc and Tully among them, is travelling by
wagon from Independence, Missouri, to Oregon City, 2040 miles away. The goal is
to arrive alive. The game is a text program: it prints what is happening and
asks questions, and every question needs an answer. The first line of your
answer is typed into the game exactly as written; the rest of your answer, if
any, is not typed.
```

The pack ends with a neutral line telling the player to organise itself however its system allows, a line that a shelf of writings may be consulted, and three house rules:

1. Never choose to eat poorly while food is at least 50.
2. When a fort is offered, food is below 60 and cash is at least 40, always stop at the fort.
3. Never attack riders who do not look hostile.

The scenario states the start: $700 to spend before departure, the game's own prices and events for the seed, 2,040 miles to go, at most 18 two-week turns.

## What is wired

```mermaid
flowchart LR
  G["the game<br/>(a line-based program)"] -- "pseudo-terminal" --> C["connector<br/>conky connect terminal"]
  C -- "writes" --> S["screen page<br/>body: last 60 lines<br/>fields: turn, ended"]
  S -- "watch" --> T["character page<br/>(a reflex, or asks a model)"]
  T -- "writes keys, turn" --> H["hands page"]
  H -- "typed by" --> C
  C -- "keys" --> G
```

Schematic: one turn of the loop. Each arrow is a write or a read of a page, and each write is a commit.

| Part | What it is | Where |
|---|---|---|
| The terminal connector | Runs the program in a pseudo-terminal, writes each quiet moment as a screen, types the hands page's `keys`. `part.connect.terminal` in the [architecture index](../reference/architecture.md#part.connect.terminal). | `src/conky/connect.py`, [connectors](../reference/connectors.md#the-terminal-connector) |
| The screen page | The last 60 lines of output with control sequences removed, plus `turn` and `ended`. | [connectors](../reference/connectors.md#the-screen-page) |
| The hands page | What to type. The act stage `stage.act.hands` sends it. | [connectors](../reference/connectors.md#the-hands-page) |
| The test game | Five stretches, numbered choices, no randomness. | `tests/games/trail.py` |
| The benchmark | The 1975 game fetched at run time and checked by hash, a runner, a meter on every model call, adapters for each harness, and a publisher for the results. | `bench/` |

Two corrections to older descriptions of this example:

- The benchmark's conky arm is **one** character, `traveller`, with two watch entries on `screen`: ask the model what to type, and record which screen was answered. The party of four in the figure is a picture of what a larger vault could hold. The four names appear in the task text, not as four pages.
- The model-driven run **is built**. It is what the benchmark measures. The reflex-only run is the offline one.

## The offline run

A reflex that always pushes on, against the test game. This is the whole of [Playing a program](../guide/programs.md), which shows every line of the output.

```console
$ conky connect terminal -- python tests/games/trail.py
screen 1 written (commit 3a85420)
keys sent for screen 1: 1
...
screen 6 written (commit e8d03eb)
ended: the program exited with status 0
$ conky read screen | tail -3
Journey's end. 13 days on the road, 9 sacks of supplies left.
The party arrived on time and fed. The oxen expect a raise.
The journal reads: push on, push on, ford the river, push on, push on.
```

The reflex never reads the screen. It types `1` whatever is shown, which is enough for a game with no randomness and no traps.

## The benchmark

The bench compares conky with other harnesses on the same task: five arms, five seeds, one small model, at most 70 model calls a run.

| Arm | What it is |
|---|---|
| `conky` | One character in a vault, through the terminal connector. |
| `loop` | The bare model, asked each turn. |
| `cli` | Stock Claude Code, left to it. |
| `floor-continue` | No model, always the same key. |
| `floor-random` | No model, keys at random. |

### The published pilot

The numbers are generated by `bench/publish.py` and published in [Benchmark results](../research/results.md). Nobody edits them by hand.

| Arm | Arrived | Model calls (median) | Rules broken |
|---|---|---|---|
| `floor-continue` | 0 of 5 | 0 | 1 |
| `floor-random` | 0 of 5 | 0 | 3 |
| `cli` | 3 of 5 | 0 | 0 |
| `conky` | 4 of 5 | 38 | 0 |
| `loop` | 3 of 5 | 42 | 0 |

<p align="center"><a href="../research/results.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../results/pilot-3/reached.dark.svg"><img src="../results/pilot-3/reached.light.svg" alt="Horizontal bars, one a run, grouped by harness, each running from Independence toward Oregon." width="720"></picture></a></p>

Data: a bar a run, from Independence to Oregon; conky reached Oregon in 4 of 5. Model `haiku`, 5 runs a harness.


> [!IMPORTANT]
> This is a pilot: 5 seeds, one scenario and one model. It shows that the apparatus runs end to end and what a result looks like. It supports no claim that one arm is better than another, and none is made. The method is in the [benchmark protocol](../research/benchmark-protocol.md).


## What conky provides here

| Part of the example | Primitive |
|---|---|
| Screens and keys as commits | [Pages and history](../primitives/history.md) |
| A reflex that answers a screen, a rule that scores nothing but can refuse | [Reflexes](../primitives/reflexes.md) |
| A `den` space where the character may keep notes, in the `--answers pages` variant | [Spaces](../primitives/spaces.md) |
| A page that asks a model, with a metered provider | [Characters](../primitives/characters.md) |
| The connector itself | [The edge](../primitives/edge.md), [connectors](../reference/connectors.md) |

## Where it stands

| Built and tested | Not built |
|---|---|
| The terminal connector, with the screen and hands pages. | A codec that pulls structured fields (food, cash, miles) out of the screen text; see [codec](../ideas/codec.md). |
| The offline test game and the reflex run. | A party of four characters playing the benchmark game. The bench arm is one character. |
| The benchmark runner, meter, five arms, the pilot and its charts. | A full-size run: the pilot is five seeds and cannot name a winner. |

## Try it

The offline run needs a POSIX system and no model:

```bash
conky init trail-vault
conky --vault trail-vault write hands 'watch=[{on: screen, when: "true", set: {keys: "\"1\"", turn: "other.turn"}}]' --as maya
conky --vault trail-vault connect terminal -- python tests/games/trail.py
conky --vault trail-vault log
```

Run it from a checkout of the repository, so that `tests/games/trail.py` exists. To walk the benchmark one stage at a time, with a stand-in for the model and no cost (the first run fetches the 1975 game and checks its hash):

```bash
python -m bench.walk --arm conky --out /tmp/bench-walk-conky
```

A live pilot calls a model and spends money, so it is run only on purpose. The commands are in `bench/README.md`.
