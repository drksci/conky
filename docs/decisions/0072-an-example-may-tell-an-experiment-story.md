---
kind: decision
title: An example may tell an experiment's story
status: accepted
date: 2026-11-29
source: maintainers
arch:
  items:
  - kind: unplaced
    name: examples tell experiments
    text: A page in docs/examples may describe an experiment built on conky, in conky's own words, with nothing of the experiment itself.
---

# 0072 An example may tell an experiment's story

## Context

- [Decision 0068](0068-what-lands-in-this-repository.md) keeps every experiment out of this repository: not its code, its records, its documents or its words.
- A reader learning conky learns fastest from a world a character lives in. The lemonade stand and Oregon Trail run from here, but they are small. The largest uses of conky are experiments that bring a world of their own, such as a household in a game engine or a city in another, and those cannot run from here.
- Pages describing two such experiments were already in `docs/examples/` on main, written without regard to 0068 and inaccurate in places. Removing them loses the clearest picture of what conky is for; keeping them unchanged breaks 0068 without saying so.

## Decision

- A page in `docs/examples/` may describe an experiment built on conky: what the character is told, what it is wired to, which of conky's primitives carry each part, and what is built and what is not.
- The page is written for this repository, in conky's own vocabulary, as documentation of conky. It names the outside software it is wired to (an open engine and its licence), so a reader can tell what is needed to run it.
- Nothing of the experiment itself lands: no code, records, transcripts, frames, footage or audio, no game data, no names of private repositories, no account of who said what and no internal numbering. Figures are original drawings.
- A page says plainly that the experiment is not runnable from this repository.
- 0068 stands for everything else. This decision narrows it for one folder and one kind of page.

## Consequences

- The house and the city stay in `docs/examples/`, rewritten to this rule.
- A reviewer of an example page asks whether it would still read correctly to somebody who never sees the experiment, and whether anything on it could only have come from the experiment's own records.
- The rule is held by review, as 0068 is. A check that searched for named strings would be a list of what is banned, which the rules refuse.
- If an example page starts to need the experiment's records to stay true, it is the wrong page for this repository and moves out with the experiment.
