---
kind: example
title: The house
status: current
date: 2026-11-29
source: maintainers
---

# The house

## Overview

The house is a character living in a household. One page, Klawd, is told that it is a welcome guest in a real house with real colleagues, and that it has a robot body with eyes, ears and the run of the place. What it is actually connected to is a copy of The Sims 1 running headless on an open reimplementation of the engine. A connector turns what the engine knows into pages Klawd reads, and turns a page Klawd writes into something the engine does.

The example is the longest test of one idea: the story a character is told and the machinery behind it can be completely different, and the runtime does not need to know which is which. It only knows pages, rules and signed commits.


> [!WARNING]
> The house needs a copy of the game, which is not distributed with conky, and its code and records live outside this repository. It is not runnable from here. This page describes it, says what conky provides, and says what is not yet done.


<p align="center"><img src="../assets/figures/house.svg" alt="On the left, an isometric cutaway house with a small robot walking from the kitchen to the living room to the bedroom and back, a thought bubble at each stop and a housemate standing in the living room. On the right, the same scene as pages: an engine and a connector, pages for rooms, a housemate and the clock, a klawd character with sense pages and a diary, and a hands page, each lighting up as the robot reaches the matching room." width="760"></p>

Schematic: the fiction on the left and the wiring on the right, side by side. The room page that matches where the robot stands lights up in teal (heard), and the hands page lights up in yellow (added) each time the robot is about to walk. The house is an original drawing and carries no art from the game.

## Philosophy

This page descends from the root philosophy (see [philosophy](../philosophy.md)) and the edge layer ([the edge](../primitives/edge.md)).

- **Everything is somebody.** Klawd, the two housemates and the house's rules are all pages with a voice. Nothing Klawd reads says whether another page is a person or a model, so every "you" it reads is somebody's.
- **Nothing the resident reads may reveal that it is in a game.** The prompt, the room pages and the words of the housemates are all in the fiction. The engine's names for things never reach it.
- **Autonomy is the point.** The runtime supplies limits (house rules, a clock) and not plans. Klawd is not told to be hungry or to visit the kitchen. The aim is a character that acts like another occupant of the house and not a script.
- **The runtime narrates, characters speak.** What Klawd perceives is written as pages in a flat, third-person voice, and what it says aloud is its own.

## Paradigms

| Pattern | In the house |
|---|---|
| **A body is a connector plus a hands page.** | The connector reads the engine and writes pages; Klawd writes `hands` and the connector acts. |
| **A sense is a page within the character.** | Each sense watches pages outside and sets a field, or asks a small model, and the prompt Klawd asks with embeds only its senses. |
| **A refusal is a story beat.** | A house rule can refuse an action, and the refusal is a page the character reads and answers. |
| **A film is a replay.** | A film is made again from a kept run, never recorded live. The run is the evidence. |

## Act one: what the character believes

Klawd is told it is welcome in this house as a guest. It lives in the physical world with its human colleagues. It has been given a robotic chassis with video and other senses, and it is free to come and go as it pleases. It can see the rooms, the objects and the people. It can walk to the kitchen, take a snack, sit and watch the television, or stand in the garden.

Klawd is not told that the house is a simulation. It is not told that its cameras are data read from a game engine, that the fridge is three tiles away on an isometric grid, or that the television shows nothing. Everything it reads is in the fiction.


> [!NOTE]
> The text above paraphrases what the character is told. The exact prompt belongs to the experiment, not to conky.


## Act two: what it is actually wired up to

<p align="center"><img src="../assets/figures/houseloop.svg" alt="Five boxes in a row, engine, connector, pages, klawd and hands, joined by dashed arrows, with a return path from hands back to the engine and a dot that travels the loop while each box lights in turn." width="760"></p>

Schematic: one turn of the loop. Each arrow is a signed write or a read of one.

### The world

The house is a household in The Sims 1, run headless on an open reimplementation of the game's engine (FreeSims, MPL 2.0). The engine needs the game's own data, which you must own; none of it is committed anywhere. A small host around the engine answers questions about the world (what is in each room, who is where, what changed) and accepts commands (walk here, use that).

### The connector writes what Klawd perceives

A connector beside the vault reads the host and writes pages:

| Pages | What they say |
|---|---|
| `room-N` | One page per room: its name and what is in it. |
| Things | One page per kind of thing per room: the fridge, the sofa, the television. |
| The other people | A page for each housemate: where they are and what they are doing. |
| The clock | The time of day, as the household would read it. |
| The resident | Klawd's own page. |

