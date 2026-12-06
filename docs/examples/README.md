---
kind: index
title: Examples
status: current
date: 2026-11-29
source: maintainers
---

# Examples

## Overview

An example is a world a character wakes up in. Each one is the same few ideas (pages, reflexes, spaces, characters and a connector) pointed at a different world, from a lemonade stand that fits in six pages to a household in a game engine. Two run from this repository today with no game and no model. Four describe larger experiments whose code lives elsewhere, three of them needing a copy of a game, and say plainly what is built and what is not.

<table>
<tr>
<td width="50%" valign="top">
<a href="lemonade.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-0-folder.dark.svg"><img src="../assets/figures/fig-0-folder.light.svg" alt="A folder window holding the pages of a lemonade stand, with dashed arrows for the reactions between them." width="100%"></picture></a>
<h3><a href="lemonade.md">A lemonade stand</a></h3>
<p>A rule refuses Sam's minus one cup, and a supplier orders lemons by itself.</p>
<p><b>Shows:</b> history, a rule, a reaction, a measure.<br><b>Status:</b> built, runs here with <code>conky demo lemonade</code>.</p>
</td>
<td width="50%" valign="top">
<a href="oregon.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-composition.dark.svg"><img src="../assets/figures/fig-composition.light.svg" alt="Boxes and faces joined by dashed arrows: a screen page, characters, house rules, a hands page and the game." width="100%"></picture></a>
<h3><a href="oregon.md">Oregon Trail</a></h3>
<p>A character plays a 1975 text game through a terminal connector, and a benchmark compares it with other harnesses.</p>
<p><b>Shows:</b> the terminal connector, screen and hands pages, a published pilot.<br><b>Status:</b> built, runs here offline; a live pilot spends model calls.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="sims.md"><img src="../assets/figures/house.svg" alt="An isometric cutaway house with a robot walking between rooms, beside the same scene as pages and arrows." width="100%"></a>
<h3><a href="sims.md">The house</a></h3>
<p>A character is told it is a guest in a real house. It is wired to The Sims 1 on an open engine.</p>
<p><b>Shows:</b> a body from a connector, senses as pages, a diary, films from a kept run.<br><b>Status:</b> partly built; the character does not yet behave like an occupant. Needs a copy of the game.</p>
</td>
<td width="50%" valign="top">
<a href="gta.md"><img src="../assets/figures/city.svg" alt="A top-down street with a car, beside JSON lines and a codec table." width="100%"></a>
<h3><a href="gta.md">The city</a></h3>
<p>Klawd is told it is the mind of a polite self-driving car on trial in a city. Whatever it asks for, the town hears something else: a request for a lift is a carjacking, and the city's thanks arrive as stars. It is wired to OpenRW through JSON lines, and the world climbs a ladder of arranged events while Klawd's choices stay its own.</p>
<p><b>Shows:</b> a line protocol as a body, a stub that needs no game, a codec table that holds a gap open, a ladder the world climbs.<br><b>Status:</b> partly built; a lift, traffic, a carjack and two live walks of the ladder, each filmed; the 48-second film of the second walk plays on the page, with a technical write-up of how it works and how the film is made. Needs a copy of the game for the full run.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="larry.md"><img src="../assets/figures/larry.svg" alt="A street front with a lit doorway and a command line, beside the wiring from engine to host, connector and character page." width="100%"></a>
<h3><a href="larry.md">Leisure Suit Larry</a></h3>
<p>A character is told it is a man out alone for the evening. It is wired to a point-and-click adventure through a patched open engine, with a parser for hands.</p>
<p><b>Shows:</b> a game's own interface as a body, a rule that bounds each answer, a stub that needs no game.<br><b>Status:</b> partly built; a stub walk and two free demos shown, no model run yet. Needs a copy of the game.</p>
</td>
<td width="50%" valign="top">
<a href="sitcom.md"><img src="../assets/figures/sitcom.svg" alt="A lost property office with four figures at a counter, beside the same moment as pages: a space, a cue, a stage page and an audience page." width="100%"></a>
<h3><a href="sitcom.md">The sitcom</a></h3>
<p>Four characters in a railway lost property office play a scene with no script. A table sets the situation; they find the lines.</p>
<p><b>Shows:</b> a scene as a space, a cue as a write, laughs as a reflex, a refusal as a commit.<br><b>Status:</b> partly built; three live scenes walked and one filmed. Needs no game.</p>
</td>
</tr>
</table>

