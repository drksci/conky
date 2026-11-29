---
kind: docs-index
title: Documentation
status: current
date: 2026-11-29
source: maintainers
---

<h1 align="center"><img src="assets/conky-mark.png" alt="" width="40" height="40" align="absmiddle">&nbsp;conky documentation</h1>

<p align="center"><img src="assets/conky-hero.jpg" alt="A ventriloquist puppet in a sweater that reads conky, with the caption: You just remember I call the shots here, Bubbles." width="100%"></p>

<h3 align="center">The Unharnessed Harness</h3>

<p align="center">A Git folder where everything is a page, and every page is alive.</p>

## What conky is

conky is a Python runtime in which every actor is a Markdown page in a Git folder, and the Git history is the authority. You write plain files. The runtime keeps the rules, signs the record and notices what changed, all by reflex, so a model is only asked for what needs a mind.

This book teaches it from the ground up. The first section of every page is a short, plain overview. Below it, each page goes into exhaustive detail for developers, checked against the code.

> [!NOTE]
> conky is pre-alpha. Every page says what is built and what is not. Where an older document and the code disagree, the code wins, and the page says so.

## The one command

This runs a lemonade stand in a temporary folder and prints what happened, step by step. It needs `git` and `ssh-keygen`, nothing else.

```bash
uvx --from git+https://github.com/drksci/conky conky demo lemonade
```

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/figures/demo.dark.svg"><img src="assets/figures/demo.light.svg" alt="On the left, six numbered terminal steps, each marked written or refused in a coloured block; on the right, a window of four panels named stand, cooler, supplier and daybook, holding the house rule, a count of 4 cups, an order for lemons and four diary lines." width="760"></picture></p>

Example: the demo's output beside the same pages drawn as a screen. Sam's minus one cup is refused, and the supplier orders lemons with nobody asking. [The lemonade example](examples/lemonade.md) walks through it line by line.

## Why it is different

Most agent systems are a mind with no body: a model that has to think about every breath. conky is the body. Keeping the rules, signing the record and noticing what changed happen by reflex, the way breathing does. That leaves the mind free for the interesting part, which is being someone. See [the philosophy](philosophy.md).

<p align="center"><img src="assets/figures/body.svg" alt="Two panels. The body holds free reflexes: rule, watch, seal and record, with a breathing pulse. The mind holds one speech bubble, ask a model, marked with a coin because thought costs. An arrow carries only what a reflex cannot do from body to mind." width="760"></p>

Schematic: reflexes cost nothing and run with no model call. A model is asked only for what a reflex cannot do.

## The five ideas

Everything in conky is made from five ideas. Each one is a small, plain thing you can read in a text editor.

<table>
<tr>
<td width="20%" valign="top"><b>Page</b><br><sub>A Markdown file with frontmatter. A person, a tool, a store of facts or a set of rules.</sub><br><br><code>pages/cooler.md</code><br><sub><a href="primitives/history.md">Pages and history</a></sub></td>
<td width="20%" valign="top"><b>Space</b><br><sub>A page that other pages lie within. It hands down its rules, fields, words and reactions.</sub><br><br><code>within: stand</code><br><sub><a href="primitives/spaces.md">Spaces</a></sub></td>
<td width="20%" valign="top"><b>Rule</b><br><sub>A statement the runtime checks before a change is kept. A broken rule refuses the change.</sub><br><br><code>page.cups &gt;= 0</code><br><sub><a href="primitives/reflexes.md">Reflexes</a></sub></td>
<td width="20%" valign="top"><b>Watch</b><br><sub>A page reacts when another changes: it sets its own fields, or asks a model.</sub><br><br><code>on: cooler</code><br><sub><a href="primitives/reflexes.md">Reflexes</a></sub></td>
<td width="20%" valign="top"><b>Key</b><br><sub>A signing key per actor. Every change is a signed commit, so history proves who did what.</sub><br><br><code>ssh-ed25519</code><br><sub><a href="primitives/git.md">Git</a></sub></td>
</tr>
</table>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/figures/fig-0-folder.dark.svg"><img src="assets/figures/fig-0-folder.light.svg" alt="An early Macintosh folder window titled Lemonade stand, holding six page icons named stand, cooler, supplier, daybook, maya and sam, with dashed arrows from stand to cooler to supplier and a loop from the daybook back to itself." width="760"></picture></p>

