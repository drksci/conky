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
---

# 0070 A space with a budget hands asks down

## Context

- A space hands down rules, context and reactions with `set` ([decision 0056](0056-a-space-hands-down-reactions.md)). An `ask` was refused on a space because nothing metered what a handed-down ask could spend ([decision 0041](0041-a-character-gives-its-space-reflexes.md)).
- The runtime now holds a budget of asks per page, handed down by a space as a default ([decision 0058](0058-a-budget-the-runtime-holds.md)). The reason for the refusal is gone for any member that has a budget.

## Decision

- A space that has a budget may carry `each` watch entries with `ask`. Every page within it receives such an entry only when it has a budget of its own or takes one from a space above.
- A space without a budget is still refused for `limit` when it carries one, as before. A member without a budget does not receive the entry, so a handed-down ask never spends where nothing limits it.
- The check is made when the entries a page carries are resolved, not during the reaction.
- An answer may still not add an `ask` to its space.

## What the old behaviour guaranteed

- No ask runs without a limit. Kept: a member needs a budget to receive the entry, and each ask is counted against the member's own budget.
- A space without a budget cannot hand down a cost. Kept.

## Consequences

- One space can give all its members the same question under one budget default, with no entry written on each page.
- Reference: [rules and reactions](../reference/rules-and-reactions.md#reactions-handed-down).

## Status

Built, tested with stand-in models. Not verified with a live model.
