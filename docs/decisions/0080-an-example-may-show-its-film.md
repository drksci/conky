---
kind: decision
title: An example may show its film
status: accepted
date: 2026-12-06
source: maintainers
arch:
  items:
  - kind: unplaced
    name: an example shows its film
    text: An example page may play one film of a kept run, reviewed before it is shown, committed with its poster under docs/assets/films/.
---

# 0080 An example may show its film

## Context

- [Decision 0072](0072-an-example-may-tell-an-experiment-story.md) lets a page in `docs/examples/` tell an experiment's story in conky's own words, and keeps everything of the experiment itself off it: no records, transcripts, frames, footage or audio.
- Several experiments make a film by replaying a kept run. Told only in words, an example page cannot show the thing a reader most wants to see, which is whether the characters are any good.
- Frames, video and audio do not belong in a repository's history ([decision 0068](0068-what-lands-in-this-repository.md), and the runtime-output rule in `CLAUDE.md`). A film of a few megabytes committed once stays in every clone for good, which is why a film has to be small and earn its place.

## Decision

- An example page may play a film of a kept run once it has been reviewed: someone watches it whole and judges that it is worth a reader's time and holds nothing that may not be published.
- The film and its poster frame are committed at `docs/assets/films/<name>.mp4` and `docs/assets/films/<name>.jpg`, so the site serves them with the page. A film is compressed for the web: H.264 in MP4, well under 20 MB. Replacing a film replaces the file; nothing else of the run is committed.
- The runtime-output rule in `CLAUDE.md` gains this one exception, beside the golden vault and published benchmark results.
- The page says that the film was made from a kept run, which model wrote what the characters do or say, and what was made by code.
- The film holds nothing that may not be published. Where it shows a third party's work, such as a game's own picture, the page says whose it is, and the film is shown only where that use is allowed.
- Every other part of 0072 stands: no code, records or transcripts other than what a film shows, no private repository's name, no internal numbering.

## Consequences

- A reader sees what the page describes, with no outside host to fail.
- Each film adds its size to every clone for good, so films are few, small and replaced rarely.
- A reviewer of an example page also watches its film before it is replaced.
