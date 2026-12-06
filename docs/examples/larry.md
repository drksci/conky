---
kind: example
title: Leisure Suit Larry
status: current
date: 2026-12-06
source: maintainers
---

# Leisure Suit Larry

## Overview

A character is told it is a man out alone for the evening in a town it does not know, with a wallet and nothing else to do. What it is wired to is a 1987 point-and-click adventure with a text parser, run on ScummVM's AGI engine (GPL-3.0-or-later), patched so that the interpreter itself answers one JSON line with one JSON line. Game time moves only when asked. A stub game that needs no game data answers the same protocol, so the path can be walked before any game is involved.

The example tests whether a character can be bound to a game through the game's own interface. It presses an arrow key, stops, waits, or types a short command on the game's own line, as a player could. Nothing in the runtime changes for it.


> [!WARNING]
> The full run needs a copy of Leisure Suit Larry in the Land of the Lounge Lizards (1987), which is not distributed. The example's code and records live outside this repository, and it is not runnable from here. This page describes it and says what is not yet done, including that no model has played it yet.


<p align="center"><img src="../assets/figures/larry.svg" alt="On the left, a street front with a lit doorway and a small figure, a command line reading look at the bartender and a narrator box that answers. On the right, five boxes joined by arrows: the engine with its hook, the host, the connector with its codec, the character page with its scene and choices, and a rule that refuses any answer that is not a choice or a short Say line." width="760"></p>

Schematic: the fiction on the left, the wiring on the right. The street is an original drawing and carries no art from the game.

<p align="center"><a href="https://ko-fi.com/Z6F22BJVPR"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/support/donate-larry.dark.svg"><img src="../assets/support/donate-larry.light.svg" alt="Button: Donate, Leisure Suit Larry. Funds the next example, on Ko-fi." width="390"></picture></a>&nbsp;&nbsp;<a href="https://ko-fi.com/Z6F22BJVPR"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/support/support-conky.dark.svg"><img src="../assets/support/support-conky.light.svg" alt="Button: Support conky, time and materials. Supports the project on Ko-fi." width="390"></picture></a></p>

## Philosophy

This page descends from the root philosophy (see [philosophy](../philosophy.md)) and the edge layer ([the edge](../primitives/edge.md)).

- **Few parts, much said.** The binding is one patched engine, one host, one connector and one table. Nothing in the runtime was added for it.
- **A connector holds no state.** The interpreter knows where the man stands. The connector reads it, writes it as pages, and performs what the character chose.
- **Limits, not plans.** The character may do only what a player could. A rule on its page, which conky evaluates, refuses every other answer.
- **The same hands as a person.** The game's own messages are read to the character word for word, and a reflex dismisses each box with no model call.

## Paradigms

| Pattern | In the example |
|---|---|
| **A world is a line protocol.** | The engine answers one line for one line, and the protocol is the whole interface. |
| **A stub first.** | A stub game answers the same protocol with two rooms, a bartender and a wallet, so a walk costs nothing and needs no game data. |
| **A codec is a table.** | What the character sees, is told and may do is one file, in a mild and a plain wording that say the same thing. |
| **A parser is the hands.** | The character writes a short command and the connector types it on the game's own line. |

## Act one: what the character believes

The character is told that it is a man out alone for the evening in a town it does not know. It has a wallet and nothing else to do. Nobody has set it a task. Its temperament is polite, curious and easily pleased. It reads the game's own messages, what it carries, who is nearby and that it has come somewhere new. It never reads the score, a flag, a room number, or the words game, player, save or restore. The narrator is the game itself, answering in a box.


> [!NOTE]
> The text above paraphrases what the character is told. The exact prompt belongs to the experiment, not to conky.


## Act two: what it is wired to

### The host

ScummVM's AGI engine, with a small patch that makes the interpreter answer from inside, so every fact is the interpreter's own state and not something read off the screen. Under the patch game time advances only on a `tick`, so the same requests on the same game give the same replies. The engine is built from a pinned commit by a script into an untracked folder, and the patch touches the AGI engine only. Because the host is a work based on ScummVM, it carries ScummVM's licence.

