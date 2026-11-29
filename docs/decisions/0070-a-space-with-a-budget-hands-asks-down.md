---
kind: decision
title: A space with a budget hands asks down
status: accepted
date: 2026-11-29
source: maintainers
arch:
  covers:
  - law.reflex.down
  - law.budget.held
  - part.space
---

# 0070 A space with a budget hands asks down

## Context

- A space hands down reactions ([decision 0056](0056-a-space-hands-down-reactions.md)), but only `set` entries, because nothing metered an ask. A space that wrote an `each` entry with `ask` was refused for `limit`.
- Budgets now exist ([decision 0058](0058-a-budget-the-runtime-holds.md)). A page may carry `budget: {asks: N}`, asks are counted from the history, and an ask past the budget is a recorded refusal. A space or the theatre can hand a default budget down to the pages within it.
- The reason for the old wall was that nothing on a page would stop an unbudgeted ask from running. With a budget on the page, that reason no longer holds for that page.
- The image is a house rule on a noticeboard that says "everyone with a petty-cash tin may buy tea for the room". The rule costs nothing to post, and only those who hold a tin can act on it.

## Decision

- A space that has a budget, its own or one it inherits, may carry `each` watch entries with `ask`. The entry is accepted when the space is written.
- A page within the space carries the handed-down `ask` entry only when the page also has a budget, its own or the nearest space's above it. A page without a budget never sees the entry. `set` entries are handed down to every page as before.
- A space without a budget is still refused when it is written with an `ask` entry, for `limit`, with a reason that says to give the space a budget or to put the ask on the page that should ask. The wording is in `voice.md` (`each-watch-ask`).
- An answer that gives a space reflexes follows the same rule: the entries an answer adds to a space may use `ask` only when that space has a budget to hand down. The reason says so and names the two ways out: give the space a budget, or use `set`.
- The check is made when the entries are collected for a page, not during the reaction. An ask that is handed down is metered like any other, by the budget of the page that makes it ([decision 0058](0058-a-budget-the-runtime-holds.md)), so the space's budget decides whether the entry is carried and the member's budget decides how many asks it may spend.
- Nothing new is stored. Whether an entry is carried is worked out from the pages and their budgets each time.

## Consequences

- A space can now ask a model on behalf of its members, such as a note-keeper for every clerk in a room, without a character writing the entry on each page. The cost is still a limit the runtime holds and records.
- A page cannot gain an unmetered ask by joining a space. Leaving the budget off a page is the way to opt out of handed-down asks.
- Not built: a pool of asks shared by a space, so that the members draw on one budget, and a word for "this page itself is written", so a handed-down entry cannot watch its own member.
- Tested: the budget and handed-down behaviour is held by `tests/test_budget.py`, `tests/test_handed_down.py` and `tests/test_laws.py` with stand-in models. No test yet fails specifically when an unbudgeted member is given an `ask` entry, so that case is held by review until one is written.
- The refusal text in `src/conky/voice.md` changes with this decision, and the changelog has its line.
