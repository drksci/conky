---
kind: use-case
title: Oregon Trail
---

# Oregon Trail: the party that has to reach Oregon alive

May 1848. Independence, Missouri. A wagon stands at the edge of town with four people, thirty sacks of supplies, and five stretches of road ahead. The trail runs two thousand miles through dry hills, wide rivers, salt flats and a high pass. Not everyone makes it.

In the vault, the party has four pages: Ma (the quartermaster, who watches supplies), Jed (the hunter, who watches for game), Doc (the medic, who watches for illness) and Tully (the scout, who watches for landmarks). They share a space named party with rules. No hunting when supplies are above sixty. No fording a swollen river. Rest when health is low.

The game - a simplified trail of five stretches - runs in a terminal. The connector watches the screen page. When the screen changes, the party members react. Ma checks supplies. Jed checks for hunting opportunities. The cheapest layer that can handle each situation does: a reflex for routine choices, a model call for the hard ones.

## What the screen looks like

The connector writes the program output to a screen page. Every screen is a signed commit. The party members watch the screen and write to the hands page. The connector types whatever hands says back to the program.

The screen shows the game text: stretch number, day count, supplies remaining, choices. The party members parse it through reflexes (captures expressions for numbers) and through model calls (when the situation is ambiguous: a river crossing, an illness, a broken axle).

A reflex run of the party - all reflexes, no model calls - plays through all five stretches in a few seconds. Ma always picks option 1 (push on). Jed never hunts. The party arrives on time and fed. Every screen and every key press is a signed change in the history.

A model-driven run is not built yet. The parties watch entries for model calls are written; the providers and budgets are not set up. When they are, the same connector and the same pages will drive the party through the game with a small model deciding each choice.

## What is built and what is not

Built: the terminal connector, the screen and hands pages, the reflex-only party that plays through the entire trail by typing 1 at every choice. The full walkthrough is in the playing-a-program guide. The simplified trail game is at tests/games/trail.py.

Not built: the full Oregon Trail Deluxe running in DOSBox, the model-driven party, the codec that extracts structured fields from the screen text.

## What this shows

The terminal connector bridging a text-based game. Multiple characters reacting to different parts of the screen at different cost layers: a reflex for routine decisions, a model call for the hard ones. The same architecture that plays a simplified trail will play the real Oregon Trail Deluxe through DOSBox with no changes to the Conky runtime.
