---
kind: example
title: The sitcom
status: current
date: 2026-12-06
source: maintainers
---

# The sitcom

## Overview

The sitcom is a scene that plays itself. Four characters share one room: the lost property office of a railway station, in an original show called "Unclaimed". A seed draws a situation and five beats from a table, with no model: the item that was handed in, what each character privately wants, what stands in the way, and how it ends. Then each character writes its own line when its cue comes, with no script. The audience is made by code. A kept scene is filmed afterwards on a small 3D set, with synthetic voices and a laugh track, and making the film calls no model.

The example tests whether a group of characters, given a situation and nothing else, can play a scene that holds together. Everyone speaks, they answer each other by name, an earlier line comes back, and a fact the room was given settles the ending. The runtime needed no change for it.


> [!WARNING]
> The example's code and records live outside this repository, and it is not runnable from here. It needs no game. This page says what is built and what is not.


<p align="center"><img src="../assets/figures/sitcom.svg" alt="On the left, a lost property office seen from the front: shelves, a board, a counter with an item on it, three figures behind it and a claimant in front, speaking. On the right, the same moment as pages: a space holding four character pages, a connector cueing one of them, a stage page of kept lines with one refused line crossed out, and an audience page whose dots are laughs counted by rules." width="760"></p>

Schematic: the room on the left, the pages on the right. Both are original drawings.

## Philosophy

This page descends from the root philosophy (see [philosophy](../philosophy.md)) and the space layer ([spaces](../primitives/spaces.md)).

- **The situation is given and the lines are found.** A table and a seed decide what happens. The characters decide what is said.
- **Limits, not plans.** Nobody tells a character what to say. A rule of the room refuses a line that is too long, or that names something from outside the fiction, and the character is asked once more.
- **Whatever follows from state is a reflex.** Who speaks next, when a beat is over and where the laugh falls are worked out from the lines so far, with no model call. Thought goes into the lines.
- **Pay once.** The film is made from the kept record, and each spoken line is kept by its content, so a film is made again without asking a model or speaking anything again.

## Paradigms

| Pattern | In the example |
|---|---|
| **A scene is a space.** | The office is a space. What everyone knows and the rules of the room are handed down to the four pages within it. |
| **A cue is a write.** | The connector writes a character's cue page, and the character's watch on that page asks its mind for a line. |
| **The laugh is a reflex.** | The audience is a page whose numbers are written by rules over the lines: a callback, a short reply to a long speech, a silence, the line that ends the beat. |
| **A refusal is a commit.** | A line the room refuses is kept in the history as a refusal, with its reason and the attempt. |

## Act one: what the characters believe

Each character is told who it is, its temperament, its voice and what it wants today, and is shown what everyone in the office knows and what has been said so far. The clerk is three days into a trial and believes every word of the manual. The supervisor is sure everyone is hiding something small. The junior has a plan for whatever turns up at the hatch, most of them a little unlawful. The claimant, who arrives partway through, says most of what is found is his. Nobody is told it is in a show, that there is an audience, or that it is answered by a model.


> [!NOTE]
> The text above paraphrases what the characters are told. The exact prompts belong to the experiment, not to conky.


## Act two: what it is wired to

### The situation

A premise is drawn from a table by a seed, with no model: an item, where it was found, an obstacle, each character's want, and five beats. The beats are an arrival, an obstacle, the claimant's entrance, the worst moment and a button, the fact that settles who owns the item. A beat is posted to the office's board when the one before it is over, and a beat can carry a nudge, a private thought handed to one character.

### Who speaks next

A short list of rules picks the next speaker from the lines so far: the clerk opens, someone who has just come in speaks, two people talking for four lines in a row are cut into by whoever has been silent longest, and somebody spoken to answers. A beat is over when it has its lines, or when the room has gone quiet.

### The rules of the room

Three rules sit on the office, and conky evaluates them on every line. A line begins with whom it is said to, chosen from who is on stage. The words keep to thirty. A line that uses a term from a fixed list of things not said here is refused. The list holds names of real people, existing shows and their characters, and words a broadcaster would bleep. A refused line is asked again once, and a second refusal leaves the character silent for that turn. Apart from the rules, every ask is counted, and a scene stops when the budget on its card is spent.

### The film

A kept scene is replayed into a film with no model call: a low-poly 3D set in a browser driven by Playwright (Apache-2.0), voices from Kokoro-82M through kokoro-onnx (Apache-2.0 model, MIT code), an audience mixed from crowd voices by code, and ffmpeg to put them together.

### The form of a run

A scene is a run in the experiment's fixed form: the card that states the trial with its forecast, a record, a compressed log, a bundle of the vault and an eight-line checklist measured from the log and the history, with no model judging it.

## What the experiment has shown

- A stub mind, a stub and not a model, walked the scene and sealed it, and a film was made from the stub walk.
- Three live scenes were walked on the same seed. The first, on a small model at low effort, spoke all four characters and reached the ending in 34 asks, but its lines repeated each other, and one long speech passed a gap in the length rule. The gap was mended, with a test.
- On a larger model at low effort, the next scene lost two characters to the length rule: their lines ran long, both tries were refused, and one of them never spoke. The rule was changed to count only the spoken words and not an action in brackets.
- The third scene, on the larger model, met all eight lines of its checklist in 25 asks. All four spoke and the claimant entered. A character spoken to by name answered at least five times, a callback was heard and the audience laughed five times. The button was reached, the ledger was written, and no kept line ran over thirty words. A film was made from it.
- Whether it is funny is judged by people watching, not measured.

## What conky provides here

| Part of the example | Conky primitive |
|---|---|
| The office handing down rules and context to the four characters | [Spaces](../primitives/spaces.md) |
| Every line, refusal and laugh is a signed commit | [Pages and history](../primitives/history.md) |
| Refusing a line that is too long or names something from outside | [Rules](../reference/rules.md) |
| The four characters, their wants and their asks to a model | [Characters](../primitives/characters.md) |
| The stage connector that cues a character and keeps the script | [The edge](../primitives/edge.md), [connectors](../reference/connectors.md) |

The scene has no world to wait on: time moves only when a line is written, so a slow mind costs nothing. The rules over the lines are the fast layer, and the model only writes lines.

## Where it stands

| Built and shown | Not yet |
|---|---|
| A premise table, a seed and five beats, with no model. | More than one situation walked live. |
| The rules of who speaks next and where the laugh falls, tested. | A run with no beat sheet, the card's other arm. |
| Three live scenes, the last meeting all eight checklist lines. | A count of laughs from real people. |
| A film from a kept scene, with voices, a 3D set and an audience. | The film's caption saying when a line was refused. |

## Try it

The example is not runnable from this repository. To try the same shape with nothing to install, start with [the lemonade stand](lemonade.md): pages, a rule that refuses a write and a reaction, in six pages. The [spaces](../primitives/spaces.md) page says how a space hands down rules and context.
