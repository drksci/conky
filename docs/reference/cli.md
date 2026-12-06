---
kind: reference
title: Command line
status: current
date: 2026-11-29
source: maintainers
---

# Command line

## Overview

`conky` is one command with fourteen subcommands. Four make and change a vault (`init`, `write`, `ask`, `rebuild`), three read and check it (`read`, `log`, `verify`), three report on the machine (`theatre`, `model`, `cache`), one runs a connector (`connect`, which has `terminal` and `post` inside it), and three show or hand over a vault (`demo`, `export`, `assimilate`). This page lists every command, option, output line and exit code, read from `src/conky/cli.py`. [Getting started](../guide/start.md) walks through most of them, and [playing a program](../guide/programs.md) shows `connect terminal`.

<p align="center"><img src="../assets/figures/commands.svg" alt="The conky commands in three groups: init, write, read, log, verify and rebuild work on the vault; ask, model and cache concern thought; connect terminal, connect post send, publish, take and export reach the edge. Below them, demo, assimilate and theatre, and the global options." width="760"></p>

Schematic: every command, by what it touches.

### In one minute

```console
$ conky init stand
initialised stand
$ cd stand
$ conky write cooler cups=40 --as maya
written (commit 3f9a1c2)
$ conky read cooler
---
cups: 40
---
$ conky log
3f9a1c2 2026-11-29T04:37:05Z maya write cooler
$ conky verify
ok: 1 commits verified
```

Install with `uv tool install git+https://github.com/drksci/conky`, run once with `uvx --from git+https://github.com/drksci/conky conky ...`, or from a checkout use `uv sync` then `uv run conky ...`.

## Philosophy