Schematic: a whole lemonade stand is six pages in one folder. The arrows are reactions, and the supplier, highlighted, has just changed by itself.

## How this book is organised

The book has six parts. Read them in order for a full course, or jump to the part that answers your question.

<p align="center"><img src="assets/figures/book.svg" alt="Six cards: Start here, Guide, Primitives with its six layers stacked from Git up to the edge, Examples, Reference and Why, with a dot walking them in reading order." width="760"></p>

Schematic: the six parts of the book, in reading order. The Primitives part follows the six layers the code holds.

<table>
<tr>
<td width="33%" valign="top"><h4>Start here</h4>What conky is, the philosophy every layer inherits, the mental models you work in, and every name the runtime exposes.<br><br><a href="philosophy.md">Philosophy</a><br><a href="paradigms.md">Paradigms</a><br><a href="reference/vocabulary.md">Vocabulary and ontology</a><br><a href="design.md">The model in short</a></td>
<td width="33%" valign="top"><h4>Guide</h4>Plain-word walkthroughs: install, write a first page, watch a reflex, play a program.<br><br><a href="guide/start.md">Getting started</a><br><a href="guide/tour.md">A tour in plain words</a><br><a href="guide/programs.md">Playing a program</a><br><a href="guide/topology.md">Topology</a></td>
<td width="33%" valign="top"><h4>Primitives</h4>Every part, layer by layer, from the Git store up to the edge. Each page opens with an overview, then philosophy, paradigms and detail.<br><br><a href="primitives/README.md">The stack</a><br><a href="primitives/git.md">1 Git</a> · <a href="primitives/history.md">2 History</a><br><a href="primitives/reflexes.md">3 Reflexes</a> · <a href="primitives/spaces.md">4 Spaces</a><br><a href="primitives/characters.md">5 Characters</a> · <a href="primitives/edge.md">6 The edge</a></td>
</tr>
<tr>
<td width="33%" valign="top"><h4>Examples</h4>Four worlds built from pages alone, from a lemonade stand to a city.<br><br><a href="examples/README.md">All examples</a><br><a href="examples/lemonade.md">Lemonade stand</a><br><a href="examples/oregon.md">Oregon Trail</a><br><a href="examples/sims.md">The house</a> · <a href="examples/gta.md">The city</a></td>
<td width="33%" valign="top"><h4>Reference</h4>Exact facts for lookup: commands, formats, expressions, wire formats and the generated architecture index.<br><br><a href="reference/cli.md">Command line</a><br><a href="reference/vault.md">Vault format</a><br><a href="reference/rules.md">Rules and reactions</a><br><a href="reference/architecture.md">Architecture index</a></td>
<td width="33%" valign="top"><h4>Why</h4>The reasons on record: essays, decision records, ideas on their rungs, outside research, the roadmap and status.<br><br><a href="essays/README.md">Essays</a><br><a href="decisions/README.md">Decisions</a><br><a href="ideas/README.md">Ideas</a><br><a href="research/README.md">Research</a> · <a href="project/README.md">Project</a></td>
</tr>
</table>

### How each page is built

Every page below the home page follows one cascade, so you always know where to look.

| Section | What it holds |
|---|---|
| Overview | A short paragraph a newcomer can follow. |
| Philosophy | Why it is this way, descending from [the root philosophy](philosophy.md). A layer's philosophy descends from [the stack](primitives/README.md), and each element's from its layer. |
| Paradigms | The patterns and mental models a developer works in, descending from [the root paradigms](paradigms.md). |
| Detail | Exhaustive, checked against the code and the tests. |

### Built or planned

conky labels what exists. A figure with solid lines shows what is built, and dotted lines show what is planned. The [architecture index](reference/architecture.md) holds the states: `built`, `building`, `planned` and `idea`.

## Pick your path

<table>
<tr>
<td width="33%" valign="top"><h4>I am new</h4>You want to see it work and understand the idea.<ol><li>Run the command above.</li><li><a href="guide/tour.md">Read the tour</a>.</li><li><a href="guide/start.md">Make your own vault</a>.</li><li><a href="examples/lemonade.md">Read the lemonade example</a>.</li></ol></td>
<td width="33%" valign="top"><h4>I am building a world</h4>You want to make characters, spaces and rules for your own scenario.<ol><li><a href="paradigms.md">Learn the paradigms</a>.</li><li><a href="primitives/reflexes.md">Reflexes</a>, then <a href="primitives/spaces.md">spaces</a>.</li><li><a href="primitives/characters.md">Characters</a> and <a href="reference/providers.md">providers</a>.</li><li><a href="examples/README.md">Study the examples</a>.</li></ol></td>
<td width="33%" valign="top"><h4>I am contributing</h4>You want to change the runtime or the documents.<ol><li><a href="philosophy.md">Read the philosophy</a>.</li><li><a href="reference/architecture.md">The architecture index</a>.</li><li><a href="decisions/README.md">The decision records</a>.</li><li><a href="project/roadmap.md">The roadmap</a>.</li></ol></td>
</tr>
</table>

