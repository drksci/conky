---
kind: decision
title: A codec turns one tree into another by reflex
status: accepted
date: 2026-11-29
source: maintainers
arch:
  covers:
  - kind.codec
  - flow.codec.revise
---

# 0071 A codec turns one tree into another by reflex

## Context

- The idea page says a codec is a page of bindings between two trees, written once by thought and applied by reflex with no model call. The idea known refines is the compositor, a page that listens to a model's answer and maps page fields to a display tree.
- The research in [streams and trees](../research/streams-and-trees.md) settles addresses (JSON Pointer) and change forms (JSON Patch), so a codec uses nothing new.
- The codec's two directions share the same pieces: an inward codec maps a driver's output to a character's page, and an outward codec maps a character's fields to a driver's commands.
- Text functions already exist in the rule language (`captures`, `split`, `substring`, `indexOf`, `trim`, `lowerAscii`, `replace`, `join`, `capturesAll`), so the lines form of the codec is possible.
- Prior art: a view in a database (a named query over a base table), a stylesheet (a mapping from source classes to target properties), an XSLT transform, a lens in a functional language.

## Decision

### The codec page

A codec is a page of `kind: codec` holding a `bindings` field, a list of mappings. Each binding has two keys:

- `from`: a JSON Pointer into the source tree.
- `to`: a field name on the target page.

A binding is not an expression. It names a path and a field, and nothing is evaluated. The path is a JSON Pointer, a sequence of segments that walk the source tree.

A codec page may also carry `for` naming the actor that wrote it, and carries the `kind: codec` field so that it can be found by the runtime. The body of a codec page is optional and may describe what the codec does, for a person reading.

```yaml
---
kind: codec
for: resident
bindings:
  - from: /characters/0/needs
    to: resident.needs
  - from: /characters/0/position
    to: resident.position
---
```

### How a binding is applied

A binding is applied when a source tree is available and the target page is being resolved. The runtime walks the bindings in order, and for each one it reads the source path, reads the field from the source tree, and writes it to the field named by `to` on the target page.

The source tree for an inward codec arrives in a page the connector writes. When that page changes, the codec's bindings that name sources whose value changed are re-applied. A binding that names a source that did not change is not re-evaluated.

The runtime learns which bindings to re-evaluate by comparing the source page's current fields with its fields before the write that triggered the reaction. Only bindings whose `from` pointer leads to a changed field are run.

### Only path bindings

A codec's bindings are JSON Pointers to fields on the page, not expressions. A binding cannot compute, filter, or transform. Computing on source values is done by a rule or a watch on the target page, after the codec has written the raw values.

Reason: a codec is pure data, and an expression would make it code that the runtime has to evaluate, cache and version like rules but in a different shape. A character that needs to compute from source values writes a rule or a watch on the page the codec fills. The separation keeps the codec declarative and the computing explicit.

### Strings form

For a source whose raw form is lines of text (a terminal screen, a log), a codec names a field whose value holds the text. The lines form needs an expression that finds a line and takes part of it. That is done by a watch or a rule on the page that holds the text, using the text functions (`captures`, `split`, `substring`, etc.). A codec for a text source still names a `from` path to the whole text, and a watch or a rule picks the line.

### Writing a codec

A character writes a codec as an answer that is pages, by writing a page with `kind: codec` and the bindings. The runtime refuses a codec page whose bindings are not a list of maps with `from` and `to`, and whose `from` is not a valid JSON Pointer.

### No outward codec yet

An outward codec (page fields to driver commands) shares the shape and is declared the same way: bindings from page fields to a target tree the connector reads. It is not built, and nothing in the decision closes it off. The first use of a codec is inward, for a connector's page.

## Single-page scope

The codec reads one source page and writes to one target page. A codec that reads several pages or writes to several pages is not built. A character that composes multiple sources writes a watch on its own page that gathers from several.

## What this means for the codec page

- A codec page is a regular page. It has `kind: codec` in its frontmatter and a `bindings` list. Nothing else distinguishes it from any other page.
- The runtime checks the shape of `bindings` when the page is written: it must be a list of maps, each with `from` (a string) and `to` (a string), and `from` must be a valid JSON Pointer (starts with `/`). A malformed binding is refused with reason `shape`.
- A codec page is not applied until something asks for it. The codec is named by the connector or the character that uses it, and applied by a reaction that reads the codec page and the source page and writes the target page.
- Applying a codec is a reflex that the runtime supplies as one built-in step: given a codec page, a source page and a target page, it reads the bindings and writes the fields the changed sources touch.

## Consequences

- The codec is one page, two pages (source and target) and one built-in reflex step.
- The runtime does not ship a codec. A character writes one as an answer, in a vault that has a connector.
- A stopped vault that has a codec is verified and read by any copy.
- Removing the codec leaves the character's page reading the raw source, through the fallback of the watch that drives the codec.
- A character that revises its codec writes the page again. The old bindings stay in history, and a replay of an earlier moment uses the codec as it was then.

## Status

Decision only. Nothing is built from it.

## Reference

- Codec idea: `docs/ideas/codec.md`.
- Streams and trees: `docs/research/streams-and-trees.md`.
- Text functions in the rule language: `captures`, `split`, `substring`, `indexOf`, `trim`, `lowerAscii`, `replace`, `join`, `capturesAll`.