The command line is the [edge](../primitives/edge.md) where a person meets the runtime, so it keeps the tenets visible. Every command that changes state is one signed write ([history is the truth](../philosophy.md#history-is-the-truth)), and a refused write is reported with its commit id and reason and still committed ([a refusal is an event](../philosophy.md#a-refusal-is-an-event)). Every error is one line on standard error that says what to do next, and nothing that can be missing blocks a command: `ask` without a model finishes with a plain sentence ([it always works](../philosophy.md#it-always-works)). The command line is also the one place the wall clock is read ([time](#time)), so rules and the library stay pure.

## Paradigms

| Paradigm | In the commands |
|---|---|
| One verb, one commit | `write` and `ask` each produce one signed commit by the actor named with `--as`, plus any reactions they set off. |
| Plain for scripts, styled for people | Output is plain text when piped. A terminal gets styled output with the same words ([colour](#colour-and-styled-output)). |
| Settings have a precedence | A flag, then an environment variable, then `marionette.md`, then a default ([theatre](#theatre)). |
| Find the vault by walking up | With no `--vault`, a command uses the nearest folder at or above where you are that is a vault. |
| Exit 1 is a refusal or a failure, 2 is a typo | See [exit codes](#exit-codes). |

## Commands

Fourteen subcommands, in the order the parser declares them.

| Command | Needs a vault | Changes the vault | One line |
|---|---|---|---|
| [`init`](#init) | no | creates it | Create an empty vault. |
| [`write`](#write) | yes | one commit | Write fields and a body to a page. |
| [`ask`](#ask) | yes | one commit, or several | Ask a model and write the answer. |
| [`theatre`](#theatre) | no | no | Print the settings this folder runs with, and why. |
| [`model`](#model) | no | no | Print which model an ask would use. |
| [`cache`](#cache) | no | no (clears the cache) | Show or clear the cache of costly answers. |
| [`read`](#read) | yes | no | Print a page with embeds resolved. |
| [`log`](#log) | yes | no | Print the history, oldest first. |
| [`verify`](#verify) | yes | no | Check the tree, objects, seals and history. |
| [`rebuild`](#rebuild) | yes | restores the tree | Discard stray edits. |
| [`connect terminal`](#connect-terminal) | yes | writes as the connector | Eyes and hands on a terminal program. |
| [`connect post`](#connect-post) | yes | writes as `post` or the peer | Letters between two theatres. |
| [`demo`](#demo) | no | makes a new vault | Build an example and narrate it. |
| [`export`](#export) | yes | no (writes a folder) | Show the vault as a folder another app opens. |
| [`assimilate`](#assimilate) | no | makes a new vault | Take over a stopped vault. |

## Global options

```text
conky [--vault DIR] [--keys DIR] [--cache-dir DIR] [--cache-mode MODE] [--color WHEN] [--version] <command> ...
```

| Option | Meaning |
|---|---|
| `--vault DIR` | The vault directory. Default: the nearest folder at or above the current one that is a vault, else the current folder. See [theatre](#theatre). |
| `--keys DIR` | The directory that holds private keys. Default: the `keys` setting of `marionette.md`, else `~/.conky/keys`. |
| `--cache-dir DIR` | The directory that holds the cache. Default: `CONKY_CACHE_DIR`, else the `cache` setting of `marionette.md`, else `~/.conky/cache`. |
| `--cache-mode MODE` | `on`, `off`, `refresh` or `only`. Default: `on`, or the value of `CONKY_CACHE`. See [the cache](providers.md#cache). |
| `--color WHEN` | `auto`, `always` or `never`. Default: `auto`. |
| `--version` | Print `conky <version>` and exit 0. The version is the one in `pyproject.toml`, read from the installed package. |

The global options go before the command. `init` takes the vault path as its own argument and ignores `--vault`. `connect terminal`, `connect post` and `assimilate` also accept `--vault` or `--keys` after their name. `conky` with no command prints the usage and exits 0. An invalid `--cache-mode` is a parse error (exit 2), and an invalid `CONKY_CACHE` is an error (exit 1) that names the four values.

```console
$ conky --cache-mode bogus cache
conky: error: argument --cache-mode: invalid choice: 'bogus' (choose from 'on', 'off', 'refresh', 'only')
$ CONKY_CACHE=bogus conky cache
error: CONKY_CACHE is 'bogus': use one of on, off, refresh, only
```

## Colour and styled output

In a terminal, output is styled with rounded boxes, small coloured badges and the symbols `✓`, `✗`, `↳`, `●` and `○`. The wording matches the plain output, with a badge in place of some labels, so colour never carries a state alone. Styled output needs a terminal with 24-bit colour.

- `--color auto` styles output only when it goes to a terminal and `NO_COLOR` is not set. This is the default.
- `--color always` styles output even when piped or redirected.
- `--color never` prints plain text.
- `NO_COLOR` set to any value turns styling off under `auto`. An explicit `--color always` overrides it.

Styled output is for people, and its layout can change between releases. Plain output is the stable form for scripts, has no escape codes and is what every other section of this page shows. Styled lines wrap to the terminal width, at most 88 columns, and plain demo output is at most 78 columns apart from paths.

```console
$ conky --color always verify | cat -v
^[[1;38;2;0;0;0;48;2;4;181;117m M-bM-^\M-^S verified ^[[0m ^[[38;2;238;238;238m2 commits^[[0m
```

## init

```text
conky init <path>
```

Creates an empty vault at `path`, making the directory if needed, with branch `main` and SSH signing configured, and prints `initialised <path>`. It makes no commit and no key. Keys are made by the first write of each actor.

```console
$ conky init stand
initialised stand
$ conky init stand
error: stand is already a vault: use it as it is, or init a different folder
```

Exit 1 if `path` is already a vault, or if Git older than 2.34 or `ssh-keygen` is missing (`error: git is older than 2.34: upgrade Git to 2.34 or newer`).

## write

```text
conky write <page> [field=value ...] [--body TEXT] --as <actor>
```

Writes fields and a body to a page as one signed commit by `actor`. `--as` is required, and the key of `actor` is made on its first write.

- Each `field=value` sets one field. The value is read as YAML, so `cups=40` is a number, `open=false` is a boolean and `'rules=["page.cups >= 0"]'` is a list. Quote values the shell would change.
- The reserved names `within`, `rules` and `watch` set the page's space, rules and watch entries. Setting one to nothing clears it. Others are `budget` and `kind` ([vault format](vault.md#reserved-keys-and-special-fields)).
- `--body` replaces the body. Without it the body stays as it is.
- Fields not named stay as they are.
- `page` and `actor` are names: 1 to 64 of lowercase letters, digits, `-` and `_`, starting with a letter or digit.

On success it prints `written (commit <id>)` with the short commit id. If a rule refuses the write it prints `refused (commit <id>): <reason>` on standard error and exits 1, and the refusal is still committed. Reactions to a write are committed too and are not printed. `conky log` shows them.

```console
$ conky write stand 'rules=[{each: "!has(page.cups) || page.cups >= 0"}]' --body "The house rule." --as maya
written (commit 560d443)
$ conky write cooler within=stand cups=-1 --as sam
refused (commit b0fe0e9): rule: !has(page.cups) || page.cups >= 0 (from stand) is false
$ echo $?
1
```

Errors, one line each beginning `error: `:

| Message | Cause |
|---|---|
| `invalid name 'Bad Name': use lowercase letters, digits, '-' and '_'` | A page or actor name outside the pattern. |
| `expected field=value, got 'badfield'` | An argument with no `=`. |
| `cannot parse value of <field>: ...` | The value is not valid YAML. |
| `the working tree has changes that were not made through conky: run conky --vault <path> rebuild to discard them` | A stray edit. No write is attempted until `rebuild`. |
| `no private key for '<actor>' in <dir>: pass --keys <directory>` | The key folder has no key for an actor that already signed in this vault. |
| `. is not a vault: create one with conky init .` | No vault at or above the folder. |

A page name can be refused as a shape: `link`, `within` and `refusal` name watch relations, so `conky write link x=1 --as maya` prints `refused (commit <id>): shape: link names a watch relation: use another page name` and exits 1. A missing `--as` is a parse error (exit 2), because `--as` is required.

## ask

```text
conky ask <page> [<into-field>] [--writes <space>] [--provider <provider page>] --prompt TEXT --as <actor>
```

Asks a model one question and writes the answer to the field `into-field` of `page`, as a signed commit by `actor`. It takes the same path as a watch entry with `ask` ([rules and reactions](rules.md#asking-a-model)). Embeds in the prompt are resolved, the provider page named by `--provider` says how to reach the model ([providers](providers.md)), and the commit records the question and the model ([vault format](vault.md#a-model-answer)). `--prompt` and `--as` are required. Without `--provider`, a model is detected from the environment and the PATH, see [`conky model`](#model).

- The skip rule does not apply. The question is asked every time. The answer is written together with the field `<into-field>_asked`, which later watch entries use to skip a question they would repeat. A plain sentence does not write it.
- With `--writes <space>` the answer may also hold pages, which `actor` writes into that space, one signed commit each, caused by the answer ([an answer that is pages](rules.md#an-answer-that-is-pages)). `<into-field>` may then be left out, and the plain text of the answer is dropped. After the line for the answer, the command prints one line for each page, `<page>: written (commit <id>)` on standard output or `<page>: refused (commit <id>): <reason>` on standard error, and exits 1 if any page was refused. The pages that were not refused are kept.
- With neither `into-field` nor `--writes` the command stops with `error: give a field to write the answer to, a space to write pages into, or both`.

On success it prints `written (commit <id>)`. If the answer breaks a rule it prints `refused (commit <id>): <reason>` on standard error and exits 1, and the refusal is committed.

A model that cannot be asked does not fail the command. A named provider that fails is recorded as a refusal whose reason starts with `model:`, then the detected models are tried, and when none answers a plain sentence is written ([when no model answers](providers.md#when-no-model-answers)). In that case the command prints the sentence on standard output, a one-line hint on standard error, and exits 0. The actor needs its key, as for `write`.

```console
$ conky ask supplier note --provider nosuch --prompt "x" --as maya
written (commit 87a6037)
No model was around to answer "x", so supplier keeps this line in note until one is.
No model answered. To give Conky one: set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, put claude or codex on the PATH, or write a provider page and name it.
$ conky ask supplier --writes stand --prompt "Add a page." --as maya
refused (commit 6193f1e): model: no model answered, so no pages were written: to give Conky one, set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, put claude or codex on the PATH, or write a provider page and name it
$ conky log | tail -3
6193f1e 2026-11-29T04:41:01Z maya refused supplier model: no model answered, so no pages were written: ...
45a37d4 2026-11-29T04:41:01Z maya refused supplier model: provider page 'nosuch' does not exist: write it with api, url, model and secret
87a6037 2026-11-29T04:41:01Z maya write supplier model none
```

> [!CAUTION]
> `ask` overwrites the field it writes. Ask into a field made for the answer, not into a field that holds something to keep.

A live model is not called in the examples above, because no model was on that machine. Where `claude` is on the PATH, or an API key is set, the same commands ask a real model and cost what a call costs.

## theatre

```text
conky theatre
```

Prints the theatre the current folder belongs to, in plain lines: its full name (`name-<short id>.domain`, where the short id is the first eight characters of the vault's first commit and is left out until the vault has one), the identity, where its vault is, the settings file if there is one, and each setting with its value and where it came from: `flag`, `environment`, `marionette.md` or `default`. A secret is never printed: for each key variable and each `CONKY_SECRET_<NAME>`, it says whether the variable is set. It needs no vault, and exits 0, or 1 when the settings file is malformed.

```console
$ conky --vault stand theatre
theatre: stand-560d4435.local
vault: stand
settings file: none, so every setting is its default (marionette.md)
identity: 560d4435
name: stand (default)
domain: local (default)
keys: ~/.conky/keys (default)
cache: /home/you/.conky/cache (default)
provider: not set, so a model is detected (default)
model: not set (default)
carrier: local (default)
outboxes: /home/you/stand.outboxes (default)
secret ANTHROPIC_API_KEY: not set
secret OPENAI_API_KEY: not set
```

A theatre is one distinct conky system, the outermost thing everything in it lives in: a vault together with `marionette.md`, the settings true only of the machine it is running on. See [topology](../guide/topology.md#a-theatre).

**Finding the vault.** Without `--vault`, a command walks up from the current folder to the nearest folder that holds a Git repository, which is how a vault is recognised, and uses it. If there is none it uses the current folder and says that it is not a vault and how to create one. `init` is unchanged.

**The settings file.** `marionette.md` at the root of the vault's folder is optional: Markdown with frontmatter, but not a page of the vault. Its frontmatter is the settings, and its body is free prose that nothing reads. It is never part of the history: `init`, and the first read of a file written by hand, add it to `.git/info/exclude`, and `verify` fails if the history holds it. A vault that is cloned or bundled arrives without it and runs on defaults. Relative paths in the file are relative to the file's folder. A file that is malformed, or names a key that is not below, stops the command with a reason that says what to write instead.

| Key | Meaning | Default |
|---|---|---|
| `name` | The theatre's short name: lowercase letters, digits, `-` and `_`. | The `name` field of the vault's page `theatre`, shown as `theatre page`, else the vault folder's name lowercased, else `theatre`. |
| `domain` | The domain of the full name. | `local` |
| `keys` | The private key directory, the same as `--keys`. | `~/.conky/keys` |
| `cache` | The cache directory, the same as `--cache-dir`. | `~/.conky/cache` |
| `provider` | The provider an ask without one uses, the same as `CONKY_PROVIDER`: `anthropic`, `openai`, `claude`, `codex` or `none`. | A model is detected. |
| `model` | The model for that provider, the same as `CONKY_MODEL`. | None. |
| `command` | A mapping of a command name to its command line, the same as `CONKY_COMMAND_<NAME>`. | None. |
| `carrier` | The carrier a peer page names none for: `local`. An unknown name is refused, and the message lists the carriers that exist. | `local` |
| `outboxes` | The folder that holds an outbox for each peer, as `<folder>/<peer>`. A folder inside the vault is refused, because an outbox is derived data. Relative to the file's folder. | `<vault folder>.outboxes`, beside the vault |

**Precedence.** A command-line flag, then an environment variable, then `marionette.md`, then the default. `name`, `domain`, `provider` and `model` have no flag. `keys` has no variable.

**No secrets.** A key whose name holds `secret`, `token`, `password` or `api_key` is refused with advice to put the value in the environment. Secrets keep coming from `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `CONKY_SECRET_<NAME>` and the key directory.

Not built: `name` and `domain` are printed, and nothing else reads them yet.

## model

```text
conky model
```

Prints which model an ask with no provider would use, and why, then the models behind it that are tried if it fails, and what happens if all of them fail. It reads only the environment and the PATH, calls nothing, needs no vault, and always exits 0. See [detection](providers.md#detection).

```console
$ conky model
no model is available, so an ask writes a plain sentence
to give Conky a model: set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, put claude or codex on the PATH, or write a provider page and name it
a provider page named by an ask is tried before all of these
this machine offers (shown as found; only some are used):
  docker is on the PATH (PATH)
  this session is hosted by Claude Code (CLAUDECODE in the environment)
```

With `claude` on the PATH the first line reads `detected:claude: claude is on the PATH, so asks run it first`, followed by `if all of these fail, an ask writes a plain sentence`.

## cache

```text
conky cache [clear]
```

Prints where the cache of costly answers is, how many entries it holds, how many bytes they take, the size bound and the mode. With `clear` it deletes every entry and prints how many. It needs no vault and exits 0. See [the cache](providers.md#cache).

```console
$ conky cache
cache: /home/you/.conky/cache
0 entries, 0 bytes, kept up to 67108864 bytes; mode on
to empty it: conky cache clear
$ conky cache clear
cleared 0 entries from /home/you/.conky/cache
```

## read

```text
conky read <page>
```

Prints the page as stored, with embeds resolved: the fields between dashes, then the body. It is an error if the page does not exist.

```console
$ conky read cooler
---
within: stand
cups: 31
---
Forty cups, made this morning.
$ conky read nothere
error: no page named 'nothere': write it with conky write nothere field=value --as <actor>, or see what exists with conky log
```

## log

```text
conky log
```

Prints the history, oldest first, one line per commit: short id, instant in UTC, actor, kind, page, then the reason for a refusal or `cause <id>` for a reaction. A model answer adds `model <provider page>`, then `read <pages>` when the prompt embedded pages. A refusal by a rule from a space adds `from <space>`. An empty vault prints nothing.

```console
$ conky log
560d443 2026-11-29T04:37:05Z maya write stand
1c3b1f0 2026-11-29T04:37:06Z maya write cooler
b0fe0e9 2026-11-29T04:37:06Z sam refused cooler rule: !has(page.cups) || page.cups >= 0 (from stand) is false from stand
1ad0c2c 2026-11-29T04:37:06Z sam write cooler
b4f9067 2026-11-29T04:37:07Z maya write supplier
039f73a 2026-11-29T04:37:08Z sam write cooler
ae360cc 2026-11-29T04:37:08Z supplier write supplier cause 039f73a
```

## verify

```text
conky verify
```

Checks the vault as described in [vault format](vault.md#what-verify-checks) and prints `ok: <n> commits verified`. On failure it prints `error: <first problem>` and exits 1.

```console
$ conky verify
ok: 7 commits verified
```

## rebuild

```text
conky rebuild
```

Restores the working tree to the committed state and prints `restored the working tree from the committed history`. It discards stray edits without asking.

```console
$ conky rebuild
restored the working tree from the committed history
```

## connect terminal

```text
conky connect terminal [--vault V] [--keys K] [--as NAME] [--screen PAGE] [--hands PAGE]
                       [--settle SECONDS] [--max-steps N] [--first-line] -- COMMAND [ARGS...]
```

Runs a [connector](connectors.md) that gives the vault eyes and hands on a terminal program: it starts `COMMAND` in a pseudo-terminal, writes what the program shows to the screen page and types what the hands page says. POSIX only.

| Option | Default | Meaning |
|---|---|---|
| `COMMAND [ARGS...]` | required | The program. Put it after `--`, so its own options are not read as conky's. |
| `--vault V`, `--keys K` | the global values | The global options of the same names, accepted before or after `connect terminal`. |
| `--as NAME` | `terminal` | The connector's actor, which signs every write. Its key is made on first use. |
| `--screen PAGE` | `screen` | The page that receives the screen. |
| `--hands PAGE` | `hands` | The page that says what to type. |
| `--settle SECONDS` | 0.3 | How long the output must stay quiet before it is written as a screen. |
| `--max-steps N` | 200 | The most screens to write. |
| `--first-line` | off | Type only the first non-empty line of the hands page's `keys`, with its newline, and leave the rest in the page. |

It prints one line for each screen written and each set of keys sent, then a line for the end of the run. The run ends when the program exits, at `--max-steps` screens, or on interrupt, and the reason is written to the field `ended` of the screen page. The exit code is 0 for each. The pages, fields and limits are in [connectors](connectors.md#the-terminal-connector).

```console
$ conky --vault fl connect terminal --first-line --max-steps 2 -- python3 games/trail.py
screen 1 written (commit d4e2dcc)
keys sent for screen 1: 2
screen 2 written (commit f393e25)
ended: stopped after 2 screens
```

Errors, each on one line beginning `error: `:

- `cannot start '<program>': <reason>: check the command and that it is on PATH`
- `conky connect terminal needs a POSIX system: run it on Linux or macOS`
- `--screen and --hands name the same page: give each its own page`
- `--settle must be 0 or more seconds and --max-steps at least 1`
- `cannot create the page '<page>': <reason>: create it first, or change the rule`

> [!IMPORTANT]
> A refused write to the hands page is recorded and the program keeps waiting. Press Ctrl+C to end the run: it writes `ended: interrupted` and exits 0.

## connect post

```text
conky connect post send PEER [--vault V] [--keys K] [--out FILE]
conky connect post publish [--vault V] [--keys K] [--out FILE]
conky connect post take PEER [--vault V] [--keys K] [--from FILE]
```

Runs the [post connector](connectors.md#the-post-connector): letters cross between two theatres in a Git bundle. The three actions are the third level of the parser. `--vault` and `--keys` are accepted on each, as well as before `connect`.

| Action | Runs in | Options | Does |
|---|---|---|---|
| `send PEER` | The sending vault | `--out FILE` | Carries the letters written within the peer page `PEER` into the outbox `<outboxes>/PEER`, then publishes it. |
| `publish` | An outbox vault, written by hand or filled by `send` | `--out FILE` | Verifies the vault, hands it to the carrier and prints where it went and the key that signs it. |
| `take PEER` | The receiving vault | `--from FILE` | Takes in the letters of the peer not yet taken, after checking every commit against the key pinned on the page `PEER`. |

- `send PEER` carries each page lying directly within the page `PEER` whose latest kept write was not made by `PEER` and has not been carried yet. They go into the outbox as writes by the actor `post`, with `Cause` naming the local commit each came from. It prints one line per letter, then the `published` line and the key line to pin. With nothing to carry it prints `nothing to send to PEER` and exits 0. It exits 1 with advice when the page `PEER` does not exist or the outboxes folder lies inside the vault. `--out FILE` is where the `local` carrier puts the bundle, by default `<outboxes>/PEER.bundle`.
- `publish` prints `published N commits to <where>`, the key of the signer and a line that says to tell the receiver the key by another route. Run in an ordinary vault it publishes that whole vault, so use it only on an outbox. Default `--out`: beside the outbox, as `<outbox folder>.bundle`.
- `take PEER` asks the carrier for the peer's bundle, clones it into a temporary folder, verifies it, checks every commit against the one key on the peer page and writes each letter not yet taken as an ordinary write by the peer, judged by the receiver's rules. `--from FILE` takes that bundle file instead of the one the peer page names (its `bundle` field).

```console
$ conky --vault alpha connect post send beta
hello (7d9357f): carried
published 1 commit to /home/you/alpha.outboxes/beta.bundle
key of post: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKmwFzJ2/8Q8g8A0gxabaTop8381GhaURMRLioDEZODj
tell the receiver this key by another route, so they can pin it on the peer page
$ conky --vault alpha connect post send beta
nothing to send to beta
$ conky --vault beta connect post take alpha --from alpha.outboxes/beta.bundle
hello (8ca327b): written (commit 7537d35)
$ conky --vault beta connect post take alpha --from alpha.outboxes/beta.bundle
nothing new from alpha
```

`take` prints one line per letter, `written` or `refused` with the reason, or `nothing new from PEER`, and exits 0. It exits 1 only when the bundle cannot be read or trusted, and then nothing is written. Errors include:

- `PEER pins no key, so nothing was taken. ...`, with the key the bundle is signed by and the `conky write` command to pin it, to be run only after the key is checked with the other party
- `commit <id> of the bundle is not signed by the key pinned on PEER ...`
- `cannot read the bundle from PEER: ...`
- `the bundle from PEER does not verify as a vault: ...`
- `no bundle to take: write bundle=PATH on the peer page, or pass --from FILE`
- `no carrier named '<name>': use one of local`
- `the outbox cannot be published: ...: write a letter first`

The post connector's full contract, including who a letter is and what a bundle reveals, is in [connectors](connectors.md#the-post-connector).

## demo

```text
conky demo [name] [--into PATH] [--list]
```

Builds a small example vault and narrates it. The examples are data files in the package: `lemonade` (the default) and `team`. Each has a title, a one-line summary and ordered steps, and each step is a narration line and one write made through the real write path, so the vault verifies.

- `name` is the example to run.
- `--list` prints the examples with their summaries and does nothing else.
- `--into PATH` is the folder to create. Default: `./conky-demo-<name>`. It is an error if the path exists.
- Private keys go in a `keys` folder beside the vault, unless the global `--keys` is given.

Each step prints its number and narration, then an indented line beginning `->`: `written: <page>`, or `refused: <page>, because <reason>`, followed by `Then <page> changed by itself` for each reaction. The output ends with what to look at next: the vault path, the Git history command, and the `read` and `verify` commands. In a terminal a box holds the title and summary, step numbers are badges, results carry `✓ written` and `✗ refused` badges, and a reaction is a line beginning `↳` ([colour](#colour-and-styled-output)).

```console
$ conky demo --list
lemonade
  A small stand with a house rule, a supplier that orders for itself, and a
  daybook that notices how long it has grown.
team
  A team space where every task needs an owner, and a board that reacts when a
  task is done.
$ conky demo lemonade --into stand-demo
A lemonade stand
A small stand with a house rule, a supplier that orders for itself, and a
daybook that notices how long it has grown.

1. Maya sets up the stand and writes down its one house rule. The cooler never
   holds less than nothing.
     -> written: stand
...
```

The whole output is in [getting started](../guide/start.md#the-one-command). Errors:

- `error: <path> already exists: choose another folder with --into PATH`
- `error: no example named '<name>': run `conky demo --list` to see the examples`

## export

```text
conky export obsidian [--out FOLDER]
conky export notion [--out FOLDER]
```

`export obsidian` writes the vault's committed pages as a folder a person can open in Obsidian: one note a page, in folders that follow spaces, two canvases (`spaces.canvas`, the overview of nested spaces with page counts, and `conky.canvas`, every page and relation), and `who.md`, a table of who signed each page's last change, generated from the history. It writes to `dist/obsidian/` in the vault, or to `--out`. `export notion` writes the notes as Markdown with their frontmatter fenced, `who.md`, and a `conky.zip` of the same tree, under `dist/notion/`, for Notion's Markdown import. The folder is derived: it is rebuilt from the vault each time, is never committed, and can be deleted.

```console
$ conky export obsidian
wrote 3 pages to /home/you/stand/dist/obsidian
$ conky export notion
wrote 3 pages to /home/you/stand/dist/notion
$ ls dist/notion
conky.zip
stand
supplier.md
who.md
```

The format has `choices=[obsidian, notion]`, so another word is a parse error (exit 2). See [connectors](connectors.md#showing-a-vault-elsewhere) for the file layout.

## assimilate

```text
conky assimilate [source] [--into PATH] [--as ACTOR] [--keys DIR] [--then PAGE FIELD=VALUE ...]
```

Takes over a stopped vault from its folder alone, checks it and carries on from where it stopped. It is the mechanical form of the [assimilation test](../ideas/assimilation-test.md). No model is involved, so it shows that state travels and resumes, and says nothing about how an agent behaves.

| Option | Default | Meaning |
|---|---|---|
| `source` | a stopped vault in the package | A vault directory, a Git bundle or a URL that `git clone` accepts. The packaged vault is the `lemonade` example stopped before the busy hour: the stand, the cooler and the supplier exist, and one write has been refused. |
| `--into PATH` | `./conky-assimilated` | The folder to create. It is an error if the path already exists. |
| `--as ACTOR` | `newcomer` | The newcomer's name. |
| `--keys DIR` | a `keys` folder beside the new vault | Where the newcomer's new key goes. Like the global `--keys`, it works before the command. |
| `--then PAGE FIELD=VALUE ...` | none | A write to make as the newcomer, with the same field syntax as [write](#write). Repeat it for several writes, which run in order. Put `source` before the first `--then`. |

It reports five numbered steps as they happen.

1. **Take the folder.** `git clone` copies the source into the new folder. Nothing else is copied: no keys and no settings.
2. **Check it** with [verify](#verify): every commit is signed by a key the vault lists, the trailers are valid and the tree is clean. It reports the number of commits, pages and spaces, and the last change.
3. **Read the room.** Each page is listed with its space, the number of rules that apply to it (its own plain rules plus the `each` rules of the spaces above) and the pages it watches. This reads the files only.
4. **Carry on.** The newcomer is a new actor with a new key in the key folder, so the original author's key is never needed. Its public key is added to `keys/allowed_signers` in the same commit as its first write. For the packaged vault the writes come from a data file beside it: a busy hour takes the cooler down to 4 cups, and the supplier must react by itself. For any other source the writes are the `--then` options. With none, the command stops after step 3 and prints the `conky write` command to continue with.
5. **Check again.** The vault is verified once more, and the commits added by the carry-on are listed, with each reaction and its cause and each refusal and its reason.

```console
$ conky assimilate stand --into clone --as newcomer --then cooler cups=12
Assimilating a stopped vault
...
4. Carry on as a newcomer: newcomer is a new actor with a new key in
   /home/you/keys. The original author's key is not needed.
        Write cups=12 to cooler.
     -> written: cooler

5. Check again: verify once more and list what the carry-on added.
     -> verified: the history is still intact
        9 commits, 3 pages, 1 space. Last change: fd3540a,
        2026-11-29T04:37:11Z, by newcomer, write cooler.
        fd3540a 2026-11-29T04:37:11Z newcomer write cooler
...
```

The full output is in [getting started](../guide/start.md#10-hand-the-folder-to-a-newcomer). A reaction is signed by the page that reacts, so it needs that page's key. When the source lists a reacting page whose key stayed with the original author, the write fails with `no private key for '<page>'`, and the fix is to give that key with `--keys`.

The output ends with a short statement of what was shown and what was not. The exit code is 1 if verification fails at step 2 or step 5, or if a write that the packaged vault expects to be kept is refused or does not draw the expected reactions. A refused `--then` write is reported with its reason and does not change the exit code. Errors, each on one line beginning `error: `:

- `<path> already exists: choose another folder with --into PATH`
- `cannot take <source>: ...: give a vault directory, a bundle file or a URL that git clone accepts`
- `a key named '<actor>' already exists in <dir>: choose another name with --as ACTOR or another folder with --keys DIR`
- `'<actor>' is already listed in the vault's keys/allowed_signers: choose a new name with --as ACTOR`
- `--then <page> has no field=value: give at least one`

`--then` with no page at all is a parse error (exit 2).

## Exit codes

| Code | Meaning |
|---|---|
| 0 | The command succeeded. Also: `ask` fell back to a plain sentence, a connector run ended for any reason, `take` found nothing new, `send` found nothing to send. |
| 1 | A write was refused, or the command failed: bad input, a missing page or vault, a missing tool, a model that could not be asked with no fallback, or a vault that does not verify. |
| 2 | The command line could not be parsed, for example a missing `--as`, an unknown choice or an unknown option. The usage message is printed. |

## Errors

Every failure prints one line on standard error beginning `error: ` and says what to do next where there is something to do. A refusal is not an error line: it prints `refused (commit <id>): <reason>`. A write is not attempted while the working tree has changes made outside conky. The common lines:

| Line | Fix |
|---|---|
| `error: <path> is not a vault: create one with conky init <path>` | Run `conky init`, or pass `--vault`. |
| `error: <path> is already a vault` | Pick another folder. |
| `error: the working tree has changes that were not made through conky: run conky --vault <path> rebuild to discard them` | Run `conky rebuild`. |
| `error: no private key for '<actor>' in <dir>: pass --keys <directory>` | Pass the folder that holds the key. |
| `error: invalid name '<name>': use lowercase letters, digits, '-' and '_'` | Rename the page or actor. |
| `error: expected field=value, got '<text>'` | Write the argument as `field=value`. |
| `error: git is not installed: install Git 2.34 or newer` | Install Git. |
| `error: ssh-keygen is not installed: install OpenSSH 8.2 or newer (openssh-client)` | Install OpenSSH. |

## Time

The command line is the only place the wall clock is read. It stamps each write with the current time in UTC, to the second, and the library takes the instant from its caller. Rules and measures never read a clock.
