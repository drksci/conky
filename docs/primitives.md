---
kind: reference
title: Primitives and architecture
status: current
date: 2026-11-20
source: maintainers
---

# Primitives and architecture

This page lists every primitive Conky exposes, organised by layer from the
ground up. Each layer sits on the one before it. For the full specification
see the reference directory. For every name the runtime exposes see the
vocabulary page.

## Layer 0: the store (Git)

A vault is a Git repository where every change is a signed commit. The
history is the truth: nothing happens outside it.

Concepts: vault, key, seal, event.

| Primitive | What it does |
|---|---|
| init | Create an empty vault. |
| write | Commit a change to a page, or commit its refusal. |
| read | Return a page with its embeds resolved. |
| log | Print the history, oldest first. |
| verify | Check the tree, objects, seals and history. |
| rebuild | Restore the working tree from the committed state. |
| assimilate | Take over a stopped vault from its folder alone. |

Built: yes. Every line above works against real vaults.

## Layer 1: pages and history

### Pages

A page is Markdown with frontmatter. It has a name (the filename without
.md), a body (ordinary text), and fields (named values: numbers, text,
booleans, lists, maps). Everything is a page - a character, a rule set,
a store of data, a provider, a space, a letter. The same format holds
everything.

Reserved keys: within, rules, watch, budget. These are the fields the
runtime reads. Everything else is a value the page's author wrote.

