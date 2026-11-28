---
kind: docs-index
title: Documentation
status: current
date: 2026-11-20
source: maintainers
---

# Documentation

Three layers. Read down only as far as you need.

1. **The README** (project root) is for anyone, with no jargon.
2. **The guide** in guide/ explains the ideas plainly, then walks through the command line.
3. **The technical layer** is the reference in reference/, primitives.md, design.md, the decision records in decisions/ and the research in research/.

Every document starts with frontmatter (kind, title, status, date, source).
scripts/check_docs.py checks it and every link.

## Overview

- [Primitives and architecture](primitives.md) - Every primitive Conky exposes and how they compose
- [design.md](design.md) - The technical model in short
- [Vocabulary](reference/vocabulary.md) - Every name the runtime exposes

## Layer 2: the guide

- [guide/concepts.md](guide/concepts.md): Concepts
- [guide/getting-started.md](guide/getting-started.md): Getting started
- [guide/playing-a-program.md](guide/playing-a-program.md): Playing a program
- [guide/topology.md](guide/topology.md): Topology

## Layer 3: technical detail

### Reference

- [reference/vault-format.md](reference/vault-format.md): Vault format
- [reference/cli.md](reference/cli.md): Command line
- [reference/playbooks.md](reference/playbooks.md): Playbooks
- [reference/rules-and-reactions.md](reference/rules-and-reactions.md): Rules and reactions
- [reference/providers.md](reference/providers.md): Providers
- [reference/connectors.md](reference/connectors.md): Connectors
- [reference/vocabulary.md](reference/vocabulary.md): Vocabulary
- [reference/design.md](reference/design.md): Design tokens and rules for figures
- [reference/architecture.md](reference/architecture.md): Architecture index

### Use Cases

- [use-cases/README.md](use-cases/README.md): Use case index
- [use-cases/sims.md](use-cases/sims.md): The Sims 1
- [use-cases/oregon.md](use-cases/oregon.md): Oregon Trail
- [use-cases/gta.md](use-cases/gta.md): GTA III

### Design

- [design.md](design.md): the technical model in short

### Decisions

- [decisions/](decisions/): 69 decisions from 0001 through 0069

### Essays

- [essays/pressure-not-walls.md](essays/pressure-not-walls.md)
- [essays/rules-not-requests.md](essays/rules-not-requests.md)
- [essays/the-log-is-the-truth.md](essays/the-log-is-the-truth.md)
- [essays/things-that-just-happen.md](essays/things-that-just-happen.md)

### Ideas

- [ideas/](ideas/): 48 ideas from a-minds-desktop through writers

### Project

- [project/roadmap.md](project/roadmap.md): What is next, what is later
- [project/status.md](project/status.md): What exists and what is unverified
- [project/seams.md](project/seams.md): Where the design would strain
- [project/open-questions.md](project/open-questions.md): Open design questions

### Research

- [research/harnesses.md](research/harnesses.md): Harness comparison
- [research/papers.md](research/papers.md): Outside papers indexed
