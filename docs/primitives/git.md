---
kind: primitive
title: "Layer 1: Git"
status: current
date: 2026-11-29
source: maintainers
---

# Layer 1: Git

## Overview

Git is the bottom layer and the only store. A vault is a Git repository on the branch `main`. A page is a file in it, an event is a commit, and the signature on a commit is the proof of who made the change. conky keeps no log, database or index of its own: it drives `git` and `ssh-keygen` as ordinary programs.

If you have used Git, you already know most of this layer. The new part is a convention: every commit in a vault is signed by a key whose public half is listed inside the vault, so anyone with a copy can check who wrote every change, and no one needs a server to do it.

<p align="center"><img src="../assets/figures/keyring.svg" alt="Two boxes and a clone. A key directory outside every vault holds private and public keys for alice and bob. A vault holds pages, a signers file and a chain of signed commits on main. A green arrow shows a private key signing a commit, and a yellow dashed arrow shows the public key being added to the signers file in the actor's first commit. A third box says a clone or bundle carries pages, history and public keys but no private key." width="760"></p>

Schematic: private keys stay in a key directory outside the vault; the vault holds public keys and signed commits, so a clone verifies with no key at all.

```bash
conky init vault
conky --vault vault write lemon cups=3 --as alice
conky --vault vault verify
```

```text
initialised vault
written (commit 3f505aa)
ok: 2 commits verified
```

Layer 2, [pages and history](history.md), decides what goes into a commit. This layer decides how a commit is made, signed, stored, moved and checked.

## Philosophy

