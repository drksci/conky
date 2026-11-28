---
kind: use-case
title: GTA III
status: current
date: 2026-11-20
source: maintainers
---

# GTA III

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-layers.dark.svg">
<img src="../assets/figures/fig-layers.light.svg" alt="Seven layers." width="800">
</picture>

: an agent in Liberty City

Grand Theft Auto III (Rockstar, 2001) is an open-world action game set
in Liberty City. The player controls Claude, a criminal navigating the
city through missions. This use case describes how Conky would bridge
GTA III so that characters in the vault act as Claude's faculties:
tactical driving, threat detection, money management and moral choices.

Nothing of this is built. It is a design for a memory-reading connector
that reads the game's state through an API shim or memory scanner and
injects input through the game's scripting system.

## The bridge

GTA III (game process) -> Memory Reader -> Connector -> Vault
                                                    -> Connector -> Input Injector -> Game

The game runs in a window or headless. A memory reader process reads
the game's internal state at intervals (position, health, wanted level,
mission state) and writes structured JSON to the connector. The connector
writes it to vault pages. On the outward side, the connector reads the
hands page and sends keystrokes or script commands to the game.

## Connector: memory reader (designed)

GTA III's engine (RenderWare) exposes game state through well-known
memory addresses. A small process would:

1. Read the game process memory at known offsets for: player position
   (x, y, z), health, armour, money, wanted level, current weapon,
   vehicle (health, speed, model), current mission, mission objectives,
   nearby vehicles and NPCs, weather and time of day.
2. Write the structured tree to the connector every 100ms or on change.
3. Read the hands page for keyboard/mouse actions and inject them
   through DirectInput or the game's debug console.

The game has a debug console (RIOT cheat, various mods) that accepts
commands: teleport, give weapon, spawn vehicle, set wanted level. The
outward connector would use this for high-level actions and DirectInput
for moment-to-moment driving.

## Layers of perception

### Raw surface

Structured JSON tree:

player: position (x, y, z), health, armour, money, wanted_level,
current_weapon, vehicle
world: weather, time_hours, time_minutes, gang_territories, nearby_police
mission: name, objective, stage
situational: nearest_safehouse_distance, damage_taken_last_5s

### Codec (planned)

A codec maps the game tree to character pages:

bindings:
  - from: player.health
    to: claude.health
  - from: player.wanted_level
    to: heat.level
  - from: mission.objective
    to: orders.current

### Perception layers

1. Reflex: A watch on senses computes danger from health, wanted level
   and nearby police. A second watch sets evasive when damage is taken.
2. Faculty: A small model watches heat and mission and decides tactical
   actions: flee when wanted, find cover when health is low.
3. Character: Claude is asked only when the tactical situation is new or
   ambiguous: which escape route, steal this car or run, which mission.

## Who lives in the vault

### Claude - the driver / actor

Claude makes tactical decisions. A reflex handles immediate survival
(brake, swerve) while a model call is in flight.

### Lookout - map awareness

A pure reflex page. Updates police proximity and suggests escape routes
from the map data, with no model call.

### Fence - money management

A faculty: a small model that handles money and equipment decisions
without Claude's attention. Asked when money drops below a threshold.

### Conscience - mission selection (planned)

A strategic layer asked only on new missions. Uses the most capable
provider because the decision (which missions to take, moral choices)
is the hardest.

### Crew rules space

Rules say: flee when wanted level is 4+ unless health is above 50.
Don't drive a wreck. Don't let health drop below 25 without healing.

## Timing and the real-time problem

GTA III does not pause for model calls. The connector and reflexes
handle this:

1. Reflexes compute survival actions while a model call is in flight.
2. The model call has a time budget. If it does not answer within
   2 seconds, the last reflex action stands.
3. The connector writes the game state at 10Hz and reads the hands
   page at the same rate. A fast reflex ensures Claude does not crash
   into a wall while the model ponders an escape route.

## Outward action

The hands page carries actions for the connector:

keys: "steer=left accelerate=1 brake=0"
turn: 42

Low-level actions are injected as DirectInput. High-level actions
(teleport, buy weapon) go through the debug console.

## The history it leaves

Every game tick, every reflex and every model call is recorded. The
history can be replayed to trace exactly what Claude saw and did.

## What this shows

This use case shows how multiple rate layers work together: a real-time
game that does not wait, cheap reflexes that keep the character alive,
a tactical faculty that makes decisions under budget, and a strategic
conscience asked only when the situation changes. The three-tier
perception model (reflex to faculty to character) is essential for
any outside program that does not pause.

## See also

- Connectors reference
- Codec idea
- Background minds idea
- Budget reference
