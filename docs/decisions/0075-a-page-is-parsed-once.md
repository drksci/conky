---
kind: decision
title: A page is parsed once
status: accepted
date: 2026-12-06
source: maintainers
arch:
  covers:
  - part.read
---

# 0075 A page is parsed once

## Context

- A vault of about a hundred pages spends most of a long run parsing frontmatter again. Every write runs reflexes that read the pages, and each read parsed each file from nothing, so the same unchanged text was parsed tens of thousands of times in one run, and 91 percent of the wall time of a thirteen-turn run was the parse.
- Conky's rule for anything made faster is that it is derived data: optional, outside the history, rebuildable and safe to delete.
- Prior art: PyYAML's own `CSafeLoader`, the binding to libyaml, which PyYAML offers beside the Python `SafeLoader` and which reads the same documents.

## Decision

- `page.load_value` uses `yaml.CSafeLoader` when PyYAML has it and `yaml.SafeLoader` when it does not, with conky's boolean rule on either.
- A vault keeps, in memory, the text of each page file as last read and the page it parsed to. A read of a file whose text is the same returns a copy of the kept page; a file whose text differs is parsed again. The text is the key, so a change made by a write, by `rebuild` or by hand is seen at the next read, and nothing is ever stale. The cache is never written to the history or to disk, and a vault without it reads the same pages.

## What the old behaviour guaranteed

- A page read is a value the caller may change. Kept: the cache hands out a copy.
- A page read is the page in the file now. Kept: the file is read each time and compared by its text.
- The same frontmatter gives the same page on either loader. Kept under a test over every golden page.

## Consequences

- Reading a hundred pages twenty times over the golden fixture went from about 0.37 seconds to about 0.05 (`python -m bench.parse_time`).
- The text of every page read stays in memory for the life of the vault object.
