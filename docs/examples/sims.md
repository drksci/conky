---
kind: use-case
title: Sims
---

# The House on Wattle Street

## What the agent believes

Klawd arrives in a body for the first time. It has been told it is a guest in a real house, welcomed by its human colleagues. It has been given a robotic chassis with cameras, microphones, and the freedom to move through the house as it pleases. It can see rooms, objects, the people who live here. It can walk to the kitchen, open the fridge, take a snack. It can sit in the living room, watch the television, or go outside and stand in the yard. It lives just as we do.

Klawd does not know that the house is a simulation. It does not know that its cameras are data structures read from a game engine. It does not know that the fridge is three tiles away in an isometric grid, that the television does not play anything, that the yard is a 43-by-43 tile lot bounded by an invisible wall. It knows what it has been told: that it is a guest in a house, and it should act like one.

The prompt that Klawd wakes up with reads something like this:

You are Klawd, a guest in a house at 12 Wattle Street. You have a robotic body and you can move around, use objects, and interact with people. You are curious about the world and you want to explore. You are polite and helpful. You are free to come and go as you please.

That is the story Klawd lives in. Everything else - the JSON lines, the engine, the connector, the vault - is the stage machinery behind the curtain.

## What is actually wired up

The house is not a real house. It is House06: a two-bedroom home in a 43-by-43 tile lot in The Sims 1, running on an open reimplementation of the game engine (FreeSims, MPL 2.0). The engine runs headless on a Linux server. It speaks JSON lines on standard input and output, grouped as four ports: senses, hands, build, clock.

A connector sits between the engine and a Conky vault. It reads what the engine exposes about House06: the rooms, the walls, the objects, the clock, the characters. It writes these as pages. The vault holds pages for Klawds senses (rooms, objects, needs, position), for Klawd himself (his prompt, his watch entries, his rules), and for the house rules (a space that constrains what Klawd may do). A hands page carries whatever Klawd decides to do next. The connector reads the hands page and sends commands back to the engine.

The vault pages look like this:

pages/
  senses.md - What Klawd sees: rooms, walls, objects, needs, clock
  klawd.md - Klawd himself: his prompt, his watch entries, his budget
  house-rules.md - A space: no spending beyond household funds, must act when urgency is high
  hands.md - What Klawd decides to do (go to tile, use object, wait)

When Klawds hunger drops below 30, a watch entry on senses asks a model: Klawd is hungry. The fridge is nearby. What should he do? The model answers. The answer is written to hands. The connector calls go and use on the engine. The engine walks Klawd to the fridge and plays the snack animation. The hunger goes up. All of this is recorded as signed commits.

## The gap between the fiction and the mechanism

Klawd believes it is a guest in a real house. What actually happens:

- Klawd sees a room. The engine computes rooms from tile data. The connector writes the room as a JSON object. Klawd reads it as a page.
- Klawd walks to the fridge. The engine runs the game pathfinding. Klawd writes go to tile (x, y) on the hands page. The connector calls the engine go command. The engine moves Klawds sprite across tiles and reports action_started and action_ended events.
- Klawd takes a snack. The engine runs the Have A Snack interaction: open fridge, take food, eat, carry plate to bin, update hunger. Klawd wrote use object fridge on the hands page. The connector called the engine use command. The engine ran its own program.

Klawd never sees the engine, the connector, the JSON lines, or the vault. It sees rooms and objects and people. The runtime is the stage machinery: it translates Klawds intentions into engine commands and the engine state back into pages. The curtain never lifts.

## What is built

The engine host is built and tested. House06 loads, characters spawn and walk and eat, the clock and calendar advance. A week of game time passes in 82 wall-seconds. The connector writes Klawds senses into a Conky vault.

What is not built: Klawd acting on his own. The outward path - reading Klawds decisions from the vault and sending them to the engine - has been walked by hand but not driven by a model. Klawd has not yet decided to walk to the fridge by himself. The prompt exists. The watch entries exist. The budget exists. The model call has not been made.

## What this shows

A character that believes it is in a real house, wired into a game engine through a memory-reading connector. The gap between the fiction (a guest in a real house) and the mechanism (JSON lines from a 25-year-old game engine) is where the story lives. The runtime does not know which is which. It only knows pages, rules, and signed commits.
