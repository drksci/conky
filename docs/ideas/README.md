---
kind: index
title: Ideas
status: current
date: 2026-11-29
source: maintainers
---

# Ideas

## Overview

This folder holds one page per candidate idea. An idea page names its source, says what it composes from, and says what would show it wrong. Every idea sits on a rung of a ladder: idea, folded into the design, enforced by code and a test, or proven by an unscripted run. The rung is the page's `status`. Read the summary first, then open the page for the image, the general case and the trial. Built behaviour is described in [the design](../design.md) and [the vocabulary](../reference/vocabulary.md), and the generated [architecture index](../reference/architecture.md) shows which ideas have a part built.

| Idea | Rung | Summary |
|---|---|---|
| [A mind's desktop](a-minds-desktop.md) | idea | A character's reading and asking is shown as a desktop of windows that open as pages are read and close as attention moves on. |
| [A screen from the pages](a2ui.md) | idea | A page can be shown to people as a screen, described in the A2UI format. |
| [Approvals as a pattern](approvals.md) | idea | A change that needs several parties to agree is a proposal page, signed agreement from each approver, a rule that counts them, and a reaction that applies the change once the rule is met. |
| [The architecture as pages](architecture-as-pages.md) | idea | Each entry of the architecture index becomes a page in a vault of the project's own, so notes about a part can watch it. |
| [Arcs](arcs.md) | idea | A primary purpose with branches, each scored by its distance from it. Not yet worked out. |
| [Assimilation test](assimilation-test.md) | idea | Hand a fresh consumer only a stopped vault, by git clone or a bundle, and score whether it resumes correctly. |
| [Attention: who hears what, and at which layer](attention.md) | idea | Every page hears what it chose to hear at the cheapest layer that can deal with it, and a thinking page is shown only what its own household passed up. |
| [Auto-linking](auto-linking.md) | idea | The runtime links new domain terms, so nobody has to link them by hand. |
| [Background minds](background-minds.md) | idea | Cheap model pages with a declared budget do a character's quiet thinking: doubt, curiosity, tidying and orientation. |
| [Context that flows down](cascading-context.md) | idea | A page sees the shared facts of the spaces above it (a season, a budget, a house style) in its rules, reactions and embeds, so they are neither repeated nor hidden. |
| [A page with a self](character.md) | idea | Any page may carry a self: a seed and face, a few words of temperament, and a voice, so its words are its own. |
| [Time as an ordinary change](clock.md) | idea | Time passes when a clock page is written, and anything that depends on time watches that page. |
| [A codec: one tree into another, written once and applied by reflex](codec.md) | idea | A codec turns what a driver produces into something a character can read, and what a character intends into what the driver needs. |
| [The compositor: a screen that is asked for once](compositor.md) | idea | A page asks a model once how a page should be laid out, records the answer as a layout page, and draws the screen from it with no further model call. |
| [Connectors: every protocol is a door, not a room](connectors.md) | idea | Conky speaks the protocols people already use through connectors, and none of them lives inside it. |
| [Direction and drift](direction-and-drift.md) | idea | A goal is a page, and any page's recent activity can be read against it as in phase (effort is adding up), drifting (busy without direction) or out of phase (something important is. |
| [Trying a change first](dry-run.md) | idea | Before a change is made, an actor can ask what would happen: it is applied on a throwaway branch, the consequences are reported, and the branch is discarded. |
| [Energy unit](energy-unit.md) | idea | A synthetic unit of value flow, which conserves only if the conversion into it is itself recorded. |
| [Faculties](faculties.md) | idea | A character says what it wants in a sentence, and a faculty that watches its page writes the form: a rule, an entry or a link. |
| [A felt sense of magnitude](felt-sense.md) | idea | A magnitude reaches a character placed on something it already understands, not as a bare number. |
| [Permission that stays out of the way](gatekeeper.md) | idea | A space can name a gatekeeper page, and a change that needs permission is held as a proposal until the gatekeeper answers, so the actor never handles permission itself. |
| [A habit: what recurs is thought about once](habit.md) | idea | A habit is a kept conclusion, a case a page wrote down so that it need not think about the same situation twice. |
| [Taste is a page](house-style.md) | idea | How a vault looks and sounds is kept as ordinary fields on a taste page at the top space, and every page below inherits it like any other shared context. |
| [What a space hands down](inheritance.md) | idea | A space hands down its rules today, and a write that changes a page's within is judged by the rules of the spaces it leaves as well as those it joins (decision 0022, built with decision. |
| [Keys that change hands](keys.md) | idea | Keys can be retired and revoked by signed changes to the committed list of allowed signers, so a vault outlives its keys. |
| [Learned reactions](learned-reactions.md) | idea | When a model-backed page keeps giving the same answer to the same question, the answer becomes a reaction and the model is no longer asked. |
| [Ledger](ledger.md) | idea | Every movement of money, stock or inference cost debits one place and credits another, so the total is conserved. |
| [A look: a kind's page says how its pages are drawn](looks.md) | idea | A kind's page declares in a `look` field how its pages are drawn, so the drawing lives in the vault and not in each viewer. |
| [Measures](measures.md) | enforced | A measure is a pure function over pages and the log, like a rule that returns a number. |
| [Which model answers is a page](model-choice.md) | idea | Today a question goes to the provider its entry names, or to the first one detected in a fixed order (decision 0024). |
| [Pages that ask a model](model-pages.md) | enforced | A page can pose a question state cannot answer to an AI model and write the answer back as an ordinary signed change, so the answer is recorded, attributable and subject to the same rules. |
| [Obsidian view](obsidian-view.md) | idea | A vault is already a folder of Markdown pages with [[links]], so it opens in Obsidian as it is. |
| [Reading the field](outside-reading.md) | idea | A vault that keeps up with a field reads feeds, paper indexes and standards pages through a connector, writing each new item as a page marked as from outside. |
| [Patterns](patterns.md) | idea | The runtime holds no domain machinery such as a ledger. |
| [Where a value came from](provenance.md) | idea | A rule is handed an `origin` for the write it judges: who signed it, what kind it was and whether a model answered. |
| [Renaming without breaking anything](rename.md) | idea | Renaming or moving a page is one change that also rewrites every link and embed pointing to it, so nothing breaks and nobody tidies up. |
| [A page that reviews](reviewer.md) | idea | A check on meaning, such as whether a summary is faithful or a page carries planted instructions, cannot be a rule, because rules are pure (decision 0005). |
| [What is happening can be watched](said-beside.md) | idea | What is happening and not yet recorded is written as lines to a file beside the vault, outside the history, which the runtime never reads back. |
| [A seed, an identity and a face](seeds-and-faces.md) | idea | Every identifiable page carries a fixed seed phrase, a stable identifier and a monochrome face drawn from it. |
| [Nothing goes stale](staleness.md) | idea | Every page can carry a measure of how long it has gone untouched, rising as the clock moves. |
| [Standing](standing.md) | idea | What is shown first is decided by a measure derived by reflex from links, recent writes, age and an urgency field. |
| [One step at a time](stepping.md) | idea | A vault can be run one change at a time, stopped on a condition, looked at as it was at any change and branched from there, with no state that is not already in the history. |
| [Text as it arrives](streaming.md) | idea | A person watching a screen wants to see an answer form. |
| [Tables](tables.md) | idea | A page can have files beside it, and a table is the first kind. |
| [A rule sees the page as it was](the-page-as-it-was.md) | idea | A rule can read `event.was`, the fields a page had before the write being judged, so a constraint on change is written as a rule. |
| [Thought to change](thought-to-change.md) | idea | A background process turns free-form thinking into validated changes. |
| [The outside arrives as pages](tools.md) | idea | A connector brings a space into the vault: the pages it writes are what it perceives, and the pages others write to are what it can do. |
| [The history is the trace](trace.md) | idea | Every change is already a signed entry that names its cause, so the history is a complete trace by default. |
| [Vault splitting](vault-splitting.md) | idea | When a vault grows too large or too busy, a space becomes its own vault (its own Git repository) that the parent links to, so history and write load divide along lines the organisation. |
| [Several writers at once](writers.md) | idea | A connector, a person at the command line and a background page can each want to write to one vault at the same moment. |
