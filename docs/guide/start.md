---
kind: guide
title: Getting started
status: current
date: 2026-11-29
source: maintainers
---

# Getting started

## Overview

This chapter takes you from nothing to a working vault. You run one command that plays a small story on its own, then you build the same story by hand, one command at a time: you write pages, break a rule and see it refused, let a page react to another, damage the folder and repair it, and hand the folder to a newcomer who carries on. Every command below was run for real, and the output is pasted as it came out. Commit ids, times and paths differ on every run.

<p align="center"><img src="../assets/figures/walkthrough.svg" alt="Six commands in a row, init, write stand, write cooler, a refused write of cooler by sam, read and log, and verify and rebuild, with the signed history below them: three yellow commits, one coral refusal, one green check." width="760"></p>

Schematic: the commands of this chapter above, and the commits they leave below. A refused write is recorded, so every attempt shows in the history.

## Philosophy

The chapter is built to show four of the [tenets](../philosophy.md) in the order you meet them.

- [History is the truth](../philosophy.md#history-is-the-truth): nothing you do here changes a file by hand. Every change is one signed Git commit, and the walkthrough ends by reading that history.
- [A refusal is an event](../philosophy.md#a-refusal-is-an-event): the refused write in step 4 is a commit, not an error message that vanishes.
- [Rules, not requests](../philosophy.md#rules-not-requests): the house rule is a line of text the runtime evaluates. No model is asked to behave.
- [It always works](../philosophy.md#it-always-works): `conky ask` with no model installed still finishes, and says so in the record.

Nothing in this chapter spends money or needs a network. No step calls a model, so you can run all of it on a laptop with no account anywhere.

## Paradigms

Three habits of mind carry the whole book, and each is visible in the first five minutes. The [paradigms page](../paradigms.md) lists them all.

| Habit | What you will see |
|---|---|
| Write, never edit | The only way to change a page is `conky write`. A hand edit is detected and blocks the next write until you discard it. |
| Judge, then seal | Each write is checked against the rules in force, then signed and committed. A refused write is sealed too, as an empty commit with its reason. |
| React, never poll | A page that watches another page changes itself in the same write, with no one deciding to. |

The loop under all three is the [write path](../reference/architecture.md#law.write.only): a write arrives, the rules judge it, the change is signed, and the watchers react.

## Prerequisites

| You need | Version | Check with | Why |
|---|---|---|---|
| [uv](https://docs.astral.sh/uv/) | any recent | `uv --version` | Runs conky without a manual install. |
| Git | 2.34 or newer | `git --version` | A vault is a Git repository, and 2.34 added SSH signing. |
| `ssh-keygen` from OpenSSH | 8.2 or newer | `ssh -V` | Each author signs with an SSH key. |
| A POSIX system | Linux or macOS | | Only the [terminal connector](programs.md) needs it. Everything else runs anywhere Python 3.11 does. |

The runtime checks the tools itself. If one is missing it stops with a line such as `git is older than 2.34: upgrade Git to 2.34 or newer` or `ssh-keygen is not installed: install OpenSSH 8.2 or newer (openssh-client)`.

## The one command

```bash
uvx --from git+https://github.com/drksci/conky conky demo lemonade
```

`uvx` fetches conky into a throwaway environment and runs it. The demo builds a lemonade stand in `./conky-demo-lemonade` and narrates seven writes. The output is plain text when piped, and styled when it goes to a terminal.

```text
A lemonade stand
A small stand with a house rule, a supplier that orders for itself, and a
daybook that notices how long it has grown.

1. Maya sets up the stand and writes down its one house rule. The cooler never
   holds less than nothing.
     -> written: stand

2. She fills the cooler with 40 cups. From now on it follows the house rule.
     -> written: cooler

3. The supplier is asked to keep an eye on the cooler. If it drops below 10
   cups, lemons are ordered.
     -> written: supplier

4. Sam tries to write down minus one cup. The house rule turns him away.
     -> refused: cooler, because rule: !has(page.cups) || page.cups >= 0 (from
        stand) is false

5. A busy hour takes the cooler down to 4 cups. Nobody calls the supplier, and
   the order goes in anyway.
     -> written: cooler. Then supplier changed by itself

6. Maya starts the daybook for the day. It keeps a measure of how long it has
   grown.
     -> written: daybook

7. A long entry goes into the daybook, and the daybook notices its own weight.
     -> written: daybook. Then daybook changed by itself

What to look at next
  The vault is in conky-demo-lemonade
  The history:      git -C conky-demo-lemonade log --oneline
  A page:           conky --vault conky-demo-lemonade read supplier
  The checks:       conky --vault conky-demo-lemonade verify
```

The demo puts its private keys in `./keys`, beside the vault and never inside it. `conky demo --list` names the two examples, `lemonade` and `team`. The full story is in [the lemonade example](../examples/lemonade.md).

> [!TIP]
> To type the later commands without the long prefix, install conky once: `uv tool install git+https://github.com/drksci/conky`. From a checkout of the repository, `uv sync` and then `uv run conky ...` do the same. The rest of this chapter writes plain `conky`.

## Build it by hand

The demo is a script. This section replays the same story as a person would, so you see what each command does. Open a terminal in an empty folder. The commands below run in that folder, and the output comes from running them.

### 1. Make a vault

```console
$ conky init stand
initialised stand
$ cd stand
```

A vault is an ordinary Git repository on the branch `main`, set up for SSH signing. It has no commits and no keys yet. The first `conky write` by each author makes that author's key, in `~/.conky/keys` unless you pass `--keys DIR`.

> [!NOTE]
> Run the rest of the commands inside `stand`. A conky command with no `--vault` uses the nearest folder at or above where you stand that is a vault, so you do not repeat the path.

### 2. Write a space with a rule

```console
$ conky write stand 'rules=[{each: "!has(page.cups) || page.cups >= 0"}]' --body "The house rule: the cooler never holds less than nothing." --as maya
written (commit 560d443)
```

Read it left to right. `write stand` names the page. `rules=[...]` sets a field, and the value is read as YAML. `--body` sets the text under the fields. `--as maya` says who signs it, and is required: a page is never written by nobody.

The rule is a [CEL](../decisions/0005-rules-in-cel.md) expression with the key `each`, which means it binds every page that lies within this page. Read it as: a page with no `cups` is fine, and a page with `cups` must have at least 0. The page `stand` is now a [space](../primitives/spaces.md).

> [!TIP]
> Quote any value the shell would change. The single quotes around `'rules=[...]'` stop the shell reading the brackets and the `!`.

### 3. Write a page inside it

```console
$ conky write cooler within=stand cups=40 --body "Forty cups, made this morning." --as maya
written (commit 1c3b1f0)
```

`within=stand` puts the cooler in the stand. From now on every write to `cooler` is judged by the stand's rule.

### 4. Break the rule

```console
$ conky write cooler cups=-1 --as sam
refused (commit b0fe0e9): rule: !has(page.cups) || page.cups >= 0 (from stand) is false
```

The exit code is 1, and the message goes to standard error. The page `cooler` still says 40. Yet a commit with id `b0fe0e9` exists: the refusal is an empty signed commit that records who tried, what they tried and why it failed. The reason names the rule and says which space it came from.

```console
$ conky write cooler cups=31 --as sam
written (commit 1ad0c2c)
$ conky read cooler
---
within: stand
cups: 31
---
Forty cups, made this morning.
```

`conky read` prints the page as stored: the fields between the dashes, then the body. Sam's `cups=31` changed one field and left `within` and the body as they were.

### 5. Look at the history

```console
$ conky log
560d443 2026-11-29T04:37:05Z maya write stand
1c3b1f0 2026-11-29T04:37:06Z maya write cooler
b0fe0e9 2026-11-29T04:37:06Z sam refused cooler rule: !has(page.cups) || page.cups >= 0 (from stand) is false from stand
1ad0c2c 2026-11-29T04:37:06Z sam write cooler
```

One line per commit, oldest first: short id, time in UTC, who, what kind, which page, and the reason for a refusal. The same history is in plain Git, because it is plain Git:

```console
$ git log -3 --format='%h %s%n%b'
```

Each commit message holds trailers such as `Kind: refused` and `Reason: ...`. [Commits](../reference/vault.md#commits) lists them all.

### 6. Add a page that reacts

```console
$ conky write supplier 'watch=[{on: cooler, when: "other.cups < 10", set: {order: "\"Two bags of lemons, please.\"", ordered: "true"}}]' order=none ordered=false --as maya
written (commit b4f9067)
$ conky write cooler cups=4 --as sam
written (commit 039f73a)
$ conky read supplier
---
watch:
- on: cooler
  when: other.cups < 10
  set:
    order: '"Two bags of lemons, please."'
    ordered: 'true'
order: Two bags of lemons, please.
ordered: true
---
```

The `watch` entry says: when `cooler` is written and the new `cups` is below 10, set `order` and `ordered` on itself. Nobody wrote `supplier` after step 6, yet its fields changed. The log shows who did it and why:

```console
$ conky log | tail -2
039f73a 2026-11-29T04:37:08Z sam write cooler
ae360cc 2026-11-29T04:37:08Z supplier write supplier cause 039f73a
```

The author is `supplier`, signing with its own key, and `cause 039f73a` points at the write that set it off. This is a [reflex](../primitives/reflexes.md): no model was called.

> [!NOTE]
> In a `set`, the value is an expression, not text. That is why the order sentence is wrapped in an extra layer of quotes (`"\"Two bags...\""`): the outer pair makes it a string expression. `ordered: "true"` is the expression `true`.

### 7. Check the vault

```console
$ conky verify
ok: 7 commits verified
```

`verify` checks that the tree matches the commits, that every commit is signed by the key of the name it carries, and that the trailers are well formed. See [what verify checks](../reference/vault.md#what-verify-checks).

### 8. Damage it, then repair it

Edit a page with a text editor, or here with a shell append:

```console
$ echo 'a stray note' >> pages/cooler.md
$ conky verify
error: the working tree has changes that were not made through conky: run `conky --vault /home/you/stand rebuild` to discard them
$ conky write cooler cups=3 --as sam
error: the working tree has changes that were not made through conky: run `conky --vault /home/you/stand rebuild` to discard them
$ conky rebuild
restored the working tree from the committed history
$ conky verify
ok: 7 commits verified
```

A stray edit is detected, and every write is refused until it is discarded. `rebuild` throws the edit away and restores the committed state. The history is the authority, so there is nothing to merge.

> [!WARNING]
> Never edit files under `pages/` by hand. `conky rebuild` discards the edit without asking. Anything worth keeping goes in through `conky write`.

### 9. Ask a model, or fail soft

`conky ask` puts a model's answer in a field. With no model on the machine, it still finishes:

```console
$ conky model
no model is available, so an ask writes a plain sentence
to give Conky a model: set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, put claude or codex on the PATH, or write a provider page and name it
a provider page named by an ask is tried before all of these
this machine offers (shown as found; only some are used):
  docker is on the PATH (PATH)
  this session is hosted by Claude Code (CLAUDECODE in the environment)
$ conky ask supplier order --prompt "Word the order politely." --as maya
written (commit 85a6709)
No model was around to answer "Word the order politely.", so supplier keeps this line in order until one is.
No model answered. To give Conky one: set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, put claude or codex on the PATH, or write a provider page and name it.
```

The sentence went into `order`, and the commit carries `Model: none`. This is the [fallback ladder](../reference/providers.md#when-no-model-answers) ending in the step that needs nothing. On a machine where `claude` is on the PATH, or an API key is set, the same command asks a real model, so the lines above are what you see with none. The `docker` and Claude Code lines in `conky model` depend on the machine and only list what conky noticed.

> [!CAUTION]
> `conky ask` overwrites the field it writes. The command above replaced the supplier's order sentence. Ask into a field made for the answer.

### 10. Hand the folder to a newcomer

```console
$ conky assimilate stand --into clone --as newcomer --then cooler cups=12
Assimilating a stopped vault
A stopped vault is taken over from its folder alone: check it, read it and
carry on from where it stopped. No model is involved.

1. Take the folder: clone stand into clone. Nothing else is copied: no keys
   and no settings.
     -> taken: the vault is in clone

2. Check it: signed commits, valid trailers and a clean tree.
     -> verified: every commit is signed by a key the vault lists
        8 commits, 3 pages, 1 space. Last change: 85a6709,
        2026-11-29T04:37:11Z, by maya, write supplier.

3. Read the room: space, rules and watches of each page, from the files only.
        cooler: in stand; 1 rule (0 own, 1 inherited); watches nothing
        stand: not in a space; 0 rules (0 own, 0 inherited); watches nothing
        supplier: not in a space; 0 rules (0 own, 0 inherited); watches cooler

4. Carry on as a newcomer: newcomer is a new actor with a new key in
   /home/you/keys. The original author's key is not needed.
        Write cups=12 to cooler.
     -> written: cooler

5. Check again: verify once more and list what the carry-on added.
     -> verified: the history is still intact
        9 commits, 3 pages, 1 space. Last change: fd3540a,
        2026-11-29T04:37:11Z, by newcomer, write cooler.
        fd3540a 2026-11-29T04:37:11Z newcomer write cooler

What this shows
  Shown: the folder alone was enough to check the history and to continue it.
  The newcomer's key was created here and listed in its first commit.
  Not shown: no model was involved, so this says nothing about how an agent
  behaves. It shows that the state travels and resumes.
```

The source can be a folder, a Git bundle or a URL `git clone` accepts. With no source at all, `conky assimilate` takes over a small stopped lemonade stand that ships inside the package, so the bare command works anywhere. A vault travels alone: it carries its history and its public keys, never a private key.

> [!WARNING]
> `--as newcomer` makes a key named `newcomer` in the key folder. Run the command twice with the same name and the second run stops with `error: a key named 'newcomer' already exists in ...: choose another name with --as ACTOR or another folder with --keys DIR`. Pick a new name each time, or a new `--keys` folder.

## What you have now

| Thing | Where | Made by |
|---|---|---|
| The vault, with 7 commits and 3 pages | `stand/` | `conky init` and `conky write` |
| A key for each author | `~/.conky/keys/maya`, `sam`, `supplier` and `.pub` twins | the first write by each |
| The clone, with its own history | `clone/` | `conky assimilate` |
| The newcomer's key | `./keys/newcomer` | `conky assimilate` |

## Where to go next

- The ideas in plain words, with a picture each: [a tour in plain words](tour.md).
- Make a program the vault can see and press keys on: [playing a program](programs.md).
- How vaults, theatres and connectors fit together on real machines: [topology](topology.md).
- Every command and flag: the [command line reference](../reference/cli.md).
- The finished stories, with their history: [lemonade](../examples/lemonade.md) and the other [examples](../examples/README.md).
- The stack that makes the write path possible, from Git up: [the primitives](../primitives/README.md).
