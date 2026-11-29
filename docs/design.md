---
kind: design
title: Design
status: current
date: 2026-11-29
source: maintainers
---
# Design

The technical model in short. The index of everything is the [architecture index](reference/architecture.md), generated from the code and the documents. The detail is in the reference pages and the decision records. For the ideas in plain language, start with [concepts](guide/tour.md).

## The model

Everything in a vault is somebody: a page is a character with an identity, a temperament and a voice, not a record with fields. Signed history, rules and reactions are the body, reflexes a creature never thinks about, so characters can be lively without being dangerous. Reflexes are free, so thought goes into character ([decision 0020](decisions/0020-everything-is-somebody.md), [a page with a self](ideas/character.md)). Today a page can ask a model. Nothing yet gives a page a generated temperament or voice.

A vault is a plain Git repository. Its pages are Markdown files under `pages/` and its history is the authority: every change is one signed commit, and a refused write is recorded as an empty signed commit. What is not in the history did not happen.

conky keeps no log, hash chain or key format of its own. Git already gives tamper-evident history, signed commits, exact restore, transport by clone, push or bundle, and atomic multi-file changes. conky adds rules, reactions, measures and a few conventions ([decision 0002](decisions/0002-git-is-the-store.md)).

An event is a commit. A seal is its signature. The vault holds public keys only; private keys live in a separate directory. A reader given only the vault can verify and read it with nothing but Git.

## Asking a model

A model is reached through a provider page, and a watch entry asks the question. The answer is an ordinary signed write by the asking page, so the history holds the question, the model and the answer, and reading it needs no model. A provider's secret is looked up by name outside the vault. See [providers](reference/providers.md) and [decision 0019](decisions/0019-providers-are-pages.md). The tests reach no live model: they use stand-in servers and small programs, and live runs are made by the benchmark.

## Derived data

Anything built to make a vault faster or nicer to use is derived data: indexes, caches, snapshots and generated views. It is optional, lives outside the history, and can be rebuilt from the vault alone. Deleting it loses nothing, and nothing reads it as the truth ([decision 0017](decisions/0017-derived-data.md)). The answer cache, the `post` outboxes and the `export` folders are built and are derived data. Indexes and views of the history are not built.

## The six layers

