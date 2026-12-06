---
kind: decision
title: Verify checks signatures in parallel
status: accepted
date: 2026-12-06
source: maintainers
arch:
  covers:
  - place.runtime.verify
---

# 0078 Verify checks signatures in parallel

## Context

- Most of a `verify` is the signature check. `git log` with the `%G?` placeholder runs one `ssh-keygen` per commit, about 9 ms each, one after another, so a history of a thousand commits takes tens of seconds while the other cores wait.
- Prior art: Git itself. The `git log` documentation says `--no-walk=unsorted` shows only the commits given, "in the order they were given", and `--stdin` reads those commits from standard input. A list of commits from `git rev-list --reverse main`, cut into contiguous pieces, can therefore be formatted by several `git log` processes at once and joined back into the text one process would give. No library is added.

## Decision

- `verify` lists the commits of `main` oldest first, cuts the list into contiguous ranges, and formats each range with its own `git log --no-walk=unsorted --stdin` process, all at once. The outputs are joined in order and checked oldest first exactly as before.
- `CONKY_VERIFY_JOBS` sets how many ranges: the machine's cores by default. A range holds at least 64 commits, so a short history is one range. One range is the old single `git log --reverse main`, and setting the variable to 1 asks for it. A value that is not a whole number of 1 or more is refused with what to set.

## What the old behaviour guaranteed

- Every commit on `main` is checked. Kept: the ranges cover the list from `rev-list` with no gap or overlap, and a test shows the joined text equals one pass.
- The first problem named is the earliest bad commit. Kept: the records are checked in history order after all ranges are read. A test plants two unsigned commits, the first in a range other than the first one, and gets the same message with 1, 4 and 16 jobs.
- Verify never changes the history. Kept: only `rev-list` and `log` are added, both read-only.
- A verify that fails costs as much as one that passes, as before: the old single `git log` also checked every signature before conky read the first record, so nothing stopped early then either.

## Consequences

- On a vault of 1,200 commits on 4 cores under a load of about 11 from other work, verify took 20.6 to 23.1 s before and 12.7 to 13.5 s after. `python -m bench.verify_time` builds such a vault and times one range against the default; one run on the same loaded machine gave 22.3 s and 17.2 s. An idle machine is expected to come closer to the number of cores; that is not measured.
- A verify on a many-core machine starts as many `git` and `ssh-keygen` processes as it has cores. `CONKY_VERIFY_JOBS=1` keeps it to one.
