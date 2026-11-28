---
kind: use-case
title: Sims
status: current
date: 2026-11-20
source: maintainers
---

# The Sims 1

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-layers.dark.svg">
<img src="../assets/figures/fig-layers.light.svg" alt="Seven layers." width="800">
</picture>

: a household seen from inside

The Sims 1 (Maxis, 2000) is a life simulation viewed from an isometric
2.5D camera. A player controls Sims whose needs, skills, relationships
and home change over time. This use case describes how Conky bridges
The Sims 1 through the house host connector - an open reimplementation
of the engine - so that a character in the vault lives in the house as
a resident and acts from what it senses.

What is built and what is designed are stated. The house host and the
connector that writes senses into a vault are built and tested on a
real house. Characters that act by themselves are not built yet: a
resident can be driven by hand and will one day act through a model
answer. This page describes the full design, not only what is built.

## The bridge

The bridge between Conky and The Sims 1 has four layers:

1. The game engine (FreeSims, MPL 2.0) runs the simulation: needs decay,
   objects work, time passes.
2. HouseHost is a headless C# program that loads a real house of the
   game from the owner's copy. It speaks one JSON object per line on
   standard input and output, grouped as four ports: senses, hands, build
   and clock.
3. The connector sits between the host and the vault. It polls senses on
   a cycle, writes the raw surface to the vault, reads the hands page
   for commands and sends them back to the host. It holds no state.
4. The vault holds pages that represent the resident, the house, the
   rules and the raw surface.

## Connector: the HouseHost

The HouseHost exposes four JSON-line ports:

| Port | Request | What it returns or does |
|---|---|---|
| Senses | state | The whole lot: rooms, walls, floors, objects, characters, clock |
| Senses | events | What happened since last poll |
| Senses | look | What a character sees from its tile position and heading |
| Hands | go | Walk a character to a tile |
| Hands | use | Make a character interact with an object |
| Hands | spawn | Put a new character on the lot |
| Build | add, move, remove | Place, move or remove an object |
| Build | wall, floor | Edit architecture |
| Clock | tick | Run N ticks of the simulation |
| Clock | skip | Fast-forward by a span of sim time |

**Real data tested.** The host loads House06, spawns a character named
Ada, walks her across two tiles and makes her take a snack from the
fridge. Hunger goes from 74 to 91. The engine runs about 18,000 ticks
per second with one character. A week of sim time passes in 82 wall-seconds.
[Full protocol on GitHub.](https://github.com/drksci/conky-asylum/blob/main/house/host/PROTOCOL.md)

## Layers of perception

### Raw surface

The connector writes the host's state response to a senses page. It is
a structured JSON tree:

- Lot: name, width, height.
- Clock: tick, hours, minutes, seconds, day of month, month, year.
- Rooms: each with id, level, outside flag, area, bounds, doorways,
  objects and characters.
- Walls and floors: tile counts by pattern.
- Objects: each with id, name, kind, GUID, position, room.
- Characters: each with id, name, position, room, needs (eight values
  from -100 to 100), current action, queue length.

### Codec (planned)

A codec page would map the raw JSON tree to the resident's page
without a model call:

kind: codec
bindings:
  - from: characters[0].needs
    to: resident.needs
  - from: characters[0].position
    to: resident.position

A codec is written once by a model and applied by reflex. Without one,
the raw state page is the resident's view and a prompt contains the
whole tree.

### Perception layers

1. **Reflex** - A watch on senses computes a measure such as lowest_need
   from the needs array, at no model call.
2. **Faculty** - A small model on a small budget reads the state and
   says whether anything urgent happened.
3. **Character** - The resident's own provider is asked only when the
   faculty flags something.

This matches the notice architecture: the cheapest layer that can deal
with a stimulus does.

## Who lives in the vault

### The resident

A page with fields: needs, position, room, action, queue_length, urgency.
A watch on senses sets urgency from the lowest need. A rule says the
resident may not queue an action that costs more money than the household
has.

### The caretaker (planned)

A background mind on a small budget that watches the house and suggests
maintenance: buy food when the fridge is low, repair broken objects,
pay bills.

### House rules space

A space named house with each rules: no spending beyond household funds,
must act when urgency is high.

## Outward action

When the resident decides what to do, it writes the hands page with
keys (what to do) and turn (which senses this answers). The connector
reads hands on each cycle, sees the new keys for the current turn, and
calls go or use on the host.

## The history it leaves

Every screen write, every character action and every model answer is a
signed commit. The history proves what the character perceived, what it
decided and what the house did - without replaying the game.

## What this shows

This use case shows a **memory-reading connector** - the host reads the
game's engine state through an open reimplementation, not through pixels
or screen scraping. The connector writes what the engine exposes as
structured JSON. The house host is built and tested. The connector that
bridges it to a Conky vault is built for the inward direction. A vault
that contains a resident who acts from model answers is designed but
not yet built.