Embeds: ![[page]] reads a page's body. ![[page#field]] reads one field.
![[space#members]] lists the pages within a space. ![[page#context]]
shows what the spaces above a page say. Embeds are followed to a depth
of 3.

### The write path

A write goes through this sequence:

1. Check the working tree is clean (no hand edits).
2. Load the page, apply the changes.
3. Judge the page's own plain rules.
4. Judge the each rules of every space above it, nearest first.
5. Sign and commit with trailers: Kind, Page, Cause, Model, Read.
6. Run every watcher.
7. Return the commit id.

### Refusals

A write that fails any step is refused and recorded as an empty signed
commit. The refusal has a reason:

| Reason | When |
|---|---|
| shape | A reserved key is malformed: wrong type, unknown field. |
| rule | A rule is false, or fails to evaluate. |
| cycle | Reactions deeper than the limit of 12. |
| watch | A watch condition or value failed. |
| model | A question to a model could not be asked. |
| limit | A budget exceeded, or a write outside the named space. |

Built: yes.

### Trailers

Every commit carries trailers: Kind (write or refused), Page (the page),
Cause (the event whose reaction this is), Reason (why refused), Model
(the provider), Read (pages embedded), Cache (hit or miss), Budget (asks
set), From (the space whose rule refused).

### Identity and signing

Every commit is signed with the author's SSH key. The key stays outside
the vault. The vault holds only public keys in keys/allowed_signers and
the list only grows: a name is claimed by first use and cannot be borrowed.

### What verify checks

- The tree matches the latest commit (no stray edits).
- Git objects pass git fsck.
- Every commit is signed by a key in allowed_signers and the signer
  matches the name in the commit.
- The trailers are of the right shape.
- No private key material is under the vault folder.

Built: yes.

## Layer 2: reflexes (rules, watches, measures)

### Rules

Rules are CEL (Common Expression Language) expressions. They are evaluated
before every write. A rule that returns anything other than true refuses
the write.

Variables in scope for rules: page (the fields after the write), space
(fields handed down by spaces above, nearest winning), size (byte length),
text (the body), event (the write being judged: kind, by, reason, id),
asks (spent and left).

Kinds of rule:

- Plain rule - applies to its own page only. States an invariant.
  rules:
    - page.cash >= 0

- Each rule - written on a space, applies to every page within that
  space at any depth. Never applies to the space itself.
  rules:
    - each: page.amount <= space.cash - 20

- A rule that says why - words after // become the refusal reason.
  rules:
    - each: !has(page.cups) || page.cups <= 50 // Sell 50 cups at most.

Who may write: event.by names the actor. within(NAME, SPACE) asks
whether a page lies within a space. So a space can say who may write:
  each: within(event.by, staff)

Text functions: split, substring, indexOf, trim, lowerAscii, replace,
join, captures, capturesAll, terms.

Built: yes.

### Watches (reactions)

A page watches another page through entries in watch. When the watched
page changes and the when condition holds, the watcher acts.

Watch entry keys: on (the page to watch, or a relation: within, link,
refusal), when (CEL condition), set (fields to write), ask (question
to a model), each (wraps an entry of a space: every member carries it).

Variables in scope for watches: all of page, space, size, text, event,
asks from rules, plus: other (fields of the page just written),
other_text (its body), other_size (its byte length), other_name (its name).

Reaction cascade: After a write, every page in name order is checked
for matching watch entries. Each reaction that changes its page triggers
its own watchers in turn, depth first. Depth is bounded at 12. A reaction
that leaves the page unchanged is skipped.

Built: yes.

### Measures

A measure is a page watching itself. It records a number as its own event,
so reading history never evaluates an expression.

  watch:
    - on: stand
      when: true
      set:
        pressure: size / 400

Pressure is the first use. Nothing yet relieves pressure.

Built: yes.

### Handed-down reactions

A space may hand down a watch entry to every page within it:

  watch:
    - each:
        on: bell
        when: has(page.cups)
        set:
          rang: other.n

Each member carries the entry as if it wrote it itself. Only set is
handed down; ask is refused (nothing meters an ask across members yet).

Built: yes (set only).

## Layer 3: spaces and context

### Spaces

A space is a page that other pages name in within. It hands down its
rules, watch entries and fields to every page within it.

Fields handed down as space: the nearest space's field value wins.
A page within several spaces gets fields from all of them: nearest beats
farther; among own spaces, the first listed wins.

### Joining and leaving

A page may be within several spaces. Joining and leaving are ordinary
writes to within. A write that changes within is judged by the rules
of the spaces before and after. A space that says nothing about leaving
lets its members go.

### The theatre

A vault may have a page named theatre. When it exists, every other page
is implicitly within it, after all explicit spaces. The theatre's each
rules judge every write. Its fields are context at the lowest precedence.
Its on: within and on: refusal entries hear every write and refusal.

Without a theatre page, nothing is outermost.

### Context in prompts

![[page#context]] shows what the spaces above a page say, each introduced
by NAME says:, nearest first, the nearest 5 shown and a count of the rest.
Joining a space changes the prompt; leaving takes it away.

Built: yes (context, several spaces, joining and leaving).

## Layer 4: characters (model pages, providers, budget)

### Asking a model

A watch entry with ask puts a question to a model. The provider is named
by a provider page. The answer is written to a field.

How it works:
1. Embeds in prompt are resolved (Read trailers record them).
2. If the prompt and answer are unchanged, nothing is asked (settled
   question rule).
3. The provider page is read, the model is called once.
4. The trimmed answer is written to into together with _asked.
5. The commit records the prompt, the model and the tokens.

An answer that is pages: With writes, the answer may contain pages written
like === page: name ===. Each is applied as an ordinary write by the asker
into the named space, inside limits the runtime enforces.

When an answer is refused: A rule refusal or shape refusal is asked again
once, with the reason. A second refusal writes otherwise or stops. Limit
and cycle refusals are not retried.

### Providers

A provider is a page that describes a model:

  api: anthropic
  url: https://api.anthropic.com/v1/messages
  model: claude-sonnet-5-5
  secret: anthropic

Provider shapes: openai (chat completions), anthropic (messages), command
(a named program that reads the prompt on stdin).

Detection: When no provider is named, Conky tries ANTHROPIC_API_KEY,
OPENAI_API_KEY, claude on PATH, codex on PATH, then writes a plain
sentence.

Secrets: Never stored in the vault. Named by environment variable
CONKY_SECRET_NAME or a file in the key directory.

Cache: Model answers are cached in ~/.conky/cache, keyed to provider,
the whole prompt and the event. Modes: on, off, refresh, only.

Built: yes (command and detection built; HTTP shapes tested against
stand-in servers).

### Budget

A page may carry budget: {asks: N}. Asks are counted from the history.
An ask past the budget is a limit refusal before any model is called.
Writing the budget again (even to the same value) refills it.

A space's budget is a default for each member, not a shared pool.

Built: yes (tested with stand-in models).

## Layer 5: the edge (connectors, CLI, theatre)

### Connectors

A connector is a process beside the vault that gives it eyes and hands
on an outside program. It holds no state and signs its writes with its
own key. Stop it and start another, and nothing is lost.

#### Terminal connector

Runs a program in a pseudo-terminal.

  conky connect terminal -- python trail.py

Creates two pages:
- Screen - the last 60 lines of output, field turn counts screens, field
  ended says why the run stopped. Written when quiet for settle time.
- Hands - fields keys (what to type), turn (which screen this answers),
  enter (whether to send a newline). Keys sent when hands page changes
  and turn matches the current screen.

Limitations: POSIX only, text only, polling, one program per run.

Built: yes.

#### Post connector

Sends letters between two theatres:

  conky connect post send PEER
  conky connect post publish
  conky connect post take PEER

A letter is a page written within a peer's space. The sender's outbox is
a small vault beside the main one (derived data, deletable). Publish turns
it into a Git bundle. Take verifies every commit against the peer's pinned
key and takes each letter as an ordinary write.

Only the local carrier driver (file) is built. Real carriers (Radicle
first) are planned.

Built: yes (local carrier, send, take, verify).

### Theatre

The theatre is the vault together with marionette.md, the settings true
only of this machine.

  conky theatre

Settings: name (short name), domain, keys (key directory), cache (cache
directory), provider (default), model (the model), command (command
lines), carrier (default carrier driver).

Built: yes.

### CLI

  conky init        Create an empty vault
  conky write       Write fields and body to a page
  conky ask         Ask a model and write the answer
  conky read        Print a page with embeds resolved
  conky log         Print the history, oldest first
  conky verify      Check the tree, objects, seals and history
  conky rebuild     Restore the working tree from committed state
  conky theatre     Print vault and settings
  conky model       Print which model an ask would use
  conky cache       Show or clear the cache
  conky demo        Build a small example vault and show it working
  conky assimilate  Take over a stopped vault from its folder
  conky connect     Run a connector (terminal, post)
  conky export      Show vault pages in another form (obsidian, notion)

Built: yes.

## Layer 6: cross-theatre (letters, peers, carriers)

### Letters

A letter is a page written within a peer's space by anyone in this
theatre. conky connect post send PEER carries each unsent letter into
an outbox (a small vault beside the main one, authored by post). A
rebuilt outbox never takes the same letter twice.

Who may send: The peer page's rules say who may write within it.

### Peers

A peer page stands for another theatre: key (sender's public key),
carrier (which driver), bundle (path of the bundle file).

### Carriers

An interface with two methods: publish and fetch. The local driver writes
a Git bundle file. Planned: Radicle.

### Taking letters in

Take works in order:
1. Read the peer page, ask the carrier for the bundle.
2. Clone the bundle into a temporary folder and verify it.
3. Check every commit against the one key on the peer page.
4. List kept writes, skip those already taken.
5. For each: keep fields and body, set within to the peer page, write
   as the peer, judged by the receiver's rules.

A letter is judged like any write. No encryption. No address resolution.

Built: yes (local carrier, send, take, verify against pinned key).

## How they stack

Six layers, each sitting on the one before:

  Layer 6: Cross-theatre (letters, peers, carriers)
  Layer 5: The edge (connectors, CLI, theatre)
  Layer 4: Characters (model pages, providers, budget)
  Layer 3: Spaces and context
  Layer 2: Reflexes (rules, watches, measures)
  Layer 1: Pages and history
  Layer 0: The store (Git)

The stimulus-to-action chain has four stages:

1. Stimulus - a connector writes a page, or a person types conky write
2. Notice - watch entries fire, reflexes run at no model cost
3. Think - if state cannot answer, a provider is asked (costs budget)
4. Act - the answer is written as a field or a page, or the connector
   sends keys to an outside program

And four ideas everything composes from:

- Everything is a page. Rules, watches, providers, spaces, measures -
  all are just pages with fields.
- The history is the truth. Every event, kept or refused, is a signed
  commit. Nothing is lost.
- Reflexes are free. Watches with set evaluate expressions and write.
  No model call.
- Thought costs. ask calls a model. Budgets limit it.