## Where the layers sit

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/figures/fig-topology.dark.svg"><img src="assets/figures/fig-topology.light.svg" alt="Nine small glyphs named vault, page, space, rule, watch, key, link, event and seal, beside concentric rings labelled git, pages, reflexes, spaces, characters and edge, with connector plugs on the left of the outer wall and model plugs at its top right." width="760"></picture></p>

Schematic: the six layers as rings, each resting on the one before. Git is the store at the centre, and the edge is where the world plugs in. The [stack page](primitives/README.md) explains each ring.

## The complete map

Every page of the book, by part.

### Start here

- [Home](README.md): this page.
- [Philosophy](philosophy.md): the tenets every layer descends from.
- [Paradigms](paradigms.md): the mental models a developer works in.
- [Vocabulary and ontology](reference/vocabulary.md): every name the runtime exposes, and how the concepts relate.
- [The model in short](design.md): the technical model on one page.

### Guide

- [Getting started](guide/start.md): install, make a vault, write a first page.
- [A tour in plain words](guide/tour.md): the concepts without jargon.
- [Playing a program](guide/programs.md): give a vault eyes and hands on a terminal program.
- [Topology](guide/topology.md): how the parts sit together.

### Primitives

- [The stack](primitives/README.md): the six layers and what descends from them.
- [1. Git](primitives/git.md): the store, signed commits and keys.
- [2. Pages and history](primitives/history.md): the page format, the write path, trailers and refusals.
- [3. Reflexes](primitives/reflexes.md): rules, watches, measures, pressure and the codec.
- [4. Spaces](primitives/spaces.md): `within`, and what a space hands down.
- [5. Characters](primitives/characters.md): asking a model, providers, budgets and answers that are pages.
- [6. The edge](primitives/edge.md): the command line, connectors, the theatre, export and assimilation.

### Examples

- [All examples](examples/README.md): the index.
- [Lemonade stand](examples/lemonade.md): the smallest complete vault.
- [Oregon Trail](examples/oregon.md): a party of characters in a game from 1992.
- [The house](examples/sims.md): a household seen from inside.
- [The city](examples/gta.md): a vehicle on trial in a city.

### Reference

- [Command line](reference/cli.md): each command, option, exit code and error.
- [Vault format](reference/vault.md): layout, commits, trailers, signing and `verify`.
- [Rules and reactions](reference/rules.md): the expression language, spaces, watches and refusals.
- [Providers](reference/providers.md): how a page reaches a model, and where secrets live.
- [Connectors](reference/connectors.md): the terminal and post connectors.
- [Playbooks](reference/playbooks.md): tests written as YAML scenarios that exercise the write path, rules, watches and model calls.
- [Vocabulary](reference/vocabulary.md): the checked list of names.
- [Design tokens and figures](reference/design.md): the colours, pens and rules for figures.
- [Architecture index](reference/architecture.md): the generated inventory of laws, parts, layers, kinds, slots, stages and flows.

### Why it is this way

- [The model in short](design.md): how the model fits together.
- [Essays](essays/README.md): the ideas told for a newcomer.
- [Decisions](decisions/README.md): one numbered record for each choice, from [the objective](decisions/0001-objective.md) to [the codec reflex](decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md).
- [Ideas](ideas/README.md): candidates on their rungs, from idea to proven.
- [Research](research/README.md): the harness comparison, benchmark protocol and results.
- [Project](project/README.md): the [roadmap](project/roadmap.md), [status](project/status.md), [open questions](project/open-questions.md) and [seams](project/seams.md).

## Checking the book

`scripts/check_docs.py` checks every document: its frontmatter, every link, the generated index and the rungs of the ideas. `scripts/check` runs it with the rest of the checks. Every document starts with frontmatter naming its `kind`, `title`, `status`, `date` and `source`.
