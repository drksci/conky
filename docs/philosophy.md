---
kind: foundation
title: Philosophy
status: current
date: 2026-11-29
source: maintainers
---

# Philosophy

## Overview

conky is a body for agents. Most agent systems are a mind with no body: a model that has to think about every breath, remember every rule and be trusted to obey every limit. conky takes the other route. Keeping the rules, signing the record and noticing what changed happen by reflex, with no model call, the way breathing does. That leaves the mind free for the part only a mind can do, which is being someone.

Every layer's philosophy in this book descends from the tenets on this page. The [stack page](primitives/README.md) restates them for the six layers, and each layer page restates them for its own parts. The mental models a developer works in, which follow from the tenets, are in [paradigms](paradigms.md).

<p align="center"><img src="assets/figures/body.svg" alt="Two panels. The body holds free reflexes: rule, watch, seal and record, with a breathing pulse. The mind holds one speech bubble, ask a model, marked with a coin because thought costs. An arrow carries only what a reflex cannot do from body to mind." width="760"></p>

Schematic: the body does what follows from state, for nothing. The mind is asked only for what a reflex cannot do, and that costs.

### The tenets at a glance

| # | Tenet | One line | Law |
|---|---|---|---|
| 1 | [History is the truth](#history-is-the-truth) | A change that is not in the Git history did not happen. | [`law.write.only`](reference/architecture.md#law.write.only) |
| 2 | [A refusal is an event](#a-refusal-is-an-event) | A turned-away write is recorded, never dropped. | [`law.refusal.record`](reference/architecture.md#law.refusal.record) |
| 3 | [Rules, not requests](#rules-not-requests) | What must never happen is a rule the runtime evaluates. | [`law.rule.never`](reference/architecture.md#law.rule.never) |
| 4 | [Pressure, not walls](#pressure-not-walls) | What should be noticed is a measure that triggers a reaction. | [`law.pressure.notice`](reference/architecture.md#law.pressure.notice) |
| 5 | [Reflexes are free](#reflexes-are-free-thought-costs) | Whatever follows from state runs with no model call. | [`law.reflex.free`](reference/architecture.md#law.reflex.free) |
| 6 | [Everything is somebody](#everything-is-somebody) | A page is a character, and nothing a model reads says who wrote it. | [`law.embed.anonymous`](reference/architecture.md#law.embed.anonymous) |
| 7 | [Autonomy inside limits that hold](#autonomy-inside-limits-that-hold) | Structure is grown by characters, inside limits they cannot lift. | [`law.reach.down`](reference/architecture.md#law.reach.down) |
| 8 | [Few parts, much said](#few-parts-much-said) | A primitive lands only when something cannot be composed. | [`law.word.exist`](reference/architecture.md#law.word.exist) |
| 9 | [Providers are pages](#providers-are-pages-secrets-stay-out) | A model is reached through a page, and a secret never enters a vault. | [`law.provider.page`](reference/architecture.md#law.provider.page) |
| 10 | [A vault travels alone](#a-vault-travels-alone) | Cloned anywhere, it verifies and holds no private key. | [`law.vault.travel`](reference/architecture.md#law.vault.travel) |
| 11 | [Derived data is disposable](#derived-data-is-disposable-and-costly-answers-are-paid-once) | Anything built for speed is outside the history and safe to delete. | [`law.data.derived`](reference/architecture.md#law.data.derived) |
| 12 | [It always works](#it-always-works) | Every optional part has a fallback that ends in one that needs nothing. | [`law.fallback.always`](reference/architecture.md#law.fallback.always) |
| 13 | [The runtime narrates, pages speak](#the-runtime-narrates-pages-speak) | The runtime's own lines to a model are stage directions in one file. | [`law.word.exist`](reference/architecture.md#law.word.exist) |
| 14 | [No debt](#no-debt) | No shims, aliases, dead code or fix-later notes. | [`law.debt.none`](reference/architecture.md#law.debt.none) |
| 15 | [Evidence, not scripts](#evidence-not-scripts) | Every law has a test that fails without it, and ideas climb rungs. | [`law.docs.check`](reference/architecture.md#law.docs.check) |

> [!NOTE]
> Each tenet below says how it is held. A **check** is a test or script that fails when the tenet is broken. A **review** is a judgement a person has to make, and CLAUDE.md treats a tenet held only by review as a gap to close.

## History is the truth

**The statement.** The vault's Git history is the only authority. State changes only through a write that is committed. Pages are the committed files, and a stray edit is refused by the next write or discarded by `conky rebuild`.

**The image.** A ship's log, kept in ink, in order, signed by whoever was on watch. A rumour that never reached the log never happened aboard.

**In code.** A vault is a Git repository on branch `main`, and a page is `pages/<name>.md`. [`Vault.write`](reference/architecture.md#law.write.only) is the only function that changes a page, and each write is exactly one signed commit ([`law.event.seal`](reference/architecture.md#law.event.seal)). `Vault.verify` fails if the working tree differs from the commits ([`law.page.commit`](reference/architecture.md#law.page.commit)) and checks that each commit is signed by the key of the name it carries ([`law.name.claimed`](reference/architecture.md#law.name.claimed)). conky keeps no log, hash chain or key format of its own, because Git already has them ([decision 0002](decisions/0002-git-is-the-store.md)).

Tests: `tests/test_laws.py::test_write_is_a_signed_commit_with_trailers_and_dates`, `test_hand_edited_page_fails_verify_and_blocks_writes`, `test_a_commit_signed_by_one_name_and_made_as_another_fails_verify`.

**It rules out.** A second store, a database that disagrees with the pages, state kept only in memory, and a log that can be edited without Git noticing. Reading history never calls a model and never evaluates an expression.

**Limit, stated plainly.** Git history can be rewritten locally, and rules are not enforced on commits made outside conky. `verify` catches a bad signature or a stray file, and does not re-judge rules.

## A refusal is an event

**The statement.** A write that is turned away is recorded as an empty signed commit with its reason. A No is part of the story.

**The image.** A turnstile with a counter. It does not argue, and it counts every person it stops.

**In code.** `Vault._refuse` commits an empty commit with trailers `Kind: refused`, `Reason`, `Attempt` and, when a space's rule refused, `From` ([`law.refusal.record`](reference/architecture.md#law.refusal.record)). Six kinds exist: `cycle`, `shape`, `rule`, `watch`, `model` and `limit`. Because a refusal is an event, a page can watch for it with `on: refusal` ([`law.event.notice`](reference/architecture.md#law.event.notice)).

Tests: `tests/test_laws.py::test_a_refusal_can_be_noticed_and_stays_a_refusal`, `tests/test_budget.py::test_a_budget_cannot_be_exceeded`.

**It rules out.** A silent failure, a hidden error log and a refusal that only the caller sees.

## Rules, not requests

**The statement.** Anything that must never happen is a rule the runtime evaluates. A model is never asked to obey a constraint.

**The image.** A guardrail and a sign. A sign saying "keep off" works when everyone reads it and agrees. A guardrail works whether or not anyone is looking.

**In code.** A rule is a [CEL](decisions/0005-rules-in-cel.md) expression such as `!has(page.cups) || page.cups >= 0`, checked before a write is kept ([`law.rule.never`](reference/architecture.md#law.rule.never)). Rules are pure: no clock, randomness or input and output ([`law.rule.pure`](reference/architecture.md#law.rule.pure)). A rule is proven when written, so an unknown name is refused at once ([`law.rule.proven`](reference/architecture.md#law.rule.proven)). A rule may say why in words after `//` ([`law.rule.says`](reference/architecture.md#law.rule.says)). A rule can see who is acting, `event.by` ([`law.rule.who`](reference/architecture.md#law.rule.who)).

Tests: `tests/test_laws.py::test_rule_error_refuses`, `tests/test_says.py`, `tests/test_who_acts.py`. The essay is [rules, not requests](essays/rules-not-requests.md).

**It rules out.** A prompt that says "never sell more than you have", a model-judged guard, and a rule that reads the clock.

## Pressure, not walls

**The statement.** Anything that should be noticed rather than forbidden is a measure that triggers a reaction, not a wall that stops work.

**The image.** A pressure gauge on a boiler. It does not stop the boiler. It makes the pressure visible, and something else decides what to do about it.

**In code.** A measure is a page watching itself: `{on: daybook, when: "true", set: {pressure: size / 400}}`. Its value is committed as an event, so history never evaluates an expression ([`law.measure.watch`](reference/architecture.md#law.measure.watch), [`law.pressure.notice`](reference/architecture.md#law.pressure.notice)). A second watch on `pressure` is the reaction. See [pressure, not walls](essays/pressure-not-walls.md).

Tests: `tests/test_laws.py::test_other_size_is_visible_to_a_watcher`, `test_page_without_a_size_rule_accepts_a_large_body`.

**It rules out.** A hard size cap where a nudge would do. Acting on a pressure, which the idea pages call relief, is not built yet.

## Reflexes are free, thought costs

**The statement.** Whatever follows from state happens as a reflex, with no model call, so thought can go into character, judgement and conversation. Avoiding the model is never the aim.

**The image.** Breathing, blinking and the knee jerk, set against deciding what to say at a party. The body handles the first set without you. Attention goes to the second.

**In code.** A watch entry with `set` evaluates expressions and writes fields. The page that reacts signs its own write, with `Cause:` naming the event that triggered it ([`law.reflex.free`](reference/architecture.md#law.reflex.free)). A codec reflex copies fields by bindings, also with no model call ([decision 0071](decisions/0071-a-codec-turns-one-tree-into-another-by-reflex.md)). Only an `ask` entry calls a model, and it is counted against a budget ([`law.budget.held`](reference/architecture.md#law.budget.held)). See [things that just happen](essays/things-that-just-happen.md).

Test: `tests/test_laws.py::test_reaction_is_caused_by_and_signed_by_the_reacting_page`. The balance, that reflexes are used for what is mechanical and thought is spent on what matters, is held by review.

**It rules out.** A model call to decide whether a number is below ten, and a harness that makes a model re-read its own rules every turn. It does not rule out thought: a character is meant to think about what only a mind can.

## Everything is somebody

**The statement.** A page is a character with an identity, a temperament and a voice, not a record with fields. Nothing a model is shown says whether another page was written by a person or by a model, so every "I" and "you" it reads is somebody's.

**The image.** A village where everyone has a name and a manner, and nobody carries a badge saying whether they are real. The rules exist so each can be lively without being dangerous.

**In code.** Embeds show a page's words and nothing about its author ([`law.embed.anonymous`](reference/architecture.md#law.embed.anonymous)). A reaction is signed by the page that reacted, so a page acts as itself. See [decision 0020](decisions/0020-everything-is-somebody.md) and [a page with a self](ideas/character.md).

Test: `tests/test_embeds.py::test_what_a_nested_embed_shows_says_nothing_about_who_wrote_it`.

**Unbuilt.** A generated temperament and voice for every page ([`part.character.self`](reference/architecture.md#part.character.self), [`part.character.face`](reference/architecture.md#part.character.face)) are planned. Today a page can ask a model, and its manner comes from its body text and the spaces it lies within.

**It rules out.** A "system" page type the model is told to treat differently from a "user" page.

## Autonomy inside limits that hold

**The statement.** Structure is grown by the characters from a small seed, never installed for them. One character and a prompt is a complete starting state. The runtime supplies limits, not plans. A character improves the system only by writing pages, so every improvement is signed, visible and reversible.

**The image.** A garden with a fence. The gardener may plant anything inside, and the fence is not a plant.

**In code.** Three laws of [decision 0029](decisions/0029-autonomy-inside-limits-that-hold.md): a character writes only inside the space it was given ([`law.reach.down`](reference/architecture.md#law.reach.down)); a member adds a rule and cannot remove one ([`law.rule.tighten`](reference/architecture.md#law.rule.tighten)); and the runtime is not a page, so no character can change it ([`law.runtime.fixed`](reference/architecture.md#law.runtime.fixed)). An answer may be pages ([`law.answer.pages`](reference/architecture.md#law.answer.pages)), written by the asking page with a `bound` check that refuses a page outside the space, a `secret` or `command` field, or a changed `budget`.

Tests: `tests/test_pages.py::test_a_page_outside_the_space_is_refused_and_recorded_and_the_others_land`, `test_a_character_cannot_write_a_secret_or_a_command_into_a_page`.

**It rules out.** A runtime that installs agent roles, workflows or tool registries for the characters. The benchmark starts every arm from one agent.

## Few parts, much said

**The statement.** The runtime holds the fewest primitives and fixed behaviours that still let characters compose everything else. A primitive lands only when something a character needs cannot be composed from what exists, shown by a card that fails without it.

**The image.** A small alphabet. Twenty-six letters say more than a thousand pictographs, and you can add words without adding letters.

**In code.** Five ideas (page, space, rule, watch, key) and a short, fixed list of keys. [`law.word.exist`](reference/architecture.md#law.word.exist) holds that [the vocabulary](reference/vocabulary.md) lists what exists, compared with the code in both directions. Domain structures such as ledgers and approvals are patterns made from existing words, never runtime features ([decision 0009](decisions/0009-patterns-not-features.md)). The nine-step idea walk in CLAUDE.md asks "who does it", and if a character could add the thing for itself, the runtime builds nothing.

Test: `tests/test_house.py::test_vocabulary_agrees_with_the_code`.

**It rules out.** A shipped catalogue of patterns, a new key for every feature, and a word that the vocabulary page does not list.

## Providers are pages, secrets stay out

**The statement.** A provider is a page. A secret is never written to a vault. A model sees its prompt and nothing else.

**The image.** A phone book entry and a key in your pocket. The entry says whom to ring, and the key never goes in the book.

**In code.** A provider page holds `api`, `url`, `model`, `secret` (a name, never the value) or `command`. Secrets are read from `CONKY_SECRET_<NAME>` or a file in the key folder ([`law.provider.page`](reference/architecture.md#law.provider.page)). A command provider is started in an empty temporary folder with its tools off, so it sees the prompt only. See [providers](reference/providers.md).

Tests: `tests/test_model.py::test_changing_provider_is_editing_one_page`, `tests/test_command.py`.

**It rules out.** A key in a page, a model with ambient access to the file system, and a hard-wired vendor.

## A vault travels alone

**The statement.** A vault cloned or bundled anywhere verifies, and it holds no private key. Anyone given only the folder can read and check it with Git.

**The image.** A sealed letter that carries its own proof of who wrote it.

**In code.** Private keys live in a separate directory, and the vault holds only `keys/allowed_signers` ([`law.vault.travel`](reference/architecture.md#law.vault.travel)). A golden vault under `tests/golden/` is read by every version, which holds the format stable ([`law.vault.golden`](reference/architecture.md#law.vault.golden)). Between theatres, a letter is taken only if its signing key is pinned on the peer page ([`law.post.pinned`](reference/architecture.md#law.post.pinned)).

Tests: `tests/test_laws.py::test_init_sets_the_repository_up_for_plain_git`, `test_golden_vault_still_reads`, `test_nothing_unverified_is_ever_attributed_to_a_peer`.

**It rules out.** A hosted service the vault cannot be read without, and a format that changes shape without a forward re-projection. There are no down-migrations ([decision 0010](decisions/0010-no-debt-no-down-migrations.md)).

## Derived data is disposable, and costly answers are paid once

**The statement.** Anything built to make a vault faster or nicer to use is derived data: optional, outside the history, rebuildable from the vault alone and safe to delete. Anything costly is cached by content, so it is paid for once.

**The image.** A photocopy of a document. Lose it and nothing is lost, because the original is on file.

**In code.** The answer cache under `~/.conky/cache` is keyed by the prompt as sent, the provider and the moment, so a character still answers afresh after a new event. Modes are `on`, `off`, `refresh` and `only`. `conky export` writes Obsidian and Notion views from the committed pages. Neither is read as the truth. See [decision 0017](decisions/0017-derived-data.md) and [decision 0030](decisions/0030-pay-once.md).

Test: `tests/test_cache.py`.

**Unbuilt.** The general law, [`law.data.derived`](reference/architecture.md#law.data.derived), is planned, and tables and indexes beside a page are not built. The cache and the exports are the derived data that exists.

**It rules out.** A second source of truth, and a repeated model call for an identical question at an identical moment.

## It always works

**The statement.** Every optional part has a default. Anything that can be missing or fail has a fallback that still does something useful, tried in a stated order and ending in one that needs nothing. A failing piece lowers the result and says so in the record. It never blocks a write.

**The image.** A lift with stairs beside it.

**In code.** With no model configured, `conky ask` writes a plain sentence and exits 0. Detection tries `CONKY_PROVIDER`, then an Anthropic key, an OpenAI key, `claude` and `codex` on the path, then the sentence ([`law.fallback.always`](reference/architecture.md#law.fallback.always)). A failed provider is retried up to three times when the failure may pass, then the next one is tried. Rules stay strict throughout.

Tests: `tests/test_command.py::test_detection_lists_anthropic_then_openai_then_claude_then_codex`, `tests/test_retry.py`.

**It rules out.** A required setup step before the first write, and an error that does not say what to do next.

## The runtime narrates, pages speak

**The statement.** The runtime's own lines to a model are stage directions, told in the third person, naming pages and never saying "I" or "you". They live in one file, `src/conky/voice.md`. A model answers in the voice it is spoken to in, so speech comes from pages.

**The image.** A theatre programme and the actors. The programme describes the scene. The actors speak.

**In code.** `voice.line(key, **values)` reads one section of `voice.md`. `tests/test_house.py` checks that the code asks for exactly the sections the page holds. Some refusal strings are still hard-coded in `vault.py`, `page.py` and `model.py`, and those are documented where they occur.

**It rules out.** A runtime that speaks in the first person to a model, and a prompt that is assembled from strings scattered through the code.

## No debt

**The statement.** No shims, deprecated aliases, dead code or fix-later notes. Replacing something removes the old thing in the same change. Existing code is reference, not an obligation.

**In code.** [`law.debt.none`](reference/architecture.md#law.debt.none), held by `tests/test_house.py::test_no_fix_later_notes`.

**It rules out.** A compatibility layer, a list of banned or retired names, and a "temporary" workaround.

## Evidence, not scripts

**The statement.** Every law lands with a test that fails when the law is removed. Before a mechanism is dropped, the change states what it guaranteed and keeps each guarantee under a test or gives it up in writing. Nothing malformed lands: every form a page can declare has examples written wrongly under `tests/invalid/`. Benchmark results come only from unscripted runs.

An idea states its rung wherever it is mentioned: **idea**, **folded**, **enforced** or **proven**. It climbs one rung at a time, and `scripts/check_docs.py` checks it ([`law.docs.check`](reference/architecture.md#law.docs.check)).

**It rules out.** A claim in the documents that no test or run supports.

## Outside protocols stay outside

**The statement.** Outside protocols are reached through connectors beside the vault, never built into the core. A connector holds no state and writes through the same rules as anyone.

**In code.** The terminal connector gives a vault eyes and hands on a program, and the post connector carries letters between theatres. Each writes as its own actor and its writes can be refused like any other. See [connectors](reference/connectors.md) and [decision 0021](decisions/0021-the-outside-arrives-as-pages.md). Held by `tests/test_connect.py` and `tests/test_post.py`.

## What these tenets leave out

The runtime does not plan for a character. It has no hidden timer, no batch that hides several changes in one, no second authority and no control by instruction ([`law.scope.out`](reference/architecture.md#law.scope.out), [decision 0018](decisions/0018-not-doing.md)). Anything that runs in the background must declare a budget and be metered ([`law.spend.meter`](reference/architecture.md#law.spend.meter)). That law is not built, and no background work exists to meter yet.

## Where to go next

- [Paradigms](paradigms.md): the mental models these tenets give a developer.
- [The stack](primitives/README.md): the tenets applied to the six layers.
- [Vocabulary](reference/vocabulary.md): the names the tenets refer to.
- [Essays](essays/README.md) and [decisions](decisions/README.md): the reasons in full.
