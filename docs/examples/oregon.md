---
kind: use-case
title: Oregon Trail
status: current
date: 2026-11-20
source: maintainers
---

# Oregon Trail

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-layers.dark.svg">
<img src="../assets/figures/fig-layers.light.svg" alt="Seven layers." width="800">
</picture>

: agents that have to reach Oregon alive

The Oregon Trail (MECC, 1992) is an educational game about 19th-century
westward expansion. A party of settlers travels from Missouri to Oregon,
managing food, health, supplies and navigating hazards. This use case
describes how Conky bridges the game so that characters in the vault
are the party.

Part of this is built: a simplified trail game runs through the terminal
connector, and a reflex page plays it by typing 1 at every choice. The
full Oregon Trail Deluxe running in DOSBox is designed but not built.

## The bridge

The terminal connector starts the game in a pseudo-terminal, writes the
screen text to a page and types whatever the hands page says. Screens
are written at settle intervals, keys are sent when the hands page
changes.

Game -> Terminal Connector (PTY) -> Vault -> Terminal Connector -> Game

## Connector: terminal

The terminal connector creates two pages:

- Screen: The last 60 lines of output, with control sequences removed.
  Field turn counts screens. Field ended says why the run stopped.
- Hands: keys holds text to send. turn says which screen the keys
  answer. The connector sends the keys when both match.

For the real Oregon Trail Deluxe, DOSBox is the terminal program.
For the simplified trail game (at tests/games/trail.py), it runs directly.

The simplified game has five stretches of road, numbered choices at
each, no randomness. See the full walkthrough in playing-a-program.md.

## Layers of perception

### Raw surface

The screen page body holds the game's text:

THE LONG ROAD WEST
A wagon, four people, thirty sacks of supplies and five stretches.

Stretch 1 of 5: The farm road.
Day 0, supplies 30. The party is comfortable.
  1. Push on
  2. Rest a day
  3. Hunt

### Codec (planned)

A codec would extract structured fields from the screen text:

bindings:
  - from: text matching Day (d+), supplies (d+)
    to: trail.day, trail.supplies

Without a codec, the character sees the full screen text and a model
parses it.

### Perception layers

1. Reflex: A watch on screen computes supplies from the body text
   using captures, at no model call.
2. Faculty: A small model checks whether supplies are critically low.
3. Character: The party member is asked only when their domain is
   relevant.

## Who lives in the vault

### Ma - the quartermaster

Ma watches supplies. Her reflex chooses Rest when supplies drop below 20.

### Jed - the hunter

Jed watches for hunting opportunities. His reflex chooses Hunt when
supplies are below 15 and the screen mentions hunting.

### Doc - the medic

Doc is a faculty: a small model asked when someone is ill or hurt.
Prompt: The party is sick or hurt. Which action should we take?

### Tully - the scout

Tully watches for river crossings or landmarks. A small model is asked
when the river appears.

### Party rules space

Rules say: Jed may not hunt when supplies are above 60 (no waste).
The party must rest when health is low.

## Outward action

The hands page is written by whatever party member is reacting:

keys: "2"
turn: 5

The connector types the key followed by enter when the turn matches
the current screen.

## The history it leaves

Every screen and every key press is a signed change. The full history
of the run can be read with conky log.

## What this shows

This use case shows the terminal connector bridging a text-based game.
Multiple characters each react to different parts of the screen: Ma
watches supplies, Jed watches for hunting, Tully watches for rivers.
Each reacts at the cheapest layer: a reflex for routine decisions, a
faculty for familiar situations, the character for novel ones.

## See also

- Playing a program (guide)
- Connectors reference
- Oregon Trail figure (assets/figures/)
