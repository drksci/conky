---
kind: use-case
title: Sims
---

# The Sims 1: a household seen from inside

Imagine a house on a sunny lot. Inside, a woman named Ada stands in her kitchen. She is hungry. The fridge is three tiles away. She could walk there and take a snack. But Ada has no one controlling her. The player is not at the keyboard.

What Ada has is a vault: a folder of Markdown pages that describe her world. Her needs, her position, the objects in the room, the rooms themselves, the time of day - all are pages. And Ada herself is a page, with a prompt that tells her who she is.

The house engine runs on a headless server in C#. It speaks JSON lines. A connector between the engine and the vault writes what Ada senses into pages and reads what she decides back into the engine. Every tick, every walk, every snack is a signed commit.

This experiment lives in conky-asylum, the optional experiments repository. It is the real thing: a memory-reading connector paired with an open reimplementation of The Sims 1 engine (FreeSims, MPL 2.0). The house host loads an actual house of the game - House06, a two-bedroom home with a kitchen, living room, furniture, appliances - from the owner own copy of the game. No game files are in the repository.

## What the connected house looks like

The connector polls the engine every tick and writes what Ada senses into her vault. The vault looks like this:

pages/senses.md - What Ada sees: rooms, walls, objects, her own needs.
pages/ada.md - Ada herself: her identity, her prompt, her watch entries.
pages/house-rules.md - A space with each rules that bind Ada.
pages/hands.md - What Ada decides to do next.

ada.md has a watch entry that reacts to every senses write. When Ada hunger drops below 30, it asks a small model. The model answers. The answer becomes a hands page write. The connector reads hands and sends go and use commands to the engine. The engine walks Ada to the fridge and starts the snack animation.

The history records all of it. Every signed commit proves what Ada sensed, what she thought, and what she did. No replaying the game. No model calls to read the history.

## What is built and what is not

The house host is built and tested on a real game. House06 loads. Ada can be spawned, walked across tiles, and made to take a snack from the fridge. A week of game time passes in 82 wall-seconds. The connector writes Ada senses into a Conky vault and has been walked by hand.

What is not built: Ada acting on her own. The connector outward path - reading Ada decisions from the vault and sending them to the engine - has been tested only with a stub in place of a model. Ada has not yet decided to walk to the fridge by herself. That is the next step.

## What this shows

A memory-reading connector. The host reads the game engine state through an open reimplementation, not through pixels or screen scraping. The connector writes structured JSON as pages. The perception chain from raw state to character awareness is the same one any structured-surface game would use.
