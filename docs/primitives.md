---
kind: reference
title: Primitives and architecture
status: current
date: 2026-11-20
source: maintainers
---

# Primitives and architecture

This page lists every primitive Conky exposes and shows how they compose.
For the full specification see the reference directory. For the vocabulary
see the vocabulary page.

## 1. The store: Git

Every change is a signed Git commit. The repository is the vault.
Nothing happens outside it.

| Primitive | What it does |
|---|---|
| init | Create an empty vault. |
| write | Commit a change to a page, or commit its refusal. |
| read | Return a page with its embeds resolved. |
| log | Print the history, oldest first. |
| verify | Check the tree, objects, seals and history. |
| rebuild | Restore the working tree to the committed state. |

## 2. Pages

A page is Markdown with frontmatter: a character with fields, rules,
watches and a body. Everything is a page.

Parts: Body (ordinary text), Fields (named values), within (the space
this page belongs to), rules (CEL expressions that must stay true),
watch (what this page reacts to), budget (how many model asks).

## 3. Rules

Rules are CEL expressions evaluated before every write. A write that
breaks a rule is refused and recorded. Variables in scope: page, space,
size, text, event, asks.

A rule on a space (each) applies to every page within that space.
A plain rule applies only to its own page.

## 4. Reactions (watches)

A page watches another page through a watch entry. When the watched
page changes and the condition holds, the watcher sets its own fields
or asks a model.

| Key | Meaning |
|---|---|
| on | The page to watch, or a relation: within, link, refusal. |
| when | A CEL condition that must be true to react. |
| set | Fields to write, each from a CEL expression. |
| ask | A question to put to a model, in place of set. |
| each | Wraps a watch entry of a space: every member has it. |

Reactions run without a model call. They are reflexes.

## 5. Spaces

A space is a page that other pages belong to. Rules and watch entries
on a space apply to every page within it. A page may be within several
spaces. A space passes its fields down as space. The theatre is the
outermost space.

## 6. Asking a model

A watch entry with ask puts a question to a model. The provider is
named by a provider page. The answer is written to a field. The answer
can also hold pages (the writes key), so a character can make notes,
other characters and rules for itself.

## 7. Budget

A page may carry budget: {asks: N}. Asks are counted from the history.
When spent, the page stops asking: a limit refusal is recorded. A
space's budget is a default per member, not a shared pool.

## 8. Measures

A measure is a page watching itself. It records a number as its own
event. Nothing evaluates an expression when reading history. Pressure
is the first use.

## 9. Providers

A provider is a page that names an API shape, a URL, a model and a
secret. Secrets are never stored in the vault. Detection picks a
provider when none is named.

## 10. Connectors

A connector is a process beside the vault that gives it eyes and hands
on an outside program. The terminal connector runs a program in a PTY.
The post connector sends letters between theatres.

## 11. Letters

A letter is a page written within a peer's space. It crosses between
two theatres through a carrier. The receiver judges it by its own rules.

## 12. Theatre

The theatre is the vault itself together with marionette.md, the
settings true of this machine. When the vault has a page named theatre,
every other page lies within it implicitly.

## How they compose

All primitives compose from the same few ideas:

- Everything is a page.
- The history is the truth.
- Reflexes are free (watches with set).
- Thought costs (ask calls a model; budgets limit it).
- The outside arrives through connectors.