The connector signs its writes with its own key, holds no state and obeys the same rules as any other actor (see [connectors](../reference/connectors.md)). Change events the host reports, such as someone entering a room, become writes too, so a change is a commit and not a quiet difference between two reads.

### Senses are pages within the character

Klawd's prompt is built from its sense pages only. Each sense page lies within Klawd and carries a watch on the pages outside: it sets a field, or it asks a small model a narrow question and keeps the answer. This is the shape, as a sketch and not the experiment's own page:

```yaml
# a sense page within klawd (illustrative sketch)
within: klawd
watch:
  - on: room-2
    when: other.people > 0
    set:
      company: "other.people"
```

The prompt then embeds `company` as it embeds any field, so the model asked in the character's name reads a sentence about the room and not a table of coordinates. A sense is a reflex, which costs no model call, or a small-model ask, which costs a cheap one. The plan is to run the senses on a small model and Klawd itself on a stronger one. That split is planned, not yet shown in a recorded walk.

### Hands

Klawd writes a `hands` page, saying where to go or what to use. The connector reads it and types it into the engine, which is the act stage `stage.act.hands` in the [architecture index](../reference/architecture.md#stage.act.hands). The engine then plays the whole action (the pathfinding, the animation, the effect on the household's needs), and the connector writes the consequences back as pages.

### Housemates

The two other residents are characters the game's own free will drives. At the time of writing a stand-in program moves them, and retiring that stand-in so that the game's own behaviour runs them is the next step in this experiment. Until then a housemate's words do not reliably reach Klawd.

### The diary

Klawd keeps a diary, a page of its own writing that its prompt embeds. It is the memory that survives from one asking to the next, and it is the thing a later asking reads when it has to decide whether a change in the house is news.

### House rules

A space page holds the house rules, and the pages within it are judged by them: a refusal is a commit with a reason, and Klawd reads the reason. The rules the runtime evaluates (see [reflexes](../primitives/reflexes.md)) are the only limits. Nothing asks the model to obey one.

### Films

A film is made after the walk, not during it. The raw record of a walk is kept compressed beside the vault history, and a command replays it to produce frames and sound. Frames, video and audio are never committed. Because the film is a replay, it can be made again, with a different camera or voices, from the same evidence.

## What conky provides here

| Part of the house | Conky primitive |
|---|---|
| Every perception and every act is a signed commit | [Pages and history](../primitives/history.md); `law.write.only` in the [architecture index](../reference/architecture.md#law.write.only) |
| Senses that set fields, a pressure that rises | [Reflexes](../primitives/reflexes.md) |
| House rules, the household as a space, what is handed down | [Spaces](../primitives/spaces.md) |
| Klawd, its asks, its answers as pages, the diary | [Characters](../primitives/characters.md) |
| The engine, the connector and the hands page | [The edge](../primitives/edge.md), [connectors](../reference/connectors.md) |
| The stack as a whole | [The stack](../primitives/README.md) |

Nothing here is a new runtime feature. The house is built from the words that the [lemonade stand](lemonade.md) uses, in larger numbers.

## Where it stands

| Built and shown | Not yet |
|---|---|
| The engine host builds and answers; rooms, things, people and the clock are written as pages. | The game's own free will running the housemates. A stand-in runs them. |
| A connector that writes what Klawd perceives and acts on its hands page. | Housemates that talk to Klawd reliably. Their words often do not reach it. |
| Senses as pages within the character; a diary; a memory and a sense for what changed. | A character that acts like another occupant. It still stands still too often, and walks into walls. |
| Films made by replaying a kept run, and a recorded walk to judge a film against. | A run that escalates. The intensity does not yet ladder up, move around and evolve. |
| | Speech bubbles, voices and a camera in the film, and a live walk with the senses on a small model, sealed and filmed. |

The honest summary: the machinery works end to end, and the character does not yet behave like a person in the house. In the best recorded walk so far, every walk Klawd was asked to make arrived, and it still took most of the house's changes as ordinary.

## Try it

The house is not runnable from this repository. It needs a copy of the game, and its code lives outside this repository. To see the same loop with nothing to install, run the [lemonade stand](lemonade.md) or play [the Oregon Trail](oregon.md): they use the same pages, the same reflexes and the same connector idea at a smaller scale.
