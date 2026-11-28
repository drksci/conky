---
kind: use-case-index
title: Use Cases
status: current
date: 2026-11-20
source: maintainers
---

# Use Cases

These pages describe how Conky bridges the outside world with the harness.
Each use case traces the full path from stimulus to action:

**Outside → Connector → Raw Surface → Codec → Page → Character → Intention → Codec → Hands → Connector → Outside**

Every use case is a design, not a demo. What is built is stated; what is designed but not built
is called out.

| Use case | Connector | Raw surface | Characters | State |
|---|---|---|---|---|
| [The Sims 1](sims) | House host (JSON lines) | Structured JSON tree | Resident, Caretaker, House Rules | Designed; host built |
| [Oregon Trail](oregon) | Terminal (PTY) | Text screen (60 lines) | Ma, Jed, Doc, Tully | Simplified trail built |
| [GTA III](gta) | Memory reader (API shim) | Structured JSON tree | Claude, Lookout, Fence, Conscience | Designed only |


> **See also:** The [primitives](../primitives) page explains the architecture. The [reference docs](../reference/) have the full specification for connectors, providers, rules and every mechanism.

## The bridging path

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../assets/figures/fig-bridge.dark.svg">
<img src="../assets/figures/fig-bridge.light.svg" alt="Bridge path." width="800">
</picture>


1. **Connector** — A process beside the vault that reads the outside surface and writes to pages.
2. **Raw surface** — What the connector sees: text, JSON, pixels, written to a page as it arrives.
3. **Codec** (planned, [codec.md](../ideas/codec.md)) — Bindings from raw tree to character tree.
4. **Perception** — What a character sees, filtered through spaces, rules and codec.
5. **Character** — A page with watch entries and asks. It reads, judges and decides.
6. **Intention** — The character writes its answer: a field, a page, a hands entry.
7. **Outward codec** (planned) — Page fields become connector commands.
8. **Acting** — The connector sends keystrokes or commands to the outside program.

See [connectors reference](../reference/connectors.md) and [playing a program](../guide/playing-a-program.md).
