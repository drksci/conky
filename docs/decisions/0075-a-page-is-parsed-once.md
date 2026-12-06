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
- Prior art: PyYAML's own `CSafeLoader`, the binding to libyaml, which PyYAML offers beside the Python `SafeLoader` and which reads the same documents. For knowing a file is unchanged without reading it, Git's index, which keeps each file's stat and trusts it except for an entry whose time is not older than the index itself ("racily clean"), whose content it compares instead (`Documentation/technical/racy-git.txt` in Git's source).
- As first built, the vault read every file's text on every read to compare it, and handed each caller a deep copy of the kept page. Profiled on a replayed run of twenty writes over about a hundred pages, the copy took 3.5 s of 4.9 s of Python and opening the files most of the rest.

## Decision

- `page.load_value` uses `yaml.CSafeLoader` when PyYAML has it and `yaml.SafeLoader` when it does not, with conky's boolean rule on either.
- A vault keeps, in memory, each page file's stat (modification and change times, size, inode and device), its text, the page it parsed to and the moment it was kept. A read of a file whose stat is the same returns the kept page without opening the file. A file whose stat differs, or whose times lie within two seconds of the moment it was kept (`RACY_NS`, Git's racy rule widened for file systems that store times to two seconds and a kernel clock a tick behind Python's), is read and its text compared: the same text keeps the page, other text is parsed again. A change made by a write, by `rebuild` or by hand is seen at the next read. The cache is never written to the history or to disk, and a vault without it reads the same pages.
- A page the vault has just written is kept under its new stat with the page it wrote, so a vault's own writes are not parsed again.
- The kept page is handed out as it is, shared by every reader inside the vault, and is never changed in place: `page.apply` builds a new page. `Vault.read`, the one call that hands a page outside the vault, returns its own deep copy, one page per read.

## What the old behaviour guaranteed

- A page read is a value the caller may change. Kept for `Vault.read`, under `tests/test_parse_cache.py`. Given up for the vault's own `_load` and `_all`: no caller in `src/` or `bench/` changes a page it loaded (searched for assignment to, and `append`, `pop`, `update`, `extend` or `setdefault` on, a page's `fields`, `rules`, `watch`, `within` or `body`; only `page.apply` changes one, and it builds a new page). A later change that mutates a loaded page would corrupt the kept one, so a test runs writes with reflexes on the golden vault and asserts every kept page equals its file parsed afresh.
- A page read is the page in the file now. Kept, except for a rewrite that keeps the size, inode and both times of the file more than two seconds after the page was kept, which a write cannot do (it moves the change time) and which `git status` before every write still catches as a stray edit. Tested by a same-size rewrite with its modification time set back, seen by its text.
- The same frontmatter gives the same page on either loader. Kept under a test over every golden page.

## Consequences

- Reading a hundred pages twenty times over the golden fixture went from about 0.37 seconds to about 0.05 with the first build.
- With the stat as the key and no copy, `python -m bench.parse_time` (a hundred signed pages built from the golden fixture, 500 reads through `Vault.read`, then twenty writes of the stall's stock with their reflexes), two runs each on one machine: a read from 3.5 to 3.7 ms down to 1.5 to 1.7 ms, the reads' Python CPU from 1.24 to 1.28 s down to 0.53 to 0.72 s; the writes' Python CPU from 1.16 to 1.20 s down to 1.03 to 1.06 s, the rest of a write being Git's processes. A file read only for its stat is not reopened, so a long run spends little more than one `stat` per page per read.
- The text of every page read stays in memory for the life of the vault object.
