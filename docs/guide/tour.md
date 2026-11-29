---
kind: guide
title: A tour in plain words
status: current
date: 2026-11-29
source: maintainers
---

# A tour in plain words

## Overview

conky is a folder of Markdown pages held together by a body that never has to think. A page is a character: a small card with a few facts and some text. The body is a set of reflexes: it keeps the rules, signs the record, and lets pages notice each other. A model is asked only for what a reflex cannot do. This tour walks the ideas one at a time, plainly, with a picture each. For the hands-on version, see [getting started](start.md).

<p align="center"><img src="../assets/figures/body.svg" alt="Two panels. The body holds free reflexes: rule, watch, seal and record, with a breathing pulse. The mind holds one speech bubble, ask a model, marked with a coin because thought costs. An arrow carries only what a reflex cannot do from body to mind." width="760"></p>

Schematic: the body does what follows from state, for nothing. The mind is asked only for the rest.

## Philosophy

The tour follows the [philosophy](../philosophy.md): history is the truth, a refusal is an event, rules are not requests, and reflexes are free while thought costs. Each section below is one of those tenets seen from the outside, in everyday words. The stack page, [primitives](../primitives/README.md), restates them for the six layers, and each section here ends with the layer page that holds the detail.

## Paradigms

Keep three images in mind while you read. The [paradigms page](../paradigms.md) has the full list.

| Image | The idea it stands for |
|---|---|
| A ship's log | Only what is written in the log happened, and every entry is signed. |
| A turnstile with a counter | A rule does not argue. It stops what it must, and counts who it stopped. |
| A spreadsheet | When one cell changes, the cells that depend on it change too. |

## Everything is somebody

Every page is a character, not a record. It has an identity, a temperament and a voice. The signed history, the rules and the reactions are its body: reflexes it never thinks about, so a character can be odd without breaking a house rule. Nothing a model is shown says whether another page was written by a person or by a model, so every "I" and "you" it reads belongs to somebody.

> [!NOTE]
> Today the example vaults hold human-written content, and a page can ask a model. No page has a generated temperament or voice yet. The idea is built as a property of the write path, and the personality part is still a plan.

Read more: [characters](../primitives/characters.md), [decision 0020](../decisions/0020-everything-is-somebody.md) and [the philosophy](../philosophy.md).

## Pages

A page is an index card: a title, a few labelled facts, and ordinary text underneath. It can stand for a person, a tool, a store of data or a set of rules. Everything is a page, so everything reads the same way, and nothing is visible only to a program.

```markdown
---
within: stand
cups: 31
---
Forty cups, made this morning.
```

The block between the dashes is the facts (YAML). The text under it is the body. A page is a file at `pages/<name>.md`.