The code holds six layers, from the store upwards. Each rests on the one before. The [architecture index](reference/architecture.md#3-layers) lists every part of each, and [the stack](primitives/README.md) explains them.

| # | Layer | Holds |
|---|---|---|
| 1 | Git | The repository, signed commits, keys, clone and bundle. |
| 2 | Pages and history | The page format, the write path, trailers and refusals. |
| 3 | Reflexes | CEL rules, reactions, measures and the codec. |
| 4 | Spaces | `within`, and what a space hands down. |
| 5 | Characters | Asking a model, providers, budgets and answers that are pages. |
| 6 | The edge | The command line, connectors, the theatre, export and assimilation. |

## The whole design in one table

Conky has five ideas: page, space, rule, watch and key. Nearly everything proposed for it is those five plus eight general capabilities. The state column says what exists, as recorded in [status](project/status.md).

| # | Capability | State |
|---|---|---|
| 1 | Spaces hand down rules, fields, words, reactions and asks, and a page may join several spaces | Built. A handed-down `ask` needs a budget on the space ([0070](decisions/0070-a-space-with-a-budget-hands-asks-down.md)). |
| 2 | Time as an ordinary change: a clock page | Not built. |
| 3 | Several pages changed in one commit, with rules that can see the whole group | Not built. |
| 4 | Rules that can see who signed a change and how it arose | Who signed is built: a rule reads `event.by` and calls `within()` ([0053](decisions/0053-a-rule-sees-who-acts-and-a-name-cannot-be-borrowed.md)). Approvals and a gatekeeper built on it are not. |
| 5 | Trying a change on a throwaway branch | Not built. |
| 6 | Pages that ask a model, with a budget | Asking is built. A budget counted in asks is built ([0058](decisions/0058-a-budget-the-runtime-holds.md)); time, tokens and money are not. |
| 7 | Tables beside a page | Not built. |
| 8 | Derived data: indexes, summaries and views that can be deleted | The rule is recorded. The cache, outboxes and exports exist. Indexes and views of the history do not. |

Outside the eight is how two vaults relate. Letters between two theatres are built (the `post` connector, [decision 0054](decisions/0054-a-letter-crosses-between-two-theatres-over-a-carrier.md)), and splitting one vault is an open question.

1. **Handing down.** A space hands down its rules, its fields, its words, its reactions and its asks, and a page may join several spaces. A pattern is then a space, and permission and identity ride on the same chain. See [what a space hands down](ideas/inheritance.md), [permission that stays out of the way](ideas/gatekeeper.md) and [a seed, an identity and a face](ideas/seeds-and-faces.md).
2. **Time.** There is no hidden timer. Time passes when a clock page is written, and anything that depends on time watches that page. See [the clock](ideas/clock.md) and [staleness](ideas/staleness.md).
3. **Groups.** Git can commit several files together, but a write changes one page per commit today. A write that changes several pages, and a rule over the whole group, which a ledger-like pattern needs, are not built. See [patterns](ideas/patterns.md).
4. **Who signed.** A rule sees who is acting through `event.by`, and `within(NAME, SPACE)` asks whether that actor lies within a space, so permission needs no new mechanism. What caused a change, and approvals, are not yet visible to rules. See [approvals](ideas/approvals.md).
5. **Trying first.** A change is applied on a throwaway branch, the consequences are reported and the branch is discarded. See [dry run](ideas/dry-run.md).
6. **Asking a model.** A page can ask a model and write the answer as an ordinary signed change. An entry that names a space with `writes` can take an answer that is pages, each an ordinary write by the asking page inside that space ([an answer that is pages](reference/rules.md#an-answer-that-is-pages)). A page may declare a budget of asks, counted from the history; past it an ask is refused for `limit`, and writing the budget again refills it ([0058](decisions/0058-a-budget-the-runtime-holds.md)). Budgets in time, tokens or money are not built. Asking is how a page thinks, and budgets bound the cost, not avoidance of the model: reflexes are free, so thought goes into character ([decision 0020](decisions/0020-everything-is-somebody.md), [a page with a self](ideas/character.md)). See [pages that ask a model](ideas/model-pages.md) and [background minds](ideas/background-minds.md).
7. **Tables.** Tabular data sits as Parquet beside its page, so it travels with the vault. See [tables](ideas/tables.md).
8. **Derived data.** Indexes, summaries and views are optional, live outside the history and can be deleted ([decision 0017](decisions/0017-derived-data.md)). See [the history is the trace](ideas/trace.md), [the people's view](ideas/obsidian-view.md) and [a screen from the pages](ideas/a2ui.md). Connectors for outside protocols and the composed screen belong here too: see [connectors](ideas/connectors.md) and [the compositor](ideas/compositor.md).

## The parts

- **Pages and the vault format.** Layout, commit conventions and trailers, signing and identity, and what `verify` checks: [vault format](reference/vault.md).
- **Rules, reactions and measures.** The expression language, variables in scope, the `each` rules spaces hand down, refusal reasons, the reaction depth limit and measures built from self-watches: [rules and reactions](reference/rules.md).
- **Providers.** How a page reaches a model, the wire formats and the command provider, and where secrets live: [providers](reference/providers.md).
- **Connectors.** The terminal connector, and the post connector that carries letters between theatres: [connectors](reference/connectors.md).
- **The command line.** Each command, its options, exit codes and errors: [command line](reference/cli.md).

## Decisions

Each choice has a record in [decisions](decisions/). These shape the whole design:

- [Git is the store](decisions/0002-git-is-the-store.md)
- [Rules in CEL](decisions/0005-rules-in-cel.md)
- [Reflexes are free, so thought goes into character](decisions/0007-inference-for-real-thinking.md)
- [Everything is somebody](decisions/0020-everything-is-somebody.md)
- [Providers are pages](decisions/0019-providers-are-pages.md)
- [Measures are self-watches](decisions/0008-measures-are-self-watches.md)
- [Patterns, not features](decisions/0009-patterns-not-features.md)
- [A codec turns one tree into another by reflex](decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md)

## Known gaps

Two design questions are open, in [open questions](project/open-questions.md). Rules are not enforced on commits made outside conky. Write throughput is limited by one signed commit per write. See [status](project/status.md).

## Not built yet

In roadmap order:

1. Seeds, faces and a self for every page.
2. The clock, then budgets for model pages and the first background mind, then staleness and relief.
3. Several pages in one commit, with rules that see the group.
4. Approvals and the gatekeeper, built on the rules that already see who signed.
5. Dry run.
6. Rename with link repair, then tables stored as Parquet beside their page ([decision 0003](decisions/0003-data-beside-pages.md)).
7. Derived data: trace summaries, the people's view and the A2UI screen.
8. The pattern maker, then direction and drift.
9. The model-backed resume test and the harness-neutral benchmark.
10. A core in Rust that runs without Git and in a browser ([decision 0012](decisions/0012-rust-core-planned.md)).
11. How two vaults relate, after a vault is split.

The full list, with identifiers, is the [roadmap](project/roadmap.md).
