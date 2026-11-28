---
kind: use-case
title: GTA III
---

# GTA III: an agent in Liberty City

Liberty City, 2001. You are Claude. You have just been left for dead by your girlfriend in a botched bank heist. You are about to be picked up by a mobster, launched into a criminal career spanning the whole city. But in this version, you are not the player. You are a page - a file in a Git repository named claude.md - with a prompt that says who you are and a watch entry that asks a model what to do next.

The game runs in a window. A memory reader process reads the game internal state at intervals: Claudes position (x, y, z), his health, his armour, his money, his wanted level, the car he is driving, the mission he is on, the police nearby. It writes this as a structured JSON tree to a connector. The connector writes it to vault pages. On the outward side, the connector reads the hands page and sends keystrokes or script commands to the game.

This is not built. It is a design. No connector exists for GTA III yet. No memory reader has been written. What exists is the architecture it would use, which is the same one every other connector uses: a process beside the vault that holds no state, writes what it senses as pages, and acts on what the pages say.

## The problem GTA III poses

GTA III does not pause. While a model thinks about which way to escape, Claude is still driving. The car can crash, the police can catch up, the health can drop to zero. A model call that takes two seconds is an eternity in Liberty City.

The solution is layered reflexes. A reflex - a watch entry with set, no model call - handles immediate survival: brake when the car is about to hit a wall, swerve when gunfire comes from the left, keep the car on the road. These run every tick, cost nothing, and keep Claude alive while the model ponders the tactical situation.

The tactical layer uses a small model on a metered budget. It is asked when the situation changes: a new mission objective, a wanted level increase, a nearby safehouse. It answers in under a second or the last reflex action stands. The strategic layer - which missions to take, moral choices - uses the most capable provider and is asked only when the situation is genuinely new.

Three characters share the vault: Claude (tactical decisions, immediate reactions), Lookout (a pure reflex page that tracks police proximity and escape routes), and Fence (a small-model faculty that handles money and equipment). A Crew rules space binds them: no driving a wreck, no crimes in sight of police, health must stay above 25.

## What this shows

The same architecture handles a real-time 3D game that does not pause. The key pattern is the layered reflex: a cheap, fast reflex keeps the character alive while a slower, more expensive model call makes decisions. The Connector is designed but not built. The reflex architecture is already built and tested on simpler programs.