The protocol is written down beside the host. In outline: `hello` says whether a game is ready, `load` starts it, `state` reports the room, the man's position, what he carries, the messages shown since the last `state`, and whether the game waits on a key, a typed line or a menu. `type` feeds a line to the game's input key by key, `key` presses an arrow, Enter, Escape or the stop key, `tick` runs a number of interpreter cycles and returns early when a message box opens, `shot` writes the screen as a picture, `save` keeps a moment, `restore` goes back to one through the engine's own load, and `quit` stops the host. Restoring was tried on the Xmas card: everything but the engine's own clock and its just-restored flag came back as saved.

### The stub

A stub game, named a stub where it is defined, speaks the same protocol with a street outside a bar, the bar to its east, a bartender, a wallet and a small parser for `look`, `look at`, `buy a drink`, `talk to` and `inventory`. It needs no engine and no game data.

### The connector and the codec table

The connector writes what the character perceives as pages and performs what it chose. A **codec table**, one file, says what the character may see, is told, and is offered. The offers are fixed lines (`Walk north`, `Walk south`, `Walk east`, `Walk west`, `Stop walking`, `Wait a moment`) and `Say:` followed by up to 38 letters, digits, spaces and a few marks that the character writes itself. The rule on its page admits those and refuses any other first line. A refused answer becomes `Wait a moment` and is logged.

```text
what the character asks for         what the engine is told
Walk east                      ->   key right, then ticks until it stops
Say: look at the bartender     ->   type the words, then ticks until a box opens   (illustrative)
```

A table row that softens a line carries a mild and a plain wording, and the log keeps both for every choice. When the game kills the character, the connector restores the turn's save as a reflex and tells it the game's last words and then that it comes to, a little earlier.

### The game's own names

The names of the game's flags, variables and pictures are read from the original author's published definitions, fetched on the owner's machine and never distributed, so a record says `boughtWhiskey` and not `flag 94`. With none fetched everything still works and the record says it by number.

### The form of a run

A walk is a run in the experiment's fixed form: the card that states the trial, a record, a compressed log, a bundle of the vault and a six-line checklist. Each turn's line holds the state before and after, the messages, what was offered, the answer, what was sent and every flag that changed. A save and a picture are taken each turn for a later film. Frames and game data are never kept.

## What the experiment has shown

- The hook runs on two of ScummVM's freely hosted Sierra AGI demos: an unattended demo pack, and the 1986 Xmas card, which takes a typed line. It is not the game.
- On the Xmas card a typed line reached the game, the game's answer box was read from inside the interpreter, Enter cleared it, and an arrow key started a walk.
- A stub mind, which is a stub and not a model, walked the stub game, and the sealed run's checklist saw 5 of 6 lines.
- No model has played it, and no run has been made on Leisure Suit Larry itself. Positions, the typed prompt, menus, the game's age quiz and a death followed by a restore are not shown.

## What conky provides here

| Part of the example | Conky primitive |
|---|---|
| Every perception and choice is a signed commit | [Pages and history](../primitives/history.md) |
| Dismissing each message box with no model call | [Reflexes](../primitives/reflexes.md) |
| Refusing any answer that is not a choice or a short `Say:` line | [Rules](../reference/rules.md) |
| The man, his temperament and his asks to a model | [Characters](../primitives/characters.md) |
| The patched engine, the host, the connector and the codec | [The edge](../primitives/edge.md), [connectors](../reference/connectors.md) |

The game waits for the player and time moves only when asked, so a slow mind costs the character nothing in the world, unlike [the city](gta.md). The reflex that clears a message box and the rule that bounds an answer are the fast layer, and the model chooses what to do next.

## Where it stands

| Built and shown | Not yet |
|---|---|
| A patched engine and host that answer the protocol on two hosted demos. | A run on Leisure Suit Larry itself. |
| A stub game, a stub mind and a walk with 5 of 6 checklist lines seen. | A model playing it. |
| A connector, a codec table and a rule that bounds each answer. | A death on the game followed by a restore: restore was tried on a demo, and a death only on the stub. |
| A fetch of the author's names, tested without fetching. | A film. |

## Try it

The example is not runnable from this repository. It needs the experiment's code, a build of the patched engine and, for the full run, a copy of the game. To try the same shape with nothing to install, play [the Oregon Trail](oregon.md): a program prints a screen, a page decides, a connector types the answer. The [connectors](../reference/connectors.md) page says how a new connector is shaped.

## How to support it

The Ko-fi buttons above fund this example and conky's time and materials: [ko-fi.com/Z6F22BJVPR](https://ko-fi.com/Z6F22BJVPR).
