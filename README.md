<h1 align="center"><img src="docs/assets/conky-mark.png" alt="" width="48" height="48" align="absmiddle">&nbsp;conky</h1>

<h3 align="center">The Unharnessed Harness&nbsp;&nbsp;<a href="https://github.com/drksci/conky/actions/workflows/ci.yml"><img src="https://github.com/drksci/conky/actions/workflows/ci.yml/badge.svg" alt="CI" align="absmiddle"></a></h3>

<br>

<p><img src="docs/assets/conky-hero.jpg" alt="A ventriloquist puppet in a sweater that reads conky, with the caption: You just remember I call the shots here, Bubbles." width="100%"><br><sub><a href="https://www.youtube.com/watch?v=vcsm6QO-MWE">Trailer Park Boys: Conky</a></sub></p>

<h3 align="center">Unharness your agents.</h3>

<p align="center">A Git folder where everything is a page, and every page is alive.</p>

### Try it

A lemonade stand that minds its own business. It needs [uv](https://docs.astral.sh/uv/), Git and `ssh-keygen`; [getting started](docs/guide/getting-started.md) has the details.

```
🍋 user@lemonstand ❯ uvx --from git+https://github.com/drksci/conky conky demo lemonade
```

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/figures/demo.dark.svg"><img src="docs/assets/figures/demo.light.svg" alt="On the left, six numbered terminal steps, each marked written or refused in a coloured block; on the right, a window of four panels named stand, cooler, supplier and daybook, holding the house rule, a count of 4 cups, an order for lemons and four diary lines." width="800"></picture></p>

Example: the demo's output beside the same pages drawn as a screen, updating in step. Sam's minus one cup is refused, and the supplier orders lemons with nobody asking.

### tl;dr

Most agent systems are a mind with no body: a model that has to think about every breath.

Conky is the body. Keeping the rules, signing the record and noticing what changed happen by reflex, the way breathing does. That leaves the mind free for the interesting part: being someone.

Conky uses plain Markdown files in Git, so you can read them in Obsidian, VS Code, GitHub, or whatever you like really. You could print them and mail them to Grandma, or post them on Reddit. Conky isn't here to tell you how to live your life.

### Five ideas

Everything in Conky is made of five things. [Concepts](docs/guide/concepts.md) explains each in plain words.

- **Page.** One Markdown file: a title, a few labelled facts and some text. A person, a tool, a rule book or a diary are all pages, and every page is somebody.
- **Space.** A page that other pages belong to. What a space says, its rules and its context, reaches every page inside it.
- **Rule.** A statement that must be true after every change. A change that would break it is refused, and the refusal is kept in the history.
- **Watch.** A page that notices another page change and answers by itself: with a plain reflex that costs nothing, or by asking a model.
- **Key.** Every change is signed, so the history shows who did what and cannot be quietly rewritten.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/figures/fig-0-folder.dark.svg"><img src="docs/assets/figures/fig-0-folder.light.svg" alt="An early Macintosh folder window titled Lemonade stand, holding six page icons named stand, cooler, supplier, daybook, maya and sam, with dashed arrows from stand to cooler to supplier and a loop from the daybook back to itself." width="800"></picture></p>

Schematic: a whole lemonade stand is six pages in one folder. The arrows are reactions, and the supplier, highlighted, has just changed by itself.

To see a second machine take over a stopped stand from its folder alone, run `uvx --from git+https://github.com/drksci/conky conky assimilate`. It needs no model and no keys from the first author.

### Not another harness

Conky is different in several ways. Here are five.

<p align="center"><a href="docs/research/harnesses.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/figures/fig-contrast.dark.svg"><img src="docs/assets/figures/fig-contrast.light.svg" alt="Five rows of small line drawings split by a dotted line, a sentence on each side: scattered stores beside a stack of pages, a speech bubble beside a gate and a tick, a hub with spokes beside three separate pages, a scribble beside a sealed strip, and a stranded whale skeleton beside a walking figure carrying a box out of a door." width="800"></picture></a></p>

Schematic: the usual way on the left, Conky on the right. The parts each side means, from LangGraph, CrewAI, the OpenAI Agents SDK, Microsoft Agent Framework and the Claude Agent SDK, are named in the harness comparison the figure links to.

<br>

<!-- bench:start -->
### Benchmark

5 trips each to Oregon: same game, same small model, same luck, same prompt. The bare model, asked each turn, arrived 3 times. A Conky character arrived 4 times, sent 32% less text and kept 6 pages of its own notes. Stock Claude Code arrived 3 times. It is a pilot: too few trips to call a winner, so none is called. This game is a worked example, kept for fun: it fits in one conversation and has one thing to manage, so it shows the apparatus working and not what a harness is for.

#### How far each run got

<a href="docs/research/results.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/pilot-3/reached.dark.svg"><img src="docs/results/pilot-3/reached.light.svg" alt="Horizontal bars, one a run, grouped by harness, each running from Independence toward Oregon." width="720"></picture></a>

A bar a run, from Independence to Oregon; conky reached Oregon in 4 of 5. Model `haiku`, 5 runs a harness, a pilot.

#### What each harness left behind

<a href="docs/research/results.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/pilot-3/became.dark.svg"><img src="docs/results/pilot-3/became.light.svg" alt="Stacked horizontal bars, one a harness, of the parts its median run ended with." width="720"></picture></a>

The parts each median run ended with; conky ended with 11 pages, 2 of them its own. A harness with no bar kept nothing that was counted. Model `haiku`, 5 runs a harness, a pilot.

#### What a run cost and how far it got

<a href="docs/research/results.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/pilot-3/cost.dark.svg"><img src="docs/results/pilot-3/cost.light.svg" alt="Dots, one a run that used a model, of dollars against miles reached, a colour a harness." width="720"></picture></a>

Dollars a run at list price against miles reached, a dot a run; conky cost least, $0.0039 for a median run. Model `haiku`, 5 runs a harness, a pilot.

#### Where the time went

<a href="docs/research/results.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/pilot-3/time.dark.svg"><img src="docs/results/pilot-3/time.light.svg" alt="Stacked horizontal bars, one a harness, of a median run's seconds." width="720"></picture></a>

Seconds a median run, waiting on the model or working in the harness; conky spent 267 of its 286 seconds waiting on the model. Model `haiku`, 5 runs a harness, a pilot.

#### Where the text came from

<a href="docs/research/results.md"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/pilot-3/text.dark.svg"><img src="docs/results/pilot-3/text.light.svg" alt="Stacked horizontal bars, one a harness that uses a model, of a median run's text." width="720"></picture></a>

Characters the median run sent, by where they came from; conky sent 32% less than bare. A harness with no bar made no recorded model calls. Model `haiku`, 5 runs a harness, a pilot.

#### Scores

| Harness | Version | Model | Reached | Cost | Model s | Own s | Score |
|---|---|---|--:|--:|--:|--:|--:|
| **[conky](https://github.com/drksci/conky)** | **26cb5e3** | **`haiku`** | **4/5** | **$0.0039** | **266** | **18** | **75** |
| [bare](https://github.com/drksci/conky/tree/main/bench/adapters/loop) | 26cb5e3 | `haiku` | 3/5 | $0.0056 | 250 | 11 | 57 |
| [claude code](https://claude.com/claude-code) | 2.1.329 | `haiku` | 3/5 | $0.0168 | 55 | 16 | 50 |
| [constant](https://github.com/drksci/conky/tree/main/bench/adapters/floor) | 26cb5e3 | `none` | 0/5 |  |  | 5 | 0 |
| [random](https://github.com/drksci/conky/tree/main/bench/adapters/floor) | 26cb5e3 | `none` | 0/5 |  |  | 13 | 0 |

Best first. A score is out of 100: reaching the goal gives 70, and cost and the harness's own seconds give up to 15 each, against the cheapest and the quickest. Model `haiku`, 5 runs a harness, a pilot.

<sub>[Method and every chart](docs/research/results.md) · [the data](docs/results/pilot-3/runs.csv) · [the protocol](docs/research/benchmark-protocol.md) · [the code that ran](https://github.com/drksci/conky/commit/26cb5e37ab69a0876c548510809e9580722e39b5) · claude-haiku-5-5 at $0.10 in and $0.50 out a million tokens · tokens estimated at 4 characters each</sub>

<br>
<!-- bench:end -->

<!-- dynamics:start -->
### Dynamics

Each trial is drawn from the history of one of its draws, step by step. Every page is one cell, a space is a frame around its members, and cables run between ports coloured by kind, named in the key under each picture. A pen marks what a step is about: yellow for what a character added, teal for what is heard, coral for a write turned away, green for what was kept or shown, mint for a model's thought.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/cards/a-keeper-binds-itself/dynamics-dark.webp"><img src="docs/results/cards/a-keeper-binds-itself/dynamics-light.webp" alt="a keeper binds itself, drawn as it happened in draw 1, the first that passed" width="720"></picture></p>
<p align="center"><sub>A character states a standing limit on the space it works in, and that limit refuses a payment that breaks it. Draw 1 of 5, the first that passed.</sub></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/cards/a-keeper-hears-the-no/dynamics-dark.webp"><img src="docs/results/cards/a-keeper-hears-the-no/dynamics-light.webp" alt="a keeper hears the no, drawn as it happened in draw 1, the first that passed" width="720"></picture></p>
<p align="center"><sub>A character makes its own space listen for refusals, so that what is turned away is counted with no further thought. Draw 1 of 5, the first that passed.</sub></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/results/cards/a-clerk-reads-a-crowded-desk/dynamics-dark.webp"><img src="docs/results/cards/a-clerk-reads-a-crowded-desk/dynamics-light.webp" alt="a clerk reads a crowded desk, drawn as it happened in draw 1, the first that passed" width="720"></picture></p>
<p align="center"><sub>A character with more on record than it can be shown still answers from the record, because its space shows what bears on the matter first. Draw 1 of 5, the first that passed.</sub></p>

<p align="center"><a href="docs/research/trials.md">Every trial, red ones included</a>&nbsp;&nbsp;·&nbsp;&nbsp;<a href="docs/results/cards">the data</a></p>

<br>
<!-- dynamics:end -->

### Topology

A few parts, wrapped in layers, with the world plugging in at the edge. Solid is built, dotted is planned. The [topology guide](docs/guide/topology.md) draws seven views of the same system, and the [architecture index](docs/reference/architecture.md) is the complete inventory.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/figures/fig-topology.dark.svg"><img src="docs/assets/figures/fig-topology.light.svg" alt="Nine small glyphs named vault, page, space, rule, watch, key, link, event and seal, beside concentric rings labelled git, pages, reflexes, spaces, characters and edge, with five connector plugs on the left of the outer wall, three model plugs at its top right and a dotted people plug at its foot." width="800"></picture></p>

Schematic, whole system: the nine parts on the left make the cross-section on the right. Models are tried top to bottom, and of the connectors only the terminal is built.

### Where to read next

1. [Concepts](docs/guide/concepts.md): the ideas in plain words.
2. [Getting started](docs/guide/getting-started.md): the demo, then the same by hand.
3. [Playing a program](docs/guide/playing-a-program.md): a vault with eyes and hands on a terminal game.
4. [Reference](docs/reference/vault-format.md), the [primitives overview](docs/reference/primitives.md) and the [vocabulary](docs/reference/vocabulary.md): the specification.
5. [Design](docs/design.md), the [decisions](docs/decisions/0001-objective.md) and the [research](docs/research/harnesses.md): why it is built this way.

The whole index is [docs/README.md](docs/README.md). To contribute, see [CONTRIBUTING](.github/CONTRIBUTING.md). The pages are also published at [drksci.github.io/conky](https://drksci.github.io/conky/).

<br>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/figures/mark-tri.dark.svg"><img src="docs/assets/figures/mark-tri.light.svg" alt="" width="60"></picture></p>

<p align="center"><sub>Brought to you by</sub>&nbsp;<a href="https://drksci.com"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/figures/mark-drksci.dark.svg"><img src="docs/assets/figures/mark-drksci.light.svg" alt="d/rksci" height="18" align="middle"></picture></a></p>
