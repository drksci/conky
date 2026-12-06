---
kind: decision
title: A budget counts as it goes
status: accepted
date: 2026-12-06
source: maintainers
arch:
  covers:
  - place.runtime.budget
---

# 0079 A budget counts as it goes

## Context

- A page's asks are counted from the history ([decision 0058](0058-a-budget-the-runtime-holds.md)), and a budget handed down a space is counted the same way ([decision 0070](0070-a-space-with-a-budget-hands-asks-down.md)). The count was one `git log --grep` over all of `main` each time it was read, and a write that wakes a budgeted page reads it three times: for what the prompt says is left, for the limit, and for `asks` in its rules. That log grew with the history: on `python -m bench.budget_time` it took about 4 ms at 100 commits, 11 ms at 600 and 20 ms at 1,200, each time.
- Conky's rule for anything made faster is that it is derived data: optional, outside the history, rebuildable from the vault alone and safe to delete ([decision 0075](0075-a-page-is-parsed-once.md) keeps parsed pages the same way).
- Prior art: Martin Fowler's "Event Sourcing", section "Application State Storage": an application state is "purely derivable from the event log", so it may be cached anywhere, computed "starting from a blank application state and then applying the events", or kept as a stored state and brought forward by replaying events onto it. The tally below is such a kept state, and the commit it was read to marks where replay starts. For reading the new commits, the `git log` documentation: `-<number>` limits the commits shown and walks no further, while a range `A..B` must mark everything reachable from `A`; measured on a repository of 600 commits that share one date, `git log A..B` for two new commits took about 11 ms, as long as a full log, and about 2 ms when the dates rise. Commits written with one `at` are common in tests and replays, so the range is not used. No library is added.

## Decision

- A vault keeps, in memory, a tally of the history read up to a commit: for each page the positions of the commits that spent one of its asks, and the position of the last commit that wrote a budget and names the page on a line of its message. The count of a page under a holder is the asks of the page after the later of the two pages' last budget writes, the same answer the log gave.
- Each count reads `main` with `git rev-parse`. When it is the tally's commit, the tally answers. When it has moved, the vault reads back from `main` eight commits at a time, then 32, 128 and 512, until it meets the tally's commit along a line of single parents, and adds the new commits oldest first. A merge, a history that no longer holds the tally's commit, or more than 512 new commits reads the whole history again. A vault opened afresh reads the whole history on its first count.
- The tally is never written to the history or to disk. A vault without it, or with it thrown away, counts the same.

## What the old behaviour guaranteed

- The count is the history's answer at the moment it is read, whoever wrote the commits. Kept: `main` is read on every count, and a test spends asks through a second vault object on the same folder and sees the first count them, across more than eight new commits.
- The count is the same in a clone, after `rebuild` and after any history `main` is moved to. Kept: a test compares the count with the old `git log --grep` answer after asks, limit refusals, a budget written again, a space's budget, `rebuild` and a fresh clone; another resets `main` back two commits, adds a commit by plain Git and throws the tally away, and the count still equals the log each time.
- A line `Page: name` anywhere in a budget-writing commit's message refills that page, as the old grep matched any line of the message and not only the trailer. Kept, by the same rule on lines.
- Counting never changes the history. Kept: only `rev-parse` and `log` are run, both read-only.

## Consequences

- `python -m bench.budget_time` (a scribe with a budget woken by twenty writes of a ticket, after a history of plain writes), one run each on one machine: at 100, 600 and 1,200 commits a budgeted write took 75, 102 and 128 ms before and 76, 78 and 75 ms after; git's log time for the twenty writes went from 233, 665 and 1,213 ms to 46 to 49 ms, and a count read on its own from 6.3, 13.3 and 20.0 ms to about 4 ms, most of it the `rev-parse` and the `branch --list` that already guarded `asks`. At 100 commits the three `rev-parse` calls a write cost about what the shorter log saved.
- The first count of a vault object still reads the whole history once.
- The tally holds two integers per ask and per budget write for the life of the vault object.
- The tally is changed in place and the vault holds no lock, so one vault object is not shared between threads while it counts; the only threads in conky today are verify's, which do not count.
- A page name is now compared exactly; the old `git log --grep` read it as a pattern, so a name holding a pattern character could have matched other pages.