Read more: [pages and history](../primitives/history.md) and [the vault format](../reference/vault.md#pages).

## History

Every change is one entry: what changed, who changed it, and when. A refused change is kept too, with the reason. Nothing is edited in place, so the pages are only the latest view, and a deleted or damaged page can be restored exactly. The history is ordinary Git, on the branch `main`.

<p align="center"><img src="../assets/figures/commitanatomy.svg" alt="A write commit and a refusal commit side by side, each with a subject, trailers, an author and an SSH signature, the refusal with an unchanged tree." width="760"></p>

Schematic: a write and a refusal are both commits, with the same parts.

Pages must be changed through conky, never by hand. A hand edit is noticed and blocks the next write until `conky rebuild` discards it.

Read more: [git](../primitives/git.md), [pages and history](../primitives/history.md) and [commits](../reference/vault.md#commits).

## Keys and signatures

Each author, a person or a reacting page, has a key: a private half that stays with its owner and a public half kept in the vault. Every entry is signed with the private half. Anyone holding the vault can check the signature against the public half, like a signature on a paper form checked against a specimen on file. Private keys are never stored in the vault. By default they live in `~/.conky/keys`.

<p align="center"><img src="../assets/figures/keyring.svg" alt="Private keys stay in a key directory outside the vault; the vault holds signed commits and public keys, and travels alone." width="760"></p>

Schematic: the vault carries public keys and signed commits. The private keys stay in a folder beside it.

Read more: [pages and history](../primitives/history.md) and [identity and signing](../reference/vault.md#identity-and-signing).

## Rules and refusals

A rule is a statement that must be true after every change, such as "the cooler never holds less than nothing". A change that would break it is refused, and the refusal is recorded as a commit of its own, with the reason.

A note on the wall depends on people remembering it. A rule is a turnstile: it does not argue, and it needs no reminding.

<p align="center"><img src="../assets/figures/refusal.svg" alt="Alice writes cups 80 to lem, the stand's rule allows at most 50, and the refusal is recorded as an empty signed commit with its reason while no page changes." width="760"></p>

Example: a refused write leaves the page unchanged and the history one commit longer.

Read more: [reflexes](../primitives/reflexes.md), [rules](../reference/rules.md#refusals) and [rules, not requests](../philosophy.md#rules-not-requests).

## Reactions

A page can watch another. When the watched page changes and a stated condition holds, the watcher updates itself: the cups fall below a threshold and the supplier writes an order, with nobody deciding to. It works like a spreadsheet, where one cell changing updates the cells that depend on it. A reaction is a reflex, so no one spends thought on it, person or model.

<p align="center"><img src="../assets/figures/ripple.svg" alt="One write to cooler is followed by reactions in supplier, courier and ledger, each caused by the one before, with the chain stopping at a depth of twelve." width="760"></p>

Example: one write to `cooler` reaches `supplier`, then `courier`, then `ledger`. A chain nested deeper than twelve is refused, and a reaction that would change nothing is skipped.

Read more: [reflexes](../primitives/reflexes.md) and [reactions](../reference/rules.md#reactions). A codec is a reflex that copies fields from one page to another through a page of bindings ([decision 0071](../decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md)).

## Measures and pressure

A measure is a page watching itself and keeping a number up to date, such as how large it has grown. Pressure is a measure of how crowded something is. A hard limit stops work at the worst moment. Pressure only rises, like clutter nudging someone to tidy up, and other pages can react when it passes a threshold. Hard rules stay for what must never happen.

<p align="center"><img src="../assets/figures/measure.svg" alt="A ledger page watches itself, sets pressure to its size divided by 400, and a second entry sets its state to crowded when pressure reaches 2; no write is refused." width="760"></p>

Example: the ledger measures itself and the number is a recorded write, so reading the history never computes anything.

Nothing yet relieves pressure. Today it is recorded and noticed.

Read more: [reflexes](../primitives/reflexes.md) and [measures](../reference/rules.md#measures).

## Spaces

A space is a page that other pages belong to. Its members follow its rules, and a space can belong to a larger space. A space hands down rules, context and reactions, and an `ask` is handed down only when the space has a budget ([decision 0070](../decisions/0070-a-space-with-a-budget-hands-asks-down.md)). A rule written once on a space reaches every page in it, including the pages of a space within it.

<p align="center"><img src="../assets/figures/spaces.svg" alt="Nested spaces, from the theatre down through camp and den to member pages, handing down rules, context, reactions and asks." width="760"></p>

Schematic: what a space says reaches every member, and the nearest space wins a disagreement.

Read more: [spaces](../primitives/spaces.md) and [rules and spaces](../reference/rules.md#rules-and-spaces).

## Asking a model

Asking a model is how a page thinks, for questions the facts cannot answer, such as how a tired supplier would word an order. The question is written in a watch entry or given with `conky ask`, and the answer lands in one of the page's own fields. An answer can also hold pages, written into a space the asking page is allowed to write in.

The page that asked signs the answer, and its rules apply. The history keeps the question beside it, with the model's name and the tokens used when the provider reports them. Reading the history never calls a model.

<p align="center"><img src="../assets/figures/asklife.svg" alt="The life of one ask: the watch fires, the prompt is built, the question is skipped if settled, the budget and cache are checked, a provider answers, and the answer is written as a signed commit." width="760"></p>

Schematic: an ask is a path with checks on the way in and on the way out, and it ends in an ordinary signed write.

Which model answers is one provider page: an address, a model name and the name of a secret. The secret is never stored in the vault. If no provider can be reached, the page still gets a plain sentence, and the record says that no model answered.

<p align="center"><img src="../assets/figures/fallback.svg" alt="The fallback ladder: a named provider page, then an Anthropic key, an OpenAI key, claude on the path, codex on the path, and last a plain sentence that cannot fail." width="760"></p>

Schematic: every optional part has a fallback, and the last step on each ladder needs nothing.

Read more: [characters](../primitives/characters.md), [providers](../reference/providers.md) and [asking a model](../reference/rules.md#asking-a-model).

## The edge

Programs and other vaults reach a vault through a connector: a process beside the vault that holds no state and writes as its own actor, under the same rules as anyone. The terminal connector gives a vault eyes and hands on a program. The post connector carries letters between two vaults in a sealed bundle.

Read more: [the edge](../primitives/edge.md), [playing a program](programs.md) and [connectors](../reference/connectors.md).

## What moving a vault means

A vault is an ordinary folder under version control. Copy it, send it as a single file or put it on a Git host, and read it on the other side with the tools already installed. The copy carries its history and the public keys, so it can be checked for tampering without asking the original. It does not carry private keys. To keep writing as the same author somewhere new, bring that author's private key too.

One limit: removing the most recent entries from a single copy cannot be detected by that copy alone. It shows up when compared with another copy.

Read more: [git](../primitives/git.md), [what verify checks](../reference/vault.md#what-verify-checks), [decision 0002](../decisions/0002-git-is-the-store.md) and [topology](topology.md).

## Where to go next

- Run the commands yourself: [getting started](start.md).
- See a program played through a vault: [playing a program](programs.md).
- See the pieces laid out on real machines: [topology](topology.md).
- Read the stories that use all of this: [examples](../examples/README.md).
