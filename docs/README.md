---
kind: docs-index
title: Documentation
status: current
date: 2026-11-29
source: maintainers
---

<div class="hero">
<img class="hero-art" src="assets/conky-hero.jpg" alt="A ventriloquist puppet in a sweater that reads conky, with the caption: You just remember I call the shots here, Bubbles.">
<div class="hero-text">
<h1 class="hero-title"><img src="assets/conky-mark.png" alt="" width="44" height="44"> conky</h1>
<p class="hero-lead">A Git folder where everything is a page, and every page is alive.</p>
<p class="hero-sub">Rules, signatures and reactions happen by reflex. A model is asked only for what needs a mind.</p>
<div class="hero-actions"><a class="btn btn-primary" href="guide/start.md">Get started</a><a class="btn" href="primitives/README.md">Read the primitives</a><a class="btn" href="examples/README.md">See the examples</a></div>
<p class="hero-sub"><a href="https://drksci.com"><picture><source media="(prefers-color-scheme: dark)" srcset="https://drksci.com/badge/by-drksci-dark.svg"><img src="https://drksci.com/badge/by-drksci.svg" alt="by drksci" height="20" style="vertical-align:middle"></picture></a>&nbsp; <a href="https://drksci.com/conky">Read the write-up on drksci.com</a></p>
</div>
</div>

## Try it in one command

It runs a lemonade stand in a new folder and narrates every step. It needs `git` and `ssh-keygen`, and no model.

```bash
uvx --from git+https://github.com/drksci/conky conky demo lemonade
```

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/figures/demo.dark.svg"><img src="assets/figures/demo.light.svg" alt="On the left, six numbered terminal steps, each marked written or refused in a coloured block; on the right, a window of four panels named stand, cooler, supplier and daybook, holding the house rule, a count of 4 cups, an order for lemons and four diary lines." width="760"></picture></p>

Example: the demo's output beside the same pages drawn as a screen. Sam's minus one cup is refused by the house rule, and the supplier orders lemons with nobody asking. [The lemonade example](examples/lemonade.md) walks through it line by line.

## What conky is

conky is a Python runtime in which every actor is a Markdown page in a Git folder, and the Git history is the authority. You write plain files. The runtime keeps the rules, signs the record and notices what changed, all by reflex, so a model is only asked for what needs a mind.

<p align="center"><img src="assets/figures/body.svg" alt="Two panels. The body holds free reflexes: rule, watch, seal and record, with a breathing pulse. The mind holds one speech bubble, ask a model, marked with a coin because thought costs. An arrow carries only what a reflex cannot do from body to mind." width="760"></p>

Schematic: most agent systems are a mind with no body. conky is the body, so thought goes into being someone. [The philosophy](philosophy.md) says why.

> [!NOTE]
> conky is pre-alpha. Every page says what is built and what is not, and where an older document and the code disagree, the code wins.

## The five ideas

<div class="cards cards-5">
<a class="card" href="primitives/history.md"><span class="card-title">Page</span><span class="card-text">A Markdown file with frontmatter: a person, a tool, a store of facts or a set of rules.</span><code>pages/cooler.md</code></a>
<a class="card" href="primitives/spaces.md"><span class="card-title">Space</span><span class="card-text">A page other pages lie within. It hands down rules, words and reactions.</span><code>within: stand</code></a>
<a class="card" href="primitives/reflexes.md"><span class="card-title">Rule</span><span class="card-text">Checked before a change is kept. A broken rule refuses the change, on the record.</span><code>page.cups &gt;= 0</code></a>
<a class="card" href="primitives/reflexes.md"><span class="card-title">Watch</span><span class="card-text">A page reacts when another changes: it sets its own fields, or asks a model.</span><code>on: cooler</code></a>
<a class="card" href="primitives/git.md"><span class="card-title">Key</span><span class="card-text">Each actor signs. Every change is a signed commit, so the history proves who did what.</span><code>ssh-ed25519</code></a>
</div>

## Read the book

The book runs from the root down. Each page opens with a plain overview, then its philosophy and paradigms, then every detail, checked against the code. The sidebar holds every page.

<div class="cards cards-3">
<a class="card" href="philosophy.md"><span class="card-kicker">Start here</span><span class="card-title">Philosophy, paradigms, vocabulary</span><span class="card-text">What conky believes, the mental models you work in, and every name the runtime exposes.</span></a>
<a class="card" href="guide/start.md"><span class="card-kicker">Guide</span><span class="card-title">Hands on, in plain words</span><span class="card-text">Install, write a first page, break a rule, watch a reflex, play a program.</span></a>
<a class="card" href="primitives/README.md"><span class="card-kicker">Primitives</span><span class="card-title">Six layers, from Git up</span><span class="card-text">Git, pages and history, reflexes, spaces, characters and the edge, element by element.</span></a>
<a class="card" href="examples/README.md"><span class="card-kicker">Examples</span><span class="card-title">Worlds made of pages</span><span class="card-text">A lemonade stand, Oregon Trail, a household, a city, an adventure game and a sitcom, each told as a story.</span></a>
<a class="card" href="reference/cli.md"><span class="card-kicker">Reference</span><span class="card-title">Exact facts for lookup</span><span class="card-text">Commands, the Python API, the vault format, rules, providers, connectors and the architecture index.</span></a>
<a class="card" href="decisions/README.md"><span class="card-kicker">Why</span><span class="card-title">The reasons on record</span><span class="card-text">Essays, numbered decisions, ideas on their rungs, outside research and the roadmap.</span></a>
</div>

## Pick your path

<div class="cards cards-3">
<div class="card card-static"><span class="card-title">New to conky</span><span class="card-text">See it work, then understand the idea.</span><ol><li><a href="guide/tour.md">The tour</a></li><li><a href="guide/start.md">Make your own vault</a></li><li><a href="examples/lemonade.md">The lemonade example</a></li></ol></div>
<div class="card card-static"><span class="card-title">Building a world</span><span class="card-text">Characters, spaces and rules for your own scenario.</span><ol><li><a href="paradigms.md">The paradigms</a></li><li><a href="primitives/reflexes.md">Reflexes</a> and <a href="primitives/spaces.md">spaces</a></li><li><a href="primitives/characters.md">Characters</a> and <a href="reference/providers.md">providers</a></li></ol></div>
<div class="card card-static"><span class="card-title">Contributing</span><span class="card-text">Change the runtime or the documents.</span><ol><li><a href="philosophy.md">The philosophy</a></li><li><a href="reference/architecture.md">The architecture index</a></li><li><a href="project/roadmap.md">The roadmap</a></li></ol></div>
</div>
