---
kind: index
title: Research
status: current
date: 2026-11-29
source: maintainers
---

# Research

## Overview

This folder holds the project's reading of outside work and its own evaluation plans: comparisons of harnesses, protocols, standards and papers, and the protocols for trials before they run. Outside claims are made only from sources fetched and named on the page, never from memory. Start with [harnesses](harnesses.md) for the comparison, and [papers](papers.md) for the register of papers.

## How results are published

Benchmark results are never typed in. `bench/publish.py` writes the charts, the data behind them, the results page and the README block from the run files, and `bench/dynamics.py` writes the trials page. The written output is [benchmark results](results.md) and [trials](trials.md), the chart files are under `docs/results/pilot-3/`, and the cards behind the trials are under `docs/results/cards/`. A pilot says it supports no claim.

## Pages

The `status` of a page says how settled it is: `current` pages were read and checked on the date they carry, and `draft` pages are protocols or plans that have not been run. Every fact about an outside project comes from a page fetched on the date the page names.

| Page | Summary |
|---|---|
| [Anxiety kernels: warnings that reach someone who will act](anxiety-kernels.md) | A reading of a paper on warnings that reach someone who will act, and what it means for pressure and reactions. |
| [Benchmark protocol: the trail](benchmark-protocol.md) | The trail: the protocol for a live benchmark run, fixed before any run (draft). |
| [Benchmarks and evaluations for agent harnesses](benchmarks.md) | Public benchmarks and evaluations for agent harnesses, with what each measures and what conky could take from it. |
| [Browser drivers compared](browser-drivers.md) | Browser drivers compared on how a character could see and act on a page, with sources fetched on one date. |
| [DAIR.AI papers of the week, 2026: relevance index](dair-2026.md) | Relevance index of the weekly paper list, with the date it was last scanned. |
| [How worlds could be found: discovery, registries and federation compared](discovery.md) | How separate worlds could be published, found and linked under a domain: discovery, registries and federation compared. |
| [Evaluation plan](evaluation-plan.md) | The plan for evaluating conky against other harnesses (draft, nothing run). |
| [Felt-sense experiment: does placing a magnitude help a model](felt-sense-experiment.md) | A protocol, fixed before any run, for whether placing a magnitude on something familiar helps a model (draft). |
| [What the research says a harness must do, and where Conky stands](findings-rubric.md) | Thirty-six findings from outside work turned into criteria, each with a way to measure it and conky's score (draft). |
| [What others have that Conky lacks: skip, covered or rethought](gaps.md) | What other frameworks have that conky lacks, and for each whether it is skipped, covered by an existing part or rethought. |
| [Agent harnesses compared](harnesses.md) | Agent harnesses compared with conky on a fixed rubric, from their own documentation. |
| [Observability standards for an agent runtime](observability.md) | Compares open standards for recording what an agent runtime does, so ordinary observability tools can read the record. |
| [Paper register](papers.md) | Register of outside papers considered, with how far each was read. |
| [Personal and team knowledge tools compared on how they hold, link, serve and stream pages](pkms.md) | Personal and team knowledge tools compared on how they hold, link, serve and stream pages. |
| [Protocols for agents, tools and interfaces](protocols.md) | Protocols for agents, tools and interfaces, with what each could mean for a connector. |
| [Benchmark results](results.md) | Generated benchmark results: summary, charts and run counts, written by `bench/publish.py`. |
| [Standards for trees, paths, patches and streams](streams-and-trees.md) | Standards for addressing a node, describing a change, framing a stream of changes and describing an interface tree, with what each costs conky. |
| [Trials](trials.md) | Generated page of the trial cards and their published runs, written by `bench/dynamics.py`. |
| [MARCO: a shared word for where an agent is](where-am-i.md) | A reading of the MARCO paper on a shared word for where an agent is. |
