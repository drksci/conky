---
kind: decision
title: A codec turns one tree into another by reflex
status: accepted
date: 2026-11-29
source: maintainers
arch:
  covers:
  - stage.act.codec
---

# 0071 A codec turns one tree into another by reflex

## Context

- A page often holds a tree of fields that another page needs in a different shape. Copying each field by a model call spends thought on a mapping that does not change. The [codec idea](../ideas/codec.md) says the mapping is written once, as a page, and applied by reflex.
- Reflexes cost no model call ([decision 0007](0007-inference-for-real-thinking.md)).

## Decision

- A page with `kind: codec` and a `bindings` list is a codec. Each binding has `from`, a JSON Pointer into the source page's fields, and `to`, the target field. A malformed binding list is refused for `shape`.
- A watch entry may carry `codec: {from, to, by}` in place of `set` and `ask`. `from` is the source page, `to` the target page (the watcher by default) and `by` the codec page. Without `by`, the nearest space above the source with `kind: codec` is used.
- A binding is applied only when its value differs from the target's; a pointer that finds nothing is skipped; with nothing to change, nothing is written.
- The write is an ordinary write by the watcher. Its commit records `Cause` (the change that triggered it), `Read` (the source page, when it is not the target) and `From` (the codec page), so a field can be traced back to the change that set it.

## What the old behaviour guaranteed

- Nothing changes for an entry without `codec`. Every write still goes through the rules and is signed.

## Consequences

- A codec is a reflex, so it costs no model call. A character that writes or revises the bindings is not built.
- The outward direction, from page fields to a connector's commands, is not built.
- Reference: [rules and reactions](../reference/rules-and-reactions.md#a-codec-reflex).

## Status

Built, tested with hand-written bindings. Not verified with a model-written codec.
