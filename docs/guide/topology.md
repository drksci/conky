---
kind: guide
title: Topology
status: current
date: 2026-11-29
source: maintainers
---

# Topology

## Overview

This page says where things live when conky runs on a real machine, and which of them travel. Four words carry it. A **vault** is the Git folder of pages, and it is the whole truth. A **space** is a page that other pages belong to, and it exists inside a vault. A **theatre** is one running system: a vault together with the settings that are true only of the machine it runs on. A **connector** is a process beside a vault that reaches the outside world and writes as its own actor.

<p align="center"><img src="../assets/figures/theatres.svg" alt="Two theatres, alpha and beta. Each holds a vault with pages, public keys, a space with rules and a peer page, and beside the vault a settings file, a private key folder and a cache. Under each vault sit a connector and a provider. A sealed outbox bundle runs from alpha to beta." width="760"></p>

Schematic: inside each theatre the green frame is what travels. Everything outside it stays on the machine. The bundle is the only thing that crosses.

## Philosophy

The arrangement comes from two tenets. [A vault travels alone](../philosophy.md#a-vault-travels-alone) says that a vault, cloned or bundled anywhere, verifies and holds no private key, so everything that is not the truth is kept outside it. The [edge layer](../primitives/edge.md) says that the outside arrives as pages, written by connectors that hold no state ([decision 0021](../decisions/0021-the-outside-arrives-as-pages.md)). The result is a clean split: what is in the history is shared and checkable, and what is on the machine is private and disposable.

## Paradigms

| Mental model | Meaning here |
|---|---|
| Inside the history, or beside it | Anything that must be believed is a signed commit. Anything built to be faster or nicer is derived data beside the vault: safe to delete, rebuilt from the vault alone. |
| A part that says what it is, and a part that says where it runs | A provider page says which model, and lives in the vault. The secret and the machine's command live on the machine. |
| Reach flows down, letters flow across | Spaces hand rules, context and reactions down inside one vault. Between two theatres only letters cross, and the receiver judges each by its own rules. |

## What is in the history, and what is not

| Thing | Lives in | Travels with the vault | Edited by |
|---|---|---|---|
| Pages and their history | `pages/` and Git objects in the vault | Yes | `conky write`, never by hand |
| Public keys of every author | `keys/allowed_signers` in the vault | Yes | The first write of each author |
| Private keys | `~/.conky/keys`, or `--keys DIR`, or `keys:` in `marionette.md` | No, never | `conky` makes a key on an author's first write |
| Settings of this machine | `marionette.md` beside the vault, excluded from Git | No | A person |
| The cache of costly answers | `~/.conky/cache` | No | The runtime |
| Outboxes for peers | `<vault>.outboxes/` beside the vault | No, it is derived | `conky connect post send` |
| Exports for other apps | `dist/obsidian/`, `dist/notion/`, excluded from Git | No | `conky export` |
| Secrets | The environment, such as `ANTHROPIC_API_KEY` | No | A person |

> [!IMPORTANT]
> A vault that is cloned or bundled arrives without `marionette.md`, keys, cache and secrets, and runs on defaults. That is by design: the vault is complete, and the machine is not part of it.

## A vault

A vault is a Git repository on `main`. Each page is `pages/<name>.md`, and `keys/allowed_signers` lists the public key of every author. `conky init DIR` makes it, and any command inside the folder finds it by walking upward to the nearest Git repository, so you rarely repeat `--vault`. See [the vault format](../reference/vault.md).

## Spaces inside a vault

A space is just a page. Pages name their space with `within`, and a space may be within another space, to any depth. The outermost space is the page named `theatre`. When a vault has that page, every other page lies within it, and its rules and words reach all of them last, after the nearer spaces.

A space hands things down to its members: rules (`each`), context (its words, shown to members that ask), reactions (`watch` entries written `each`), and asks, which are handed down only when the space has a budget ([decision 0070](../decisions/0070-a-space-with-a-budget-hands-asks-down.md)). The nearest space wins a disagreement. A page can lie within several spaces, and every one of them binds it.

<p align="center"><img src="../assets/figures/spaces.svg" alt="Nested spaces, from the theatre down through camp and den to member pages, handing down rules, context, reactions and asks." width="760"></p>

Schematic: a space is a role inside a vault. Nothing about a space is stored outside the pages.

In practice, spaces are where you put limits. A house rule is an `each` rule on a space. A budget is a field on a space. A shared voice is the space's body. Read more in [spaces](../primitives/spaces.md).

## A theatre

A theatre is the outermost thing a conky system lives in: one vault together with `marionette.md`, the settings that are true only of the machine it runs on. The file is optional Markdown with frontmatter, at the root of the vault's folder. It is added to `.git/info/exclude` and never committed, and `verify` fails if the history ever holds it.

```markdown
---
name: kitchen
domain: example.org
keys: ../keys-kitchen
provider: none
---
Settings true only of this machine. Nothing reads this text.
```

```console
$ conky --vault house theatre
theatre: kitchen.example.org
vault: house
settings file: house/marionette.md
identity: appears with the first write
name: kitchen (marionette.md)
domain: example.org (marionette.md)
keys: /home/you/house/../keys-kitchen (marionette.md)
cache: /home/you/.conky/cache (default)
provider: none (marionette.md)
model: not set (default)
carrier: local (default)
outboxes: /home/you/house.outboxes (default)
secret ANTHROPIC_API_KEY: not set
secret OPENAI_API_KEY: not set
```

Each line says which source a value came from: `flag`, `environment`, `marionette.md` or `default`. The precedence is that order. After the first write the theatre also has a full name, `<name>-<short id>.<domain>`, where the short id is the first eight characters of the vault's first commit. A secret is never printed, only whether its variable is set. A settings key whose name holds `secret`, `token`, `password` or `api_key` is refused.

> [!NOTE]
> The `name` and `domain` are printed, and the post connector uses the name of a peer page, but nothing else reads them yet. They are a place for the identity of a theatre, not a network address.

## Connectors

A connector runs beside the vault, as its own process. It holds no state, signs with its own key, and obeys every rule. Stop it, and start another, and nothing is lost, because what it did is in the history. Two are built.

| Connector | Reaches | Writes as | Learn it |
|---|---|---|---|
| Terminal | A program in a pseudo-terminal | `terminal`: the `screen` page; the `hands` page is written by whoever plays | [Playing a program](programs.md) |
| Post | Another theatre, through a Git bundle | `post` for the outbox; the peer's name on arrival | [Connectors](../reference/connectors.md#the-post-connector) |

A third thing sits at the edge without being a connector: `conky export` writes a folder another program can open, from the committed pages. It is derived data, rebuilt each time.

## Two theatres

Two theatres meet through letters. A letter is a page written within a **peer page**, which is a page in your vault named for the other theatre. Run these first on the sender's side and then on the receiver's side, with two vaults, `alpha` and `beta`, in one folder:

```console
$ conky --vault alpha write beta --body "The other theatre. Letters for it wait within this page." --as ann
written (commit d1efe90)
$ conky --vault alpha write hello within=beta text="Greetings from alpha." --as ann
written (commit 7d9357f)
$ conky --vault alpha connect post send beta
hello (7d9357f): carried
published 1 commit to /home/you/alpha.outboxes/beta.bundle
key of post: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKmwFzJ2/8Q8g8A0gxabaTop8381GhaURMRLioDEZODj
tell the receiver this key by another route, so they can pin it on the peer page
```

The sender wrote a page within `beta`, which is the peer page and so the space that theatre's letters land in. `send` carried it into an outbox, a small vault of its own beside `alpha`, and published the outbox as a Git bundle. The receiver pins the sender's key after checking it by another route, then takes the letters in:

```console
$ conky --vault beta connect post take alpha --from alpha.outboxes/beta.bundle
error: alpha pins no key, so nothing was taken. The bundle is signed by post: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKmwFzJ2/8Q8g8A0gxabaTop8381GhaURMRLioDEZODj. Check that key with the other party by another route, and only then run: conky write alpha key='ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKmwFzJ2/8Q8g8A0gxabaTop8381GhaURMRLioDEZODj' --as YOU
$ conky --vault beta write alpha 'key=ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKmwFzJ2/8Q8g8A0gxabaTop8381GhaURMRLioDEZODj' --as bob
written (commit 8ab4a6d)
$ conky --vault beta connect post take alpha --from alpha.outboxes/beta.bundle
hello (8ca327b): written (commit 7537d35)
$ conky --vault beta connect post take alpha --from alpha.outboxes/beta.bundle
nothing new from alpha
$ conky --vault beta read hello
---
within: alpha
text: Greetings from alpha.
---
```

Take is safe to repeat. The letter arrived as an ordinary write by `alpha` into the page `alpha`, judged by beta's own rules, with `Cause` naming the commit it came from in alpha. Rules do not cross: only fields and the body do.

> [!WARNING]
> A bundle is not encrypted. Whoever can fetch it can read every page, every version, every refusal and the public keys in that outbox. Use one outbox for each recipient when letters must stay apart.

Only the `local` carrier exists: it writes the bundle to a path, so a shared folder, a mail attachment or a removable drive carries the letter. Announcing and finding peers are not built.

## Layouts in practice

| Layout | Shape | Good for |
|---|---|---|
| One vault, one machine | `conky init`, keys in `~/.conky/keys`, no `marionette.md` | Learning, a single character, a script. |
| A vault with a program | One vault, a terminal connector writing `screen`, a page or a person writing `hands` | Playing a game or a wizard, with every key in the history. |
| A vault handed over | `conky assimilate FOLDER` on another machine, with a new author and key | Resuming a stopped vault with no access to the original author's key. |
| Two theatres | Two vaults, a peer page in each, `connect post` between them | Keeping each side's rules while sharing selected pages. |

In every layout, the vault can be copied, bundled or cloned with the tools already installed, and checked with `conky verify` on the other side.

## Where to go next

- The same ideas in plain words: [a tour](tour.md).
- The layers from Git to the edge, one page each: [the stack](../primitives/README.md).
- The complete inventory behind every figure: the [architecture index](../reference/architecture.md).