This layer holds two tenets of [the philosophy](../philosophy.md), and they descend from [the stack page](README.md#philosophy).

**[History is the truth](../philosophy.md#history-is-the-truth).** Anything built from scratch to be a tamper-evident log would need an event file, a hash chain, a signature format, key-file code and a replay routine, and every one of those is a private format to version and migrate. Git already has tamper-evident history, signed commits, exact restore, transport and tools on nearly every machine ([decision 0002](../decisions/0002-git-is-the-store.md)). Using it removes a whole class of code, and a vault becomes something people can inspect with the tools they already have.

**[A vault travels alone](../philosophy.md#a-vault-travels-alone).** The vault holds the public keys it needs and never a private one. Verifying is a Git operation over files that are all inside the folder.

Two more things follow from the stack's rule that each layer owns only what it can hold without the layers above:

- Nothing in this layer knows what a page, a rule or a model is. `git.py` receives paths, a subject, trailers and a signing key, and returns a commit id.
- Nothing in this layer needs the network, a clock of its own, or a running service.

## Paradigms

**A vault is a folder you can copy.** Treat `git clone`, `git push` and `git bundle` as the backup, sync and share commands of conky. They carry pages, history and public keys, and leave private keys and secrets behind.

**A name is a key.** An actor is a name, and a name is claimed by the first commit that uses it. From then on only the holder of that name's private key can write as it.

**Plain Git is the debugger.** `git log`, `git log --show-signature`, `git log --format=%B` and `git blame pages/NAME.md` all work on a vault, because it is a normal repository. The runtime adds nothing you need in order to read it.

**Verify never trusts.** `conky verify` re-checks the tree, the objects and every seal from scratch. It does not read a cache and does not call a model.

**The signers only grow.** The file of public keys is append-only by rule. Changing a key is a later step ([planned](#a-key-that-changes-hands-partkeyrotate)).

## The repository as the store

A vault is recognised by one test: the folder has a `.git` entry (`conky.git.is_repository`). `conky init PATH` creates the folder, runs `git init -q -b main`, and sets three options in the repository's own configuration so that plain `git commit` in the vault would also sign.

```bash
conky init vault
git -C vault config --local --list | grep -E "gpg|sign"
```

```text
gpg.format=ssh
gpg.ssh.allowedsignersfile=keys/allowed_signers
commit.gpgsign=true
```

`init` also adds `marionette.md` to `.git/info/exclude`, so that the settings file of one machine (see [the edge](edge.md)) cannot be committed by accident. It makes no commit. The first commit is the first write, and it also creates the actor's key.

What Git provides, and what conky would otherwise have had to build:

| A vault needs | Git provides |
|---|---|
| A chained, ordered log | Commits, each naming its parent |
| Seals | Signed commits |
| Rebuilding state | Checkout |
| Copying a vault | Clone, push, bundle |
| Changing several pages together | One commit (planned for pages: [`part.write.group`](history.md#several-pages-in-one-commit-partwritegroup)) |
| Why a field has its value | `git log` and `git blame` |
| What-if runs | Branches (planned: [`flow.write.try`](history.md#dry-run-on-a-branch-flowwritetry)) |

### Requirements and isolation

`conky` needs Git 2.34 or newer (the release that added SSH signing) and `ssh-keygen` from OpenSSH 8.2 or newer. Opening a vault checks both (`conky.git.require_tools`) and fails with one line that says what to install:

| Missing | Error |
|---|---|
| `git` | `git is not installed: install Git 2.34 or newer` |
| `ssh-keygen` | `ssh-keygen is not installed: install OpenSSH 8.2 or newer (openssh-client)` |
| Git too old | `git is older than 2.34: upgrade Git to 2.34 or newer` |
| Not a vault | `` PATH is not a vault: create one with `conky init PATH` `` |

Every Git subprocess runs with three variables set, so the machine's own configuration cannot change a result:

| Variable | Value | Effect |
|---|---|---|
| `GIT_CONFIG_GLOBAL` | `/dev/null` | The user's `~/.gitconfig` is ignored. |
| `GIT_CONFIG_NOSYSTEM` | `1` | `/etc/gitconfig` is ignored. |
| `GIT_TERMINAL_PROMPT` | `0` | Git never waits for a password. |

`conky.git.run` also passes `-c gpg.format=ssh -c gpg.ssh.allowedSignersFile=PATH` on every call, with the path resolved against the vault, so verification works even in a clone whose own configuration was never set up.

If a Git or `ssh-keygen` command exits non-zero, `conky` raises `BadInput` with the command's name and the last line of its output, for example `git -c failed: ...`: the message names the first two words of the command line, and every call carries `-c` options first.

## Signing with SSH keys

Git can sign a commit with an SSH key instead of a GPG key. Three pieces work together.

| Piece | Where | Made by |
|---|---|---|
| A private key | The key directory (`--keys`, default `~/.conky/keys`), file `NAME`, mode 600 | `ssh-keygen` on the actor's first write |
| A public key | The key directory as `NAME.pub`, and inside the vault as a line of `keys/allowed_signers` | The same command; conky copies the line |
| A signature | The `gpgsig` header of each commit | `git commit -S` with `user.signingkey` set to the private key |

The command that makes a key is exactly this (`conky.git.register`):

```bash
ssh-keygen -q -t ed25519 -N "" -C alice -f KEYDIR/alice
```

The key has no passphrase, because conky signs on behalf of a page that no person is watching. The security boundary is the key directory: whoever can read it can act as the names whose keys are in it.

A line of `keys/allowed_signers` is in Git's allowed-signers format:

```text
alice@conky namespaces="git" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKYtcbo/vAjwhhzZUybBy/0rC/05BE3itfudkv97QaXV
```

The principal is `<actor>@conky`, which is also the author and committer email of every commit by that actor. The line restricts the key to the `git` signing namespace.

### The signing key (`part.key`)

[`part.key`](../reference/architecture.md#part.key) is one actor's signing key, kept outside the vault. Code: `conky.git.register(keys_dir, signers, actor)`.

What it does, in order:

1. Looks for `KEYDIR/ACTOR`. If it exists, uses it.
2. If it does not exist and `keys/allowed_signers` already lists `ACTOR@conky`, stops with an error: the name is taken and this machine does not hold its key.
3. Otherwise creates the directory and the key with `ssh-keygen`.
4. Reads `KEYDIR/ACTOR.pub`. If the signers file lists the actor, checks the key matches the listed one. If it does not list the actor, returns the line to append.

The caller (`Vault._record`) appends the returned line to `keys/allowed_signers` and stages the file in the same commit as the first write, so the key and its first use arrive together. A refused first write registers the key too: the refusal is a signed commit, and it needs a listed key to be verified.

What can go wrong:

| Situation | Message |
|---|---|
| The vault lists `alice`, and the key directory has no `alice` | `no private key for 'alice' in KEYDIR: pass --keys <directory>` |
| The key directory has an `alice` that is not the listed key | `the key for 'alice' in KEYDIR is not the one keys/allowed_signers lists for that name, and a name cannot be taken over: pass --keys <directory> with its key` |
| The actor name is not a valid name | `invalid name 'Bob': use lowercase letters, digits, '-' and '_'` |

Real output, with a second key made for `alice` in another directory:

```text
$ conky --vault vault --keys otherkeys write den --as alice y=1
error: the key for 'alice' in otherkeys is not the one keys/allowed_signers lists for that name, and a name cannot be taken over: pass --keys <directory> with its key
```

Decision: [0053](../decisions/0053-a-rule-sees-who-acts-and-a-name-cannot-be-borrowed.md).

### The seal (`part.seal`)

[`part.seal`](../reference/architecture.md#part.seal) is the signature on an event, made with Git's SSH signing. Code: `conky.git.commit`.

It stages the paths it is given, then makes one signed commit:

```bash
git add -- pages/lemon.md
git -c user.signingkey=KEYDIR/alice commit -q -S --allow-empty --cleanup=verbatim -F -
```

with these environment variables for both author and committer: `GIT_AUTHOR_NAME` and `GIT_COMMITTER_NAME` set to the actor, the email set to `ACTOR@conky`, and the date set to the instant the caller supplied. The message is the subject, a blank line, an optional body, a blank line, then one `Key: value` line for each trailer, exactly as supplied (`--cleanup=verbatim`). The dates are the caller's, not the machine's, so a replay is reproducible. The command line reads the clock once, in `conky.cli.main`, and nowhere else does.

`--allow-empty` is what lets a refusal be a commit with no change. The full anatomy of the message is in [pages and history](history.md#an-event-is-a-commit-partevent).

```bash
git -C vault cat-file commit HEAD
```

```text
tree 539129b27bbfb94ac6a9960262d205838ed34f61
parent 1a61027b70192ba67c1a6f925b91796fc667d963
author alice <alice@conky> 1795926724 +0000
committer alice <alice@conky> 1795926724 +0000
gpgsig -----BEGIN SSH SIGNATURE-----
 U1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgpi1xuj+8CPCGHNlTJsHL/SsL/T
 ...
 -----END SSH SIGNATURE-----

refused lemon

Kind: refused
Page: lemon
Reason: rule: Sell 5 cups at most. (from den)
Attempt: {"cups":9}
From: den
```

`conky.git.trailers(message)` reads the trailers back. It takes the last paragraph of a message, splits each line at the first `: `, and joins repeated keys (such as `Read`) with `, `.

### Every change is signed (`law.event.seal`)

[`law.event.seal`](../reference/architecture.md#law.event.seal): every change is signed and says what caused it. There is no write path that skips the seal. `Vault._record` is the only function that calls `git.commit`, and it always passes a key. A commit by hand, even a signed one, would fail verify unless it is shaped like an event (see [verify](#verify-placeruntimeverify)).

Test: `tests/test_laws.py::test_write_is_a_signed_commit_with_trailers_and_dates`.

### A name is claimed by first use (`law.name.claimed`)

[`law.name.claimed`](../reference/architecture.md#law.name.claimed): a name is claimed by first use and signs only as itself. A commit is signed by the key of the name it carries, and the signers only grow.

Three rules hold it, and `verify` checks the last two:

1. A write by an actor whose listed key differs from the one in the key directory is refused before anything is committed.
2. For every commit, the principal of the key that signed it must be `<author>@conky`. A commit made as `bob` and signed with `alice`'s key fails.
3. A commit that touches `keys/allowed_signers` may only append lines for names not yet listed. Changing, reordering or removing a line, or listing a name twice, fails.

Tests: `test_a_commit_signed_by_one_name_and_made_as_another_fails_verify`, `test_the_signers_only_grow_and_a_name_is_claimed_by_first_use` (four edits: removed, changed, duplicated, reordered), `test_a_name_cannot_be_taken_over_with_another_key`.

What this gives and does not: within one machine, the key directory is the credential. What cannot happen is a history in which a write claims a name that its signature does not carry.

### Private keys beside the vault (`place.beside.key`)

[`place.beside.key`](../reference/architecture.md#place.beside.key) is where private signing keys live: the key directory, outside every vault. The default is `~/.conky/keys`. The flag `--keys` wins, then an environment variable, then the `keys` line of the settings file `marionette.md`, then the default, and `conky theatre` prints which one won and why. A test asserts that no private key material appears under the vault or in its history (`test_no_private_key_material_under_the_vault`).

## Seals and what they cover

A seal covers the whole commit: the tree, the parent, the author, the dates and the message including its trailers. Changing a trailer, a date or one byte of a page changes the commit id and breaks the signature of that commit and every later one that names it as a parent.

The seal does not cover facts outside the commit. It does not say a rule held (`verify` does not evaluate rules), and it does not say the commit is the last one: removing the newest commits shows only against another copy.

## Fsck

`conky verify` runs `git fsck --strict` after the checks that need no objects (the settings file and the working tree) and before it reads any commit. A repository with a missing, corrupt or malformed object fails there:

```text
error: git -c failed: missing blob 9bef1a0e180faa7e49a49ec593a95a6f1e4e47f2: restore the vault from another clone
```

`--strict` makes Git also reject malformed objects that it would otherwise tolerate. The remedy is always the same: a vault is its history, so a damaged copy is replaced by a good copy, not repaired.

## Clone and bundle (`flow.vault.clone`)

[`flow.vault.clone`](../reference/architecture.md#flow.vault.clone) is the flow of a vault leaving its machine. The vault moves by plain Git, and pages, history and public keys travel while private keys and secrets stay behind.

```bash
git bundle create vault.bundle main
git clone -b main vault.bundle copy
conky --vault copy --keys /nonexistent verify
```

```text
ok: 6 commits verified
```

The clone verified with a key directory that does not exist. Three details matter in practice:

- A bundle made with `main` (not `--all`) has no `HEAD`, so `git clone` needs `-b main` or it warns `remote HEAD refers to nonexistent ref`.
- A fresh clone has none of the repository's own configuration, because Git does not clone configuration. That is why `conky.git.run` passes the signing options on the command line. Plain `git log --show-signature` in the clone needs `-c gpg.ssh.allowedSignersFile=keys/allowed_signers`.
- Hooks are not cloned either, which is why a rule check in a hook would not travel. Rules are enforced by conky when a write goes through it ([decision 0002](../decisions/0002-git-is-the-store.md)).

Test: `tests/test_laws.py::test_vault_travels_alone_by_clone_and_by_bundle`.

### A vault that travels alone (`law.vault.travel`)

[`law.vault.travel`](../reference/architecture.md#law.vault.travel): a vault travels alone, verifies anywhere and holds no private key. It is the property the previous section demonstrates. Holding it takes three facts: the signers file is in the vault, private keys are outside it, and `verify` reads nothing else. The golden vault under `tests/golden/` is a bundle that every version must keep reading ([`law.vault.golden`](history.md#the-golden-vault-lawvaultgolden)).

## Verify (`place.runtime.verify`)

[`place.runtime.verify`](../reference/architecture.md#place.runtime.verify) is the check of the history, which never changes it. Code: `Vault.verify`.

<p align="center"><img src="../assets/figures/verifysteps.svg" alt="Eight boxes in two rows listing the checks of verify in order: no settings file in history, a clean working tree, git fsck strict, a good signature from a listed key, a Kind trailer, only allowed files touched, the signer is the author, and the signers only grow." width="760"></p>

Schematic: verify runs the first three checks once and the last five for each commit, oldest first, and stops at the first failure.

```bash
conky --vault vault verify
```

```text
ok: 6 commits verified
```

| # | Check | Failure message |
|---|---|---|
| 1 | `marionette.md` is not tracked and is not in any commit | `` marionette.md is in the history, and it holds settings for one machine: remove it with `git rm --cached marionette.md` and rewrite the history without it, then keep it out with the local exclude list `` |
| 2 | The working tree is clean (`git status --porcelain` is empty) | `` the working tree has changes that were not made through conky: run `conky --vault vault rebuild` to discard them `` |
| 3 | `git fsck --strict` passes | `git -c failed: ...: restore the vault from another clone` (for example `missing blob ID`) |
| 4 | Each commit has a good signature (`%G?` is `G`) | `commit deddd6a has no good signature from a key in keys/allowed_signers (status N): restore the vault from another clone` |
| 5 | Each commit has a `Kind` of `write` or `refused` | `commit abc1234 has no valid Kind trailer: it was not made by conky` |
| 6 | A write touches only `pages/` and `keys/allowed_signers`. A refusal touches only `keys/allowed_signers` | `commit abc1234 (refused) changes pages/x.md, which a refused must not` |
| 7 | The signer principal is `<author>@conky` | `commit abc1234 names 'bob' but was signed as 'alice@conky': a name cannot be borrowed, so restore the vault from another clone` |
| 8 | A commit that changes the signers file only appends new names | `commit abc1234 changes or removes a line of keys/allowed_signers, or lists a name twice: a name is claimed by first use and its key cannot change, so restore the vault from another clone (changing a key is not built yet)` |

The status letters Git reports (`%G?`) include `G` good, `N` no signature, `B` bad signature, `E` cannot be checked (no key to check against). Only `G` passes.

Two real failures:

```text
$ echo hi >> vault/pages/den.md
$ conky --vault vault verify
error: the working tree has changes that were not made through conky: run `conky --vault vault rebuild` to discard them

$ git commit --allow-empty -m sneaky      # on a clone, unsigned
$ conky --vault bad verify
error: commit deddd6a has no good signature from a key in keys/allowed_signers (status N): restore the vault from another clone
```

What verify does not do: it does not evaluate rules, read page content or call a model. A commit made outside conky, signed by a listed key and shaped like a write, passes whatever it says. An empty vault with no commits verifies. The exit code is 1 for any failure and the message begins `error: `.

### The flow of a verify (`flow.vault.verify`)

[`flow.vault.verify`](../reference/architecture.md#flow.vault.verify) is the flow as a sequence: the person runs `conky verify`; the runtime asks whether the working tree is clean, runs `git fsck --strict`, and for each commit oldest first checks the signature, the `Kind` and the files touched; the first problem is an error and exit code 1; otherwise the answer is `ok` with the number of commits. Rules are not evaluated and page content is not read. The number printed is the count of commits on `main`, whether they are writes or refusals.

Tests: `test_hand_edited_page_fails_verify_and_blocks_writes`, `test_unsigned_commit_fails_verify`, `test_commit_signed_by_an_unlisted_key_fails_verify`, `test_commit_without_a_kind_trailer_fails_verify`, `test_write_commit_touching_other_files_fails_verify`, `test_refused_commit_that_changes_a_page_fails_verify`.

## Rebuild (`place.runtime.rebuild`)

[`place.runtime.rebuild`](../reference/architecture.md#place.runtime.rebuild) restores the working tree from the history. Code: `Vault.rebuild`. The law behind it, [`law.page.commit`](history.md#pages-are-the-committed-files-lawpagecommit), belongs to layer 2.

It runs `git reset -q --hard main`, then `git clean -fdq -- pages keys`. A tracked file goes back to its committed text and an untracked file under `pages/` or `keys/` is removed. Nothing in `.git` changes, so no history is lost and no event is made.

```text
$ conky --vault vault rebuild
restored the working tree from the committed history
```

Rebuild is also how a vault is made safe to write after a crash that left a half-written file: every write first requires a clean tree, so a stray file is refused with the same message as a hand edit.

Test: `test_rebuild_discards_stray_files`.

### The flow of a rebuild (`flow.vault.rebuild`)

[`flow.vault.rebuild`](../reference/architecture.md#flow.vault.rebuild) is the flow around it: a page is edited by hand, so the tree is dirty; the next verify or write fails with an error that names the fix; the person runs `conky rebuild`; the runtime resets hard to `main` and removes untracked files under `pages/` and `keys/`; and it answers `restored the working tree from the committed history`.

## Held vaults (planned)

### A held vault (`law.vault.hold`)

[`law.vault.hold`](../reference/architecture.md#law.vault.hold) is planned: a person can hold a vault and step it. Nothing of it is built. The idea ([stepping](../ideas/stepping.md)) is that a hold is an ordinary write, a field `held` on a page named `hold`, writes still land while reactions wait, and one due reaction runs at a time.

### The hold page (`kind.hold`)

[`kind.hold`](../reference/architecture.md#kind.hold) is the planned kind of page that carries the hold: a field held on a page named `hold`, written by a person. Not built, and the runtime has no special case for a page of that name.

### Hold and step (`flow.vault.step`)

[`flow.vault.step`](../reference/architecture.md#flow.vault.step) is the planned flow: hold, step one reaction, look back by checking out an earlier commit, branch from it. Looking back and branching already work with plain Git, because a vault is a repository. What is missing is the runtime's own stepping.

## Planned and idea elements of this layer

### A key that changes hands (`part.key.rotate`)

[`part.key.rotate`](../reference/architecture.md#part.key.rotate) is an idea ([keys that change hands](../ideas/keys.md)): adding, retiring and revoking a signer as recorded events, each judged against the signers in force when it was made. Today a name's key cannot change, and verify fails a commit that edits a signers line. If a key is lost, the name is lost with it. The falsifying test is written: after a key is retired, its earlier events verify and a later event signed by it fails.

### A core in Rust (`part.core.rust`)

[`part.core.rust`](../reference/architecture.md#part.core.rust) is planned ([decision 0012](../decisions/0012-rust-core-planned.md)): a core in Rust, compiled natively and to WebAssembly, so a vault can be opened in a browser and on a machine without Git. Nothing is built. The contract is that it passes the same golden vault and the same tests as the Python reference.

### Two vaults joined (`flow.vault.link`)

[`flow.vault.link`](../reference/architecture.md#flow.vault.link) is an idea ([vault splitting](../ideas/vault-splitting.md)): when a vault grows too large or too busy, a space becomes its own vault that the parent links to. Rules and reactions across two vaults are not worked out. Today a large vault is one repository, and write throughput is limited to the order of tens of writes per second because each write is a signed commit.

### Elements of layer 2 that wait on this layer

[`part.write.group`](../reference/architecture.md#part.write.group) (several pages in one commit) and [`flow.write.try`](../reference/architecture.md#flow.write.try) (a dry run on a branch) are planned and are described in [pages and history](history.md#several-pages-in-one-commit-partwritegroup). Both would use Git features this layer already relies on: a commit of several paths (`conky.git.commit` takes a list), and a throwaway branch.

## Failure cases

| You see | Cause | What to do |
|---|---|---|
| `git is not installed` or `ssh-keygen is not installed` | A tool is missing from `PATH` | Install Git 2.34 or newer and OpenSSH 8.2 or newer |
| `... is not a vault` | The folder has no `.git` | `conky init PATH`, or pass `--vault` |
| `the working tree has changes that were not made through conky` | A page was edited by hand, or a stray file is in `pages/` | `conky rebuild` (this discards the change) |
| `no private key for 'NAME' in DIR` | The vault lists the name and this key directory lacks it | Pass `--keys` with the directory that holds it |
| `a name cannot be taken over` | The key directory holds a different key for that name | Use the right directory. Never reuse a name |
| `no good signature ... (status N)` | A commit is unsigned | Restore from another clone |
| `no good signature ... (status E)` | The signing key is not in the signers file | Restore, or find why the key was never listed |
| `names 'bob' but was signed as 'alice@conky'` | A name was borrowed | Restore from another clone |
| `changes or removes a line of keys/allowed_signers` | The signers file was edited | Restore from another clone |
| `marionette.md is in the history` | The machine settings file was committed | Remove it from history as the message says |

## Limits stated plainly

- History can be rewritten locally. Removing the newest commits is visible only against another copy, such as a remote or a clone.
- `verify` does not evaluate rules, so a rule is enforced only on writes that go through conky.
- One signed commit per write limits throughput. High-frequency data belongs beside the vault ([`data.table`](history.md#table-datatable) is planned for it).
- A key has no passphrase and no rotation yet.

## Where to go next

| You want | Read |
|---|---|
| What goes inside a commit | [Pages and history](history.md) |
| The exact commit and file format | [Vault format](../reference/vault.md) |
| The command flags | [CLI](../reference/cli.md) |
| Why Git | [Decision 0002](../decisions/0002-git-is-the-store.md) |
