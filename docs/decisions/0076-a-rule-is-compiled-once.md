---
kind: decision
title: A rule is compiled once
status: accepted
date: 2026-12-06
source: maintainers
arch:
  covers:
  - part.rule
---

# 0076 A rule is compiled once

## Context

- `rules.py` built the CEL environment when it was imported, about 80 ms of grammar set-up paid by every command, including those that judge no rule. Each evaluation also parsed its expression again, about half of its cost.
- Prior art: celpy's own `Environment.compile` and `program`, which separate parsing from running; the parsed tree is an immutable input to a program.

## Decision

- The environment is built on the first rule (`functools.cache` on `_env`).
- A parsed expression is kept in memory by its text (`functools.lru_cache`, 4096 entries). A parse error is raised, not kept. The cache is outside the history and safe to delete.

## What the old behaviour guaranteed

- Rules are pure: the tree depends on the text alone, and each call still builds its own program with its own functions and variables. Kept under `tests/test_rules.py`.
- A changed rule is judged as changed. Kept: the text is the key; tested.
- A bad rule is refused every time. Kept: tested.

## Consequences

- `python bench/rule_cost.py`: one evaluation 0.90 ms before, 0.27 ms after. `import conky.rules` about 240 ms faster on this machine (noisy, median of 7).