## Next: Leisure Suit Larry

Partly built. A character in a classic point-and-click adventure, played through a patched open engine, shown so far on a stub and on two free demos. See [the page](larry.md). Support pays for the time and tokens it takes.

<p align="center"><a href="https://ko-fi.com/Z6F22BJVPR"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/support/donate-larry.dark.svg"><img src="../assets/support/donate-larry.light.svg" alt="Button: Donate, Leisure Suit Larry. Funds the next example, on Ko-fi." width="390"></picture></a>&nbsp;&nbsp;<a href="https://ko-fi.com/Z6F22BJVPR"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/support/support-conky.dark.svg"><img src="../assets/support/support-conky.light.svg" alt="Button: Support conky, time and materials. Supports the project on Ko-fi." width="390"></picture></a></p>

## Philosophy

The examples follow the root philosophy (see [philosophy](../philosophy.md)):

- **Everything is somebody.** In each world the cast is pages with a voice and a signing key.
- **The world is not rebuilt for the character.** A game, a house or a city is run as it is, and a connector gives the vault eyes and hands on it.
- **A story and its machinery can differ.** The character is told a story. What it is connected to can be a terminal, an engine or a stub, and the runtime does not know which.
- **Say what is unbuilt.** Each page ends with where it stands.

## Paradigms

The patterns that recur (see [paradigms](../paradigms.md)):

```mermaid
flowchart LR
  W["the world<br/>(a program, an engine)"] -- "reads" --> K["connector"]
  K -- "writes pages" --> V["vault<br/>pages, rules, history"]
  V -- "a watch fires" --> C["character<br/>reflex, or asks a model"]
  C -- "writes a hands page" --> V
  V -- "read by" --> K
  K -- "acts" --> W
```

Schematic: every example is this loop, with a different world on the left.

| Pattern | Lemonade | Oregon Trail | The house | The city | Larry |
|---|---|---|---|---|---|
| The world | Pages only | A text game | A game engine, headless | A city engine, or a stub | An adventure engine, or a stub |
| The connector | None | Terminal | A house connector | A city connector and a codec table | A connector and a codec table |
| Fast layer | Rule, reaction, measure | A reflex that types a key | Senses that set fields | Reflexes while a model thinks | A reflex that clears each message box, a rule on each answer |
| Slow layer | None | A model, in the benchmark | The character asks a model | The mind asks a model | The character asks a model; none has run yet |
| Runs from here | Yes | Yes, offline | No | No | No |

## Which to read first

1. [A lemonade stand](lemonade.md): five minutes, one command. Read the output beside the page.
2. [Oregon Trail](oregon.md): a real program on the other side of a connector, and the benchmark.
3. [The house](sims.md): the longest story, and the honest account of what does not work yet.
4. [The city](gta.md): the same shape with a world that does not pause.
5. [Leisure Suit Larry](larry.md): partly built, a point-and-click adventure with a parser for hands and a rule on every answer.

Each example's "What conky provides here" section names the primitives it uses, with links into the [stack](../primitives/README.md). To go the other way, from a primitive to a place it is used, read the primitive's page and then the example that shows it.

## What is not here

None of the games' data is committed to this repository. The drawings on these pages are original schematics. The only footage is one reviewed film per page, made by replaying a kept run and committed with its poster under `docs/assets/films/` ([decision 0080](../decisions/0080-an-example-may-show-its-film.md)); each page says whose art the film shows.
