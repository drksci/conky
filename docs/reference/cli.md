---
kind: reference
title: Command line
status: current
date: 2026-11-20
source: maintainers
---
> **Stack:** This document is part of the reference layer. For the big picture, start with [primitives](../primitives) or the [vocabulary](vocabulary).

See the [primitives Basement section](../primitives#basement--runtime-connectors-cli) for the CLI commands listed in context.

---


# Command line

This page specifies every `conky` command, its options, its output and its exit codes. [Getting started](../guide/getting-started.md) walks through them, except `connect`, which [playing a program](../guide/playing-a-program.md) shows. Install with `pip install -e '.[dev]'`.

```
conky [--vault DIR] [--keys DIR] [--cache-dir DIR] [--cache-mode MODE] [--color WHEN] <command> ...
```

## Global options

| Option | Meaning |
|---|---|
| `--vault DIR` | The vault directory. Default: the nearest folder at or above the current one that is a vault, else the current folder. See [theatre](#theatre). |
| `--keys DIR` | The directory that holds private keys. Default: the `keys` setting of `marionette.md`, else `~/.conky/keys`. |
| `--cache-dir DIR` | The directory that holds the cache. Default: `CONKY_CACHE_DIR`, else the `cache` setting of `marionette.md`, else `~/.conky/cache`. |
| `--cache-mode MODE` | `on`, `off`, `refresh` or `only`. Default: `on`, or `CONKY_CACHE`. See [the cache](providers.md#cache). |
| `--color WHEN` | `auto`, `always` or `never`. Default: `auto`. |

The global options go before the command. `init` takes the vault path as its own argument and ignores `--vault`.

## Colour and styled output

In a terminal, output is styled with rounded boxes, small coloured badges and the symbols `✓`, `✗`, `↳`, `●` and `○`. The wording matches the plain output, with a badge in place of some labels, so colour never carries a state alone. Styled output needs a terminal with 24-bit colour.

- `--color auto` styles output only when it goes to a terminal and `NO_COLOR` is not set. This is the default.
- `--color always` styles output even when piped or redirected.
- `--color never` prints plain text.
- `NO_COLOR` set to any value turns styling off under `auto`. An explicit `--color always` overrides it.

Styled output is for people and its layout can change between releases. Plain output is the stable form for scripts, has no escape codes and is what every other section of this page describes. Scripts should pipe the output or pass `--color never`. Styled lines wrap to the terminal width, at most 88 columns.

## Commands

### demo

```
conky demo [name] [--into PATH] [--list]
```

Builds a small example vault and narrates it. The examples are data files in the package, `lemonade` (the default) and `team`. Each has a title, a one-line summary and ordered steps, and each step is a narration line and one write made through the real write path, so the vault verifies.

- `name` is the example to run. `--list` prints the examples with their summaries and does nothing else.
- `--into PATH` is the folder to create. Default: `./conky-demo-<name>`. It is an error if the path exists.
- Private keys go in a `keys` directory beside the vault, unless the global `--keys` is given.

Each step prints its number and narration, then an indented line beginning `->`: `written: <page>`, or `refused: <page>, because <reason>`, followed by `Then <page> changed by itself` for each reaction. The output ends with what to look at next: the vault path, the Git history command, and the `read` and `verify` commands. Plain output is at most 80 columns apart from paths. In a terminal a box holds the title and summary, step numbers are badges, results carry `✓ written` and `✗ refused` badges, and a reaction is a line beginning `↳` ([colour and styled output](#colour-and-styled-output)).

Errors, each on one line beginning `error: `:

- `error: <path> already exists: choose another folder with --into PATH`
- `error: no example named '<name>': run conky demo --list to see the examples`

### assimilate

```
conky assimilate [source] [--into PATH] [--as ACTOR] [--keys DIR] [--then PAGE FIELD=VALUE ...]
```

Takes over a stopped vault from its folder alone, checks it and carries on from where it stopped. It is the mechanical form of the [assimilation test](../ideas/assimilation-test.md): no model is involved, so it shows that state travels and resumes and says nothing about how an agent behaves. In the [evaluation plan](../research/evaluation-plan.md) it is a mechanism result.

- `source` is the vault to take over: a vault directory, a Git bundle or a URL that `git clone` accepts. Without it, a small stopped vault in the package is used, so the bare command works anywhere. That vault is the `lemonade` example stopped before the busy hour: the stand, the cooler and the supplier exist, and one write has been refused.
- `--into PATH` is the folder to create. Default: `./conky-assimilated`. It is an error if the path already exists.
- `--as ACTOR` names the newcomer. Default: `newcomer`.
- `--keys DIR` is where the newcomer's new key goes. Default: a `keys` directory beside the new vault. Like the global `--keys`, it works before the command.
- `--then PAGE FIELD=VALUE ...` is a write to make as the newcomer, with the same field syntax as [write](#write). Repeat it for several writes, which run in order. Put `source` before the first `--then`.

It reports five numbered steps as they happen.

1. Take the folder. `git clone` copies the source into the new folder. Nothing else is copied: no keys and no settings.
2. Check it with [verify](#verify): every commit is signed by a key the vault lists, the trailers are valid and the tree is clean. The step reports the number of commits, pages and spaces, and the last change. A space is a page that other pages lie within.
3. Read the room. Each page is listed with its space, the number of rules that apply to it (its own plain rules plus the `each` rules of the spaces above) and the pages it watches. This reads the files only.
4. Carry on. The newcomer is a new actor with a new key in the key directory, so the original author's key is never needed. Its public key is added to `keys/allowed_signers` in the same commit as its first write. For the packaged vault the writes come from a data file beside it: a busy hour takes the cooler down to 4 cups, and the supplier must react by itself. For any other source the writes are the `--then` options. With none, the command stops after step 3 and prints the `conky write` command to continue with.
5. Check again. The vault is verified once more, and the commits added by the carry-on are listed, with each reaction and its cause and each refusal and its reason.

A reaction is signed by the page that reacts, so it needs that page's key. When the source lists a reacting page whose key stayed with the original author, the write fails with `no private key for '<page>'`, and the fix is to give that key with `--keys`.

The output ends with a short statement of what was shown and what was not. In a terminal it is styled like the demo. Plain output has no escape codes.

The exit code is 1 if verification fails at step 2 or step 5, or if a write that the packaged vault expects to be kept is refused or does not draw the expected reactions. A refused `--then` write is reported with its reason and does not change the exit code. Errors, each on one line beginning `error: `, include:

- `error: <path> already exists: choose another folder with --into PATH`
- `error: cannot take <source>: ...: give a vault directory, a bundle file or a URL that git clone accepts`
- `error: a key named '<actor>' already exists in <dir>: choose another name with --as ACTOR or another folder with --keys DIR`
- `error: '<actor>' is already listed in the vault's keys/allowed_signers: choose a new name with --as ACTOR`
- `error: --then <page> has no field=value: give at least one`

A vault that fails step 2 is reported there with the first problem verify found, and nothing is written to it.

### init

```
conky init <path>
```

Creates an empty vault at `path`, making the directory if needed, with branch `main` and signing configured, and prints `initialised <path>`. It makes no commit and no key. It is an error if `path` is already a vault.

### write

```
conky write <page> [field=value ...] [--body TEXT] --as <actor>
```

Writes fields and a body to a page as one signed commit by `actor`. `--as` is required.

- Each `field=value` sets one field. The value is read as YAML, so `stock=40` is a number, `reorder=false` is a boolean and `'rules=["page.stock >= 0"]'` is a list. Quote values the shell would change.
- The reserved names `within`, `rules` and `watch` set the page's space, rules and watch entries. Setting one to nothing clears it.
- `--body` replaces the body. Without it the body stays as it is.
- Fields not named stay as they are.

On success it prints `written (commit <id>)`, with the short commit id. If a rule refuses the write it prints `refused (commit <id>): <reason>` on standard error and exits 1, and the refusal is still committed. Reactions to a write are committed too and are not printed; see `conky log`.

### ask

```
conky ask <page> [<into-field>] [--writes <space>] [--provider <provider page>] --prompt TEXT --as <actor>
```

Asks a model one question and writes the answer to the field `into-field` of `page`, as a signed commit by `actor`. It takes the same path as a watch entry with `ask` ([rules and reactions](rules-and-reactions.md#asking-a-model)): embeds in the prompt are resolved, the provider page named by `--provider` says how to reach the model ([providers](providers.md)), and the commit records the question and the model ([vault format](vault-format.md#a-model-answer)). `--prompt` and `--as` are required. Without `--provider` a model is detected from the environment and the PATH, see [`conky model`](#model).

The skip rule does not apply: the question is asked every time. The answer is written together with the field `<into-field>_asked`, which later watch entries use to skip a question they would repeat.

With `--writes <space>` the answer may also hold pages, which `actor` writes into that space, one signed commit each, caused by the answer ([an answer that is pages](rules-and-reactions.md#an-answer-that-is-pages)). `<into-field>` may then be left out, and the plain text of the answer is dropped. After the line for the answer, the command prints one line for each page, `<page>: written (commit <id>)` on standard output or `<page>: refused (commit <id>): <reason>` on standard error, and exits 1 if any page was refused. The pages that were not refused are kept.

On success it prints `written (commit <id>)`. If the answer breaks a rule it prints `refused (commit <id>): <reason>` on standard error and exits 1, and the refusal is committed. A model that cannot be asked does not fail the command: a named provider that fails is recorded as a refusal whose reason starts with `model:`, then the detected models are tried, and when none answers a plain sentence is written. In that case the command prints the sentence on standard output, a one-line hint on standard error that lists the ways to give Conky a model, and exits 0 ([when no model answers](providers.md#when-no-model-answers)). The actor needs its key, as for `write`.

### theatre

```
conky theatre
```

Prints the theatre the current folder belongs to, in a few plain lines: its full name (`name-<short id>.domain`, where the short id is the first eight characters of the vault's first commit and is left out until the vault has one), the identity, where its vault is, the settings file if there is one, and each setting with its value and where it came from: `flag`, `environment`, `marionette.md` or `default`. A secret is never printed: for each key variable and each `CONKY_SECRET_<NAME>` it says whether the variable is set. It needs no vault and exits 0, or 1 when the settings file is malformed.

A theatre is one distinct conky system, the outermost thing everything in it lives in. It is its vault together with `marionette.md`, the settings true only of the machine it is running on. A thing has a part that says what it is, which lives in the vault and travels, and a part that says where it is running, which stays on the machine; a provider's page and its secret in the environment already work this way.

**Finding the vault.** Without `--vault`, a command walks up from the current folder to the nearest folder that holds a Git repository, which is how a vault is recognised, and uses it. If there is none it uses the current folder, and says what it said before: that it is not a vault and how to create one. `init` is unchanged.

**The settings file.** `marionette.md` at the root of the vault's folder is optional: Markdown with frontmatter, the same document form as a page, but not a page of the vault. Its frontmatter is the settings and its body is free prose that nothing reads. It is never part of the history: `init`, and the first read of a file written by hand, add it to `.git/info/exclude`, which is not committed, and `verify` fails if the history holds it, advising that it be removed. A vault that is cloned or bundled arrives without it and runs on defaults. Relative paths in the file are relative to the file's folder. A file that is malformed, or names a key that is not below, stops the command with a reason that says what to write instead.

| Key | Meaning | Default |
|---|---|---|
| `name` | The theatre's short name: lower-case letters, digits, `-` and `_`. | The `name` field of the vault's page `theatre`, shown as `theatre page`, else the vault folder's name, lower-cased, else `theatre`. |
| `domain` | The domain of the full name. | `local` |
| `keys` | The private key directory, the same as `--keys`. | `~/.conky/keys` |
| `cache` | The cache directory, the same as `--cache-dir`. | `~/.conky/cache` |
| `provider` | The provider an ask without one uses, the same as `CONKY_PROVIDER`: `anthropic`, `openai`, `claude`, `codex` or `none`. | A model is detected. |
| `model` | The model for that provider, the same as `CONKY_MODEL`. | None. |
| `command` | A mapping of a command name to its command line, the same as `CONKY_COMMAND_<NAME>`. | None. |
| `carrier` | The carrier a peer page names none for: `local`. An unknown name is refused, and the message lists the carriers that exist. | `local` |
| `outboxes` | The folder that holds an outbox for each peer, as `<folder>/<peer>`. A folder inside the vault is refused, because an outbox is derived data and stays outside the history. Relative to the file's folder. | `<vault folder>.outboxes`, beside the vault |

**Precedence.** A command-line flag, then an environment variable, then `marionette.md`, then the default. `name`, `domain`, `provider` and `model` have no flag; `keys` has no variable.

**No secrets.** A key whose name holds `secret`, `token`, `password` or `api_key` is refused with advice to put the value in the environment. Secrets keep coming from `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `CONKY_SECRET_<NAME>` and the key directory.

Not built: `name` and `domain` are printed and nothing else reads them yet.

### model

```
conky model
```

Prints which model an ask with no provider would use, and why, then the models behind it that are tried if it fails, and what happens if all of them fail. It reads only the environment and the PATH, calls nothing, needs no vault and always exits 0. See [detection](providers.md#detection).

### cache

```
conky cache [clear]
```

Prints where the cache of costly answers is, how many entries it holds, how many bytes they take, the size bound and the mode. With `clear` it deletes every entry and prints how many. It needs no vault and always exits 0. A mode that is not one of the four, in `CONKY_CACHE` or `--cache-mode`, is an error that names the four. See [the cache](providers.md#cache).

### read

```
conky read <page>
```

Prints the page as stored, with embeds resolved. It is an error if the page does not exist.

### log

```
conky log
```

Prints the history, oldest first, one line per commit: short id, instant in UTC, actor, kind, page, then the reason for a refusal or `cause <id>` for a reaction. A model answer adds `model <provider page>`, then `read <pages>` when the prompt embedded pages. A refusal by a rule from a space adds `from <space>`. An empty vault prints nothing.

### verify

```
conky verify
```

Checks the vault as described in [vault format](vault-format.md#what-verify-checks). It prints `ok: <n> commits verified` on success. On failure it prints `error: <first problem>` and exits 1.

### connect terminal

```
conky connect terminal [--vault V] [--keys K] [--as NAME] [--screen PAGE] [--hands PAGE]
                       [--settle SECONDS] [--max-steps N] [--first-line] -- COMMAND [ARGS...]
```

Runs a [connector](connectors.md) that gives the vault eyes and hands on a terminal program: it starts `COMMAND` in a pseudo-terminal, writes what the program shows to the screen page and types what the hands page says. POSIX only.

- `COMMAND [ARGS...]` is the program. Put it after `--`, so its own options are not read as conky's.
- `--vault V` and `--keys K` are the global options of the same names, and work before or after `connect terminal`.
- `--as NAME` is the connector's actor, which signs every write. Default: `terminal`. Its key is made on first use, like any actor's.
- `--screen PAGE` is the page that receives the screen. Default: `screen`.
- `--hands PAGE` is the page that says what to type. Default: `hands`.
- `--settle SECONDS` is how long the output must stay quiet before it is written as a screen. Default: 0.3.
- `--max-steps N` is the most screens to write. Default: 200.
- `--first-line` types only the first non-empty line of the hands page's `keys`, with its newline, and leaves the rest in the page. Default: off, so all the keys are typed.

It prints one line for each screen written and each set of keys sent, then a line for the end of the run. The run ends when the program exits, at `--max-steps` screens or on interrupt, and the reason is written to the field `ended` of the screen page. The exit code is 0 for each. The pages, fields and limits are in [connectors](connectors.md).

Errors, each on one line beginning `error: `, include:

- `error: cannot start '<program>': <reason>: check the command and that it is on PATH`
- `error: conky connect terminal needs a POSIX system: run it on Linux or macOS`
- `error: --screen and --hands name the same page: give each its own page`
- `error: --settle must be 0 or more seconds and --max-steps at least 1`
- `error: cannot create the page '<page>': <reason>: create it first, or change the rule`

### connect post

```
conky connect post send PEER [--vault V] [--keys K] [--out FILE]
conky connect post publish [--vault V] [--keys K] [--out FILE]
conky connect post take PEER [--vault V] [--keys K] [--from FILE]
```

Runs the [post connector](connectors.md#the-post-connector): letters cross between two theatres in a Git bundle.

- `send PEER` runs in the sending vault. It carries each page lying directly within the page `PEER` whose latest kept write was not made by `PEER` and has not been carried yet into the outbox `<outboxes>/PEER`, creating it on the first send, as a write by the actor `post` with `Cause` naming the local commit it came from. It then publishes the outbox as `publish` does and prints the key line to pin. It prints one line per letter, or `nothing to send to PEER` and exits 0, and exits 1 with advice when the page `PEER` does not exist or the outboxes folder lies inside the vault. `--out FILE` is where the `local` carrier puts the bundle. Default: `<outboxes>/PEER.bundle`.
- `publish` runs in an outbox vault written by hand, or one `send` filled. It verifies the outbox, hands it to the carrier, and prints where it went and the public key that signs it, which the receiver pins on the peer page after checking it by another route. `--out FILE` is where the `local` carrier puts the bundle. Default: beside the outbox, as `<outbox folder>.bundle`.
- `take PEER` runs in the receiving vault. `PEER` is the page that stands for the other theatre. It asks the carrier for the peer's bundle, clones it into a temporary folder, verifies it, checks every commit against the one key on the peer page and writes each letter not yet taken as an ordinary write by the peer. `--from FILE` takes that bundle file instead of the one the peer page names.

`take` prints one line per letter, `written` or `refused` with the reason, or `nothing new`, and exits 0. It exits 1 only when the bundle cannot be read or trusted, and then nothing is written. Errors include:

- `error: PEER pins no key, so nothing was taken. ...`, with the key the bundle is signed by and the `conky write` command to pin it, to be run only after the key is checked with the other party
- `error: commit <id> of the bundle is not signed by the key pinned on PEER ...`
- `error: cannot read the bundle from PEER: ...`
- `error: the bundle from PEER does not verify as a vault: ...`
- `error: no bundle to take: write bundle=PATH on the peer page, or pass --from FILE`
- `error: no carrier named '<name>': use one of local`

### export

```
conky export obsidian [--out FOLDER]
conky export notion [--out FOLDER]
```

`export obsidian` writes the vault's committed pages as a folder a person can open in Obsidian: one note a page, in folders that follow spaces, two canvases (`spaces.canvas`, the overview of nested spaces with page counts, and `conky.canvas`, every page and relation), and `who.md`, a table of who signed each page's last change, generated from the history. It writes to `dist/obsidian/` in the vault, or to `--out`. `export notion` writes the notes as Markdown with their frontmatter fenced, `who.md`, and a `conky.zip` of the same tree, under `dist/notion/`, for Notion's Markdown import. The folder is derived: it is rebuilt from the vault each time, is never committed, and can be deleted. See [connectors](connectors.md#showing-a-vault-elsewhere).

### rebuild

```
conky rebuild
```

Restores the working tree to the committed state and prints `restored the working tree from the committed history`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | The command succeeded. |
| 1 | The write was refused, or the command failed: bad input, a missing page or vault, a missing tool, or a vault that does not verify. |
| 2 | The command line itself could not be parsed, for example a missing `--as`. The usage message is printed. |

## Errors

Every failure prints one line on standard error beginning `error: `, and says what to do next where there is something to do. For example:

- `error: <path> is not a vault: create one with conky init <path>`
- `error: the working tree has changes that were not made through conky: run conky --vault <path> rebuild to discard them`
- `error: no private key for '<actor>' in <dir>: pass --keys <directory>`
- `error: invalid name '<name>': use lowercase letters, digits, '-' and '_'`
- `error: expected field=value, got '<text>'`

A write is not attempted while the working tree has changes made outside conky.

## Time

The command line is the only place the clock is read. It stamps each write with the current time in UTC, to the second, and the library takes the instant from its caller.
