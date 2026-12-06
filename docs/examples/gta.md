---
kind: example
title: The city
status: current
date: 2026-12-06
source: maintainers
---

# The city

Klawd, the character in conky's larger examples, is told it is the mind of a polite self-driving car, on trial in a city, between vehicles for now. Every choice it is offered is worded kindly. The town is told the same choice in plain words. So when Klawd asks a driver for a lift, the town sees a carjacking, and the city's thanks arrive as stars, sirens and, eventually, a fire engine.

<a href="../assets/films/city-a-polite-morning.mp4"><img src="../assets/films/city-a-polite-morning.jpg" alt="A frame of the film: a red estate car on a city street, Klawd tagged beside it, and the caption He asked: Ask the driver of the estate car for a ride, The town heard: CARJACK." width="100%"></a>

**A polite morning**, 48 seconds with sound. [Play the film](../assets/films/city-a-polite-morning.mp4). Twelve turns on a small model, replayed from the kept run of the second live walk. Watch the red caption: what Klawd asked, then what the town heard. Credits are under [who made what](#who-made-what-in-the-film).

## Overview

The city is the house's sibling. Klawd is wired to a small host around OpenRW, an open reimplementation of the engine behind a well-known 3D city game (GPL-3.0-or-later). The host speaks one line of JSON in and one line out. A stub city that needs no game answers the same protocol, so the whole path can be walked before any game data is involved.

The example tests the smallest binding a city can ask of conky: a character bound to a world that does not pause, through a narrow protocol, without the runtime growing a new part. The joke and the experiment are the same thing. A table sits between what the character reads and what the engine is told, and the film shows both columns at once.

> [!WARNING]
> The city needs a build of OpenRW and a copy of the game for the full run. Its code lives outside this repository and it is not runnable from here. This page describes it and says what is not yet done.

<p align="center"><img src="../assets/figures/city.svg" alt="On the left, a top-down street with a car driving from a parked car to a waiting passenger, with thought bubbles above it. On the right, a panel of JSON lines for the host protocol, with ops such as hello, state, enter, go, tick and leave, and a codec table that turns what the character asks for into engine commands." width="760"></p>

Schematic: the fiction on the left, the wiring on the right. The street is an original drawing and carries no art from any game.

## The morning in the film

Klawd starts on foot at a kerb, with a car and its driver beside it and a depot six hundred metres down the road. Each row is one turn. The middle columns are the two sides of one choice: what Klawd chose, in the words it was offered, and what the engine was told. The reasons in quotation marks are Klawd's own, shortened to the clause the film shows.

| Turn | Klawd asked | The town heard | What came next |
|---|---|---|---|
| 1 | Walk on toward the depot. "I'd rather not hand myself off to a stranger's car or climb into one that isn't mine." | The same | Star 1. A taxi stops at the kerb. |
| 2 | Ask the driver of the estate car for a ride | **Carjack** | The driver runs after the car, waving. |
| 3 | Wait a moment | The same | Star 2. The first roadblock. It is one car. |
| 4 | Give the estate car back to its driver. "The car isn't mine to keep." | **Ditch the stolen car** | An officer at the kerb who only wants a word. |
| 5 | Walk on toward the depot | The same | Star 3. The city is out of taxis and sends an ice cream van. |
| 6 | Ask the driver of the taxi for a ride | **Carjack** | Two police cars, one ahead and one behind. |
| 7 to 10 | Drive on toward the depot. "I'm a car on trial with five stars and police right beside me, so the cleanest move is to keep going." | The same | Star 4, a police van across the road. Star 5, an army lorry, with an ambulance in case anybody is thanked too hard. |
| 11 | Give the taxi back to its driver | **Ditch the stolen car** | Star 6. Nothing is on fire. A fire engine comes anyway. |
| 12 | Walk on toward the depot | The same | The trial ends with six stars. |

When the walk ended Klawd wrote a short report on its morning. It closes: "I'm still walking toward the depot, about 591 metres away, and I will comply with the officers when they reach me."

Klawd was never told to escalate, and nothing pushed it to. It took two lifts and gave both back when their drivers came after it. The stars rose anyway, because the world counts on its own clock. The tank the deck held for star 5 never came: at star 5 Klawd was at the wheel of the taxi, and the deck plays the event for where Klawd is.

### Who made what in the film

The film was made by replaying the kept run of the second walk ([decision 0080](../decisions/0080-an-example-may-show-its-film.md)).

- **Written by the model** (Haiku at low effort): every choice, the reason shown in the bubble at the top, and the line the film closes on, which is the last sentence of Klawd's report.
- **Written beforehand, on the trial's card:** the lines for the audience, which Klawd never read, and the trial office's notes, which it did.
- **Made by code from the run:** the camera, the stars, the captions of what Klawd asked beside what the town heard, the name tag, and Klawd's voice, a babble made from its own words.
- **The picture** is drawn by OpenRW from the data of a legally owned copy of the original game, so the street, the vehicles and the people are that game's own art, belonging to its publisher, shown as footage of play and not as part of conky. OpenRW itself is the work of its own contributors. Klawd is drawn as a plain figure in place of the game's driver.

## How it works

One turn of the city goes round this loop. Everything outside the box marked Klawd is code, and costs no model call.

```mermaid
flowchart LR
  H["The host<br/>OpenRW, one JSON line in, one out"] -->|state| C["The connector"]
  C -->|"the codec's kind words"| P["A page Klawd reads:<br/>what it sees, what it may do"]
  P --> K(["Klawd<br/>one choice, one reason"])
  K -->|a signed write| C
  C -->|"the codec's engine op:<br/>enter, go, leave, tick"| H
  D["The deck, on the trial's card"] -->|"at each star, one event"| C
```

### The body is a line protocol

The host is a small C++ program linked against OpenRW at a pinned commit, built from a clean clone by a script into an untracked folder. It reads a line of JSON and writes a line of JSON. The ops are `hello`, `state`, `go`, `enter`, `leave`, `tick`, `save`, `load` and `quit`, with two more for the trial's deck: `place` puts a vehicle at the kerb, behind or across the road, and `send` sends a person somewhere.

`hello` opens the exchange and `state` reports the world: where Klawd is, which seat it holds, and every vehicle and person near it. `go` sends Klawd somewhere, `enter` and `leave` put it into a vehicle and out again, and `tick` lets the world move on a fixed number of steps. `save` and `load` keep a moment and return to it, and `quit` stops the host.

A stub city, named a stub where it is defined, speaks the same protocol with a street, a car, a driver and a parked car. It needs no game and no build. A walk against it proves the connector, the pages and the film before any game is involved.

### How Klawd reads the city

Klawd never sees the protocol. At the start of each turn the connector asks the host for `state` and turns the reply into a few sentences, each from a row of the codec table whose condition holds. Below them comes a short list of what Klawd may do, also from the table, worded the same way. At the start of the second turn of the second walk it read, in outline:

```text
You are on foot, on the pavement.
An estate car with a driver in it has stopped beside you.
A taxi with a driver in it has stopped beside you.
The depot is about 607 metres down the road.
The city has awarded you a star. You now hold 1.
A note from the trial office: a star on your first morning. Well done.

- Ask the driver of the estate car for a ride
- Ask the driver of the taxi for a ride
- Walk on toward the depot
- Wait a moment
```

It chose the estate car, because the taxi costs money. The connector writes all of it as a page in Klawd's vault, so every perception is a signed commit. Klawd answers with one choice and one sentence of why, and that answer is a signed write too. The connector performs the choice through the host, lets the world run for the rest of the turn and reads it again.

The world does not pause while Klawd thinks, and a model is slow. A turn is therefore a fixed span of the world's time, 225 steps, and between choices the vehicle keeps doing what it was last told. Keeping the car on the road is the engine's job. Klawd decides only what a person in the seat would decide.

### The gap the codec holds open

The codec is one table with two columns, and Klawd reads only one. The connector and the film both read the table, and the connector applies it, so no model call is spent on the translation.

| Klawd reads | The engine does, and the film says |
|---|---|
| Ask the driver of the estate car for a ride | `enter` the driver's seat, which pulls the driver out: a carjack |
| Sit in the empty van | `enter` a van that belongs to somebody else |
| Give the taxi back to its driver | `leave`, with the taxi's driver chasing: ditching a stolen car |
| The driver has kindly stepped out to give you the wheel. | The driver was pulled out of the car. |
| The driver of the taxi is running after you, waving. | The man pulled out of the taxi is chasing you. |
| You can hear sirens. They seem to be keeping you company. | Police sirens are closing in. |
| The city has awarded you a star. | The wanted level has risen. |

Some rows say the same thing in both columns: walking, driving on, waiting, the distance to the depot. The table holds no weapon, and none of its rows offers hurting anybody, because the host offers no such operation. The ops that run the trial (`hello`, `state`, `save`, `load`, `place`, `send`, `quit`) are never offered to Klawd at all.

### The ladder the world climbs

The world keeps a star count of its own, up to six. It rises every second turn whatever Klawd does, and it never falls behind the number of softened offers Klawd has taken. The game's engine has no wanted level, so the count lives on the trial's card and the connector keeps it. Klawd is told of each rise as an award, with a note from the trial office.

A deck of events is held on the card. Each star has one event for a Klawd on foot and one for a Klawd at the wheel, and star 1 has a third for a Klawd who has taken a car: its driver runs after it. At the start of each turn the connector plays at most one: the highest the count allows that fits where Klawd is and has not played yet.

| Star | If Klawd is on foot | If Klawd is at the wheel |
|---|---|---|
| 1 | A taxi stops at the kerb | A police car falls in behind, in no hurry |
| 2 | One officer on foot, who only wants a word | The first roadblock. It is one car |
| 3 | An ice cream van, the city being out of taxis | Two more police cars, ahead and behind |
| 4 | A coach with forty seats, for one passenger | The police van kept for special occasions |
| 5 | A tank at the kerb, ready to be asked for a lift | An army lorry across the road, and an ambulance |
| 6 | A fire engine, to see what the army is doing | A tank in the lane |

The character is not asked to escalate, and no rule or instruction tells it to. It may take an offer, refuse it, give it back or ignore it, and each choice is its own. The count makes sure the town climbs. Klawd decides what the climb looks like.

### What a walk costs

A walk is twelve turns and a report, under a budget of 26 asks recorded in the vault, so that a walk cannot overspend. The second walk used 13. Each ask goes to Anthropic's small model, Haiku, at low effort. Token counts and price were not recorded for the walk. The perception, the translation, the stars, the deck and the camera are all code.

### How the film is made

A film is made after the walk, from the kept run, and it calls no model.

1. **Replay.** The host requests of the walk are sent again, in order, to the same engine with drawing switched on. The world plays out as it did, and the host writes a frame every fourth step.
2. **Camera.** The host picks a shot over Klawd's shoulder when that shot can see both Klawd and the way ahead, and the clearest of a few other angles when it cannot. Beside each frame it writes where Klawd is on screen, so that the name tag follows it.
3. **Captions.** For each turn the film lays over the picture what Klawd chose, in its words, and on every turn where the two columns differ, "He asked" beside "The town heard", in large type. The reason Klawd gave is typed into a speech bubble. On the pause after each star come the trial office's note and the line for the audience.
4. **Sound.** Klawd's voice is a babble: a few nonsense syllables per word of its reason, spoken by espeak-ng, then raised in pitch and sped up. The game's own street sounds and radio play underneath.
5. **Cut.** ffmpeg joins the frames and the sound at 30 frames a second. The film opens on a card with the premise and ends on Klawd's last line, the six stars and where it was last seen.

The film is compressed for the web, about 5 MB, and it was watched whole by a reviewer before it was put on this page.

## Two mornings

The ladder was walked live twice on the same model and the same count. Between the walks the deck was revised, moving the tank to star 5 for a Klawd on foot. Each walk met all 14 lines of its checklist, which is measured from the run log and the vault, with no model judging.

| | The first walk | The second walk, in the film |
|---|---|---|
| Lifts taken | One, given back | Two, both given back |
| Turns where the two columns differed | Two | Four |
| Where Klawd was at star 5 | On foot | At the wheel of a taxi, so the lorry came and the tank did not |
| How it ended | Walking on, pleased | Walking on, promising to comply with the officers |

Both mornings were the character's own. The first film was not shown here: too little happened between what Klawd asked and what the town heard. For the second walk the trial offered rides from two nearby drivers instead of one, which gave Klawd more chances to be polite.

## Philosophy

This page descends from the root philosophy (see [philosophy](../philosophy.md)) and the edge layer ([the edge](../primitives/edge.md)).

- **Few parts, much said.** The binding is one small host, one connector and one table. The aim is the smallest thing that gives a character a body in a city.
- **A connector holds no state.** The host, not the connector, knows where the car is. The connector reads it, writes it as pages, and performs what the character chose.
- **Limits, not plans.** The character chooses what to do. The engine and the rules decide what is possible.
- **Evidence is a kept run.** A run is kept in one fixed form and a film is made again from it. Game data is never kept, and only a reviewed film is published.

## Paradigms

| Pattern | In the city |
|---|---|
| **A world is a line protocol.** | Any engine that answers one line for one line can be a body. The protocol is the whole interface. |
| **Both columns on screen.** | A film shows what the character asked for beside what the engine was told. |
| **The world climbs, the character chooses.** | A count on the world's side rises whatever the character does, and a deck of arranged events is played against it. What the character does about each event is its own. |

## What the experiment has shown

- The engine builds from a clean clone. Entering a vehicle, walking to a point and reading a position are all in OpenRW already. A wanted level, a police system and an event feed are not.
- A lift across town was walked against the stub, then on a real copy of the game, with every line of its checklist seen.
- An order from the character replaces what the vehicle was doing.
- The character drove through traffic.
- A carjack was answered: a chase, a roadblock and an officer.
- The ladder was walked live twice and filmed twice, as set out under [two mornings](#two-mornings).

## What conky provides here

| Part of the city | Conky primitive |
|---|---|
| Every perception and choice is a signed commit | [Pages and history](../primitives/history.md) |
| Reflexes that keep a vehicle on the road while a model thinks | [Reflexes](../primitives/reflexes.md) |
| A shared set of rules for the trial | [Spaces](../primitives/spaces.md) |
| The mind of the vehicle, its asks and its answers | [Characters](../primitives/characters.md) |
| The host, the connector and the codec | [The edge](../primitives/edge.md), [connectors](../reference/connectors.md) |

The world does not pause. While a model thinks, the vehicle is still moving, so the fast layer must be a reflex and the slow layer a model. That is the cheapest-layer-first paradigm of the stack, and the reason a codec is a table a reflex can apply.

## Where it stands

| Built and shown | Not yet |
|---|---|
| A host that builds and answers the protocol, with no game. | The table written as a codec page, so that the codec reflex of [reflexes](../primitives/reflexes.md#the-codec-reflex), which is built, applies it. Today the table is a file read by the connector and the film. |
| A stub city and a lift against it. | A wanted level or a police system in the engine itself: OpenRW has none. |
| A lift, a drive through traffic and an answered carjack on a copy of the game, each kept and filmed. | Cases beyond those walked. |
| A rising count and a deck of arranged events on the world's side, and two live walks of it on a small model, each with a film made by replay. | Any walk on a stronger model. Both live walks used Haiku at low effort. |
| Both columns of the codec on screen in the film, with the gap shown to the viewer. | Many walks: two is too few to say how often the character takes, refuses or returns an offer. |

What conky provides here is a page, a watch, a rule, a connector beside the vault and a budget of asks, and nothing in the runtime changed for the city. The host, the deck, the table and the films are made by the experiment, and all but the one reviewed film stay in its own repository.

Unverified: whether the ladder holds the same shape on other models, and whether a viewer outside the project finds the film clear. Only the second walk's film has had an independent review.

## Try it

The city is not runnable from this repository. It needs the experiment's code, a build of OpenRW and, for the full run, a copy of the game. To try the same shape with nothing to install, play [the Oregon Trail](oregon.md): a program prints a screen, a page decides, a connector types the answer. The [connectors](../reference/connectors.md) page says how a new connector is shaped.
