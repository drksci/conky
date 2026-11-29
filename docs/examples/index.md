---
kind: examples-index
title: Examples
---

# Examples

These pages describe how Conky bridges the outside world - a game, a program, a physical sensor - so that characters in the vault perceive the outside and act on it. Each example traces the same path: stimulus through a connector, perception through reflexes or model calls, action back through the connector.

| Example | What it bridges | Status |
|---|---|---|
| [The Sims 1](sims) | A life simulation engine, through an open reimplementation of the game (FreeSims, MPL 2.0) | Host built, inward connector built, character not yet autonomous |
| [Oregon Trail](oregon) | A text-based trail game through the terminal connector | Simplified trail playable by reflex; full game and model-driven party not yet built |
| [GTA III](gta) | A real-time 3D open-world game, through a memory reader (designed) | Nothing built; architecture designed for layered reflexes |

## The bridging path

Every example follows the same architecture. A connector beside the vault reads the outside surface and writes it as pages. Characters in the vault perceive the outside through these pages - first by reflex (a watch entry with set, no model call), then by faculty (a small model on a budget), then by character (the pages own provider). What the character decides is written to a hands page, and the connector reads it and acts on the outside.

The bridge flows: Game or program to Connector to Raw surface to Codec (planned) to Page to Character to Intention to Hands to Connector to Game or program. Connectors hold no state. Every screen, every decision, every action is a signed commit in the history.
