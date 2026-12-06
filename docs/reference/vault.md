---
kind: reference
title: Vault format
status: current
date: 2026-11-29
source: maintainers
---

# Vault format

This page is the exact on-disk and commit format of a vault, as lookup tables, enough to read and verify one without conky. Every row was checked against `src/conky/vault.py`, `page.py` and `git.py`. The golden vault in `tests/golden/` holds the format stable.

For the reasons and a guided tour, read the layer pages: [Git](../primitives/git.md) (the store, keys, seals, verify) and [pages and history](../primitives/history.md) (the page, the write gate, events, refusals). The names are in the [vocabulary](vocabulary.md), and the generated inventory is the [architecture index](architecture.md).

| You want to know | Section |
|---|---|
| What files a vault has | [Layout](#layout) |
| What a page file may hold | [Pages](#pages) |
| What a commit looks like | [Commits](#commits) |
| Which trailers exist | [A write](#a-write), [A model answer](#a-model-answer), [A refusal](#a-refusal) |
| Every refusal kind and reason | [Refusal kinds](#refusal-kinds) |
| How actors are keyed | [Identity and signing](#identity-and-signing) |
| What `verify` checks | [What verify checks](#what-verify-checks) |
| What each wrong form gives | [What is refused and why](#what-is-refused-and-why) |

## Layout

A vault is a Git repository on the branch `main`.

```text
<vault>/                 a Git repository, branch main
  .git/                  Git's own store and the repository's configuration
  pages/<name>.md        the pages, tracked
  keys/allowed_signers   public keys, tracked, in Git's allowed-signers format
```

| Path | Tracked | Written by | Notes |
|---|---|---|---|
| `pages/<name>.md` | yes | `Vault._record`, with the page serialised | One file per page. The folder is created by the first write |
| `keys/allowed_signers` | yes | `Vault._record`, appending a line in an actor's first commit | Created by the first write |
| `.git/config` | no | `conky init` | `gpg.format=ssh`, `gpg.ssh.allowedSignersFile=keys/allowed_signers`, `commit.gpgsign=true` |
| `.git/info/exclude` | no | `conky init` | Lists `marionette.md`, the settings file of one machine |
| `marionette.md` | never | A person | Settings for one machine, kept out of the history. A vault whose history holds it fails verify |

A vault is recognised by a `.git` entry in the folder. It has no commits until the first write.

Private keys are never inside the vault. They live in a key directory ([Identity and signing](#identity-and-signing)). Derived data, such as the answer cache, also lives outside the vault.

## Pages

### Grammar

A page file is exactly this, as written by conky:

```text
---\n
<YAML mapping, block style, no wrapping>\n        (omitted when the page has no keys)
---\n
<body>                                              (a final newline is added when the body is not empty)
```

| Element | Rule |
|---|---|
| First line | `---`. A file that does not start with `---` + newline is `page does not start with frontmatter` |
| Frontmatter | A YAML mapping with text keys, or empty. Closed by a line `---` (`frontmatter is not closed` otherwise) |
| YAML booleans | Only `true` and `false` are booleans. `yes`, `no`, `on`, `off` are text |
| Body | Everything after the closing line, Markdown. May hold embeds |
| Empty page | `---\n---\n` |

### Names

| What | Rule |
|---|---|
| Page name and actor name | `^[a-z0-9][a-z0-9_-]{0,63}$` (1 to 64 characters of `a-z`, `0-9`, `-`, `_`, starting with a letter or digit) |
| Page names taken by the runtime | `within`, `link`, `refusal` (the watch relations, `conky.page.RELATIONS`): refused for shape |
| Page name with a role | `theatre`: the outermost space. It may not have `within`, and its `name` field must be a page name |
| Field names taken by the runtime | `members` and `context` (embed parts): refused for shape |
| Field name with a restricted value | `kind` (only `codec` or none) |
| Names with a meaning but allowed | `asks` (an embed part in prompts), `budget`, `shows`, `aka`, `bindings`, `within`, `rules`, `watch` |

### Reserved keys and special fields

| Key | Kind of key | Value | Defined in |
|---|---|---|---|
| `within` | reserved | `null`, a name, or a list of distinct names (the first is the home). A list of one is stored as the name | `conky.page._check_within` |
| `rules` | reserved | A list. Each entry is a condition as text, or `{each: condition}`. Words after `//` say what to do instead | `conky.page._check_rule` |
| `watch` | reserved | A list of watch entries, each with `on`, `when` and one of `set`, `ask` or `codec`, or wrapped as `{each: entry}` | `conky.page._check_watch` |
| `budget` | field | `{asks: N}`, a whole number of zero or more | `_check_budget`, `BUDGET_KEYS` |
| `shows` | field | `{most: 1..20, first: expression}` | `_check_shows`, `SHOWS_KEYS`, `MEMBERS_CAP` |
| `aka` | field | A non-empty list of phrases of at least 2 characters | `_check_aka` |
| `kind` | field | `codec` or absent | `apply` |
| `bindings` | field | A list of `{from: "/json/pointer", to: field}` maps | `_check_bindings` |

Watch-entry keys: `WATCH_KEYS = (on, when, set, ask, each, codec)`. Relations for `on`: `RELATIONS = (within, link, refusal)`. Ask keys: `ASK_KEYS = (prompt, into, provider, otherwise, writes)`. An `ask` has `prompt` and at least one of `into` and `writes`. A `codec` value is `{from, to, by}` with `from` and `to` page names and `by` optional. The meaning of each is in [rules and reactions](rules.md) and [vocabulary](vocabulary.md).

### Field values

A field value is JSON data: text, number, `true`, `false`, `null`, list or mapping. A value that is not JSON (a YAML date, for example) is an error before the gate, `values must be plain JSON data: ...`. On the command line a `field=value` is read as YAML, so quote text that YAML would read as something else.

| Write | Stored as |
|---|---|
| `cups=3` | `cups: 3` |
| `title="Fresh bread"` | `title: Fresh bread` |
| `d='"2026-11-20"'` | `d: '2026-11-20'` |
| `on=yes` | `on: yes` (text) |
| `e=` | `e: null` |
| `tags='[b, a]'` | `tags:` then `- b`, `- a` |

### Normal form

The same content always produces the same file.

| Order | What |
|---|---|
| 1 | `within`, when set |
| 2 | `rules`, when not empty |
| 3 | `watch`, when not empty. Each entry has the keys `on`, `when`, `set`, `ask`, `codec` in that order (an `each` entry wraps the same). The keys inside `set` and `ask` are sorted |
| 4 | Every other field, sorted by name. Nested mappings keep the order given |
| 5 | The body, with a newline added if it is non-empty and has none |

The YAML is dumped in block style, with no line wrapping and Unicode kept. A write that changes nothing changes no file, and a reaction that would leave a page as it is writes nothing.

### Embeds

A body may contain an embed. It is resolved when the page is read and in prompts, never when it is stored. The stored file keeps the embed text.

| Form | Becomes | Limits |
|---|---|---|
| `![[name]]` | The body of that page as stored | |
| `![[name#field]]` | The value of that field: text as it is, a boolean as `true` or `false`, any other value as compact JSON with sorted keys | A missing field gives nothing |
| `![[space#members]]` | One line for each page within the space, directly or through spaces: `name: first line of its body`, or the name alone. Sorted by name, or by the space's `shows` | At most 20 lines, or `shows.most`, then `(N more not shown)`. For the page `theatre`, every other page is a member |
| `![[page#context]]` | For each space above the page that has a body, `NAME says:` and the body, nearest first, the theatre last | At most 5 spaces, then `(N more spaces not shown)`. The theatre, when it speaks, is always shown |
| `![[page#asks]]` | In a prompt only: `N of M asks left` when the page has a budget | In `conky read` it gives nothing |

An embed in text that an embed brought in is followed to `EMBED_DEPTH` (3). An embed written in the page that is read, or in a prompt, is at depth 1. One that names a page and part already being resolved on the way down (`a` or `a#x`; another field of the same page is not a loop), or lies deeper than 3, is replaced by a stage direction from `voice.md` and is not read:

| Cause | Text shown |
|---|---|
| A loop | `*NAME is already shown above, so it is not shown again here.*` |
| Too deep | `*NAME is not shown here: embeds are followed only 3 deep.*` |

A missing page, a missing field, an empty body and a space with no members all give nothing.

A `shows.first` expression reads `page` (the member's fields), `text` (its body) and `space` (the fields of the space) and gives a number. Members are ordered by it, highest first. A member that lacks a field `first` reads is passed by; a member that has every field and still gets no number is named in a last line, `(N not ordered: first gives no number for NAME, NAME)`, with at most three names. Nothing is stored: the order is worked out when the embed is resolved.

A page with `aka` is known by its phrases. Text that uses a phrase as whole words, without regard to case, with runs of whitespace as one space and a trailing `'s` allowed, counts as linking to the page. A page does not link to itself by its phrases.

## Commits

Each event is one commit.

| Element | Value |
|---|---|
| Author and committer name | `ACTOR` |
| Author and committer email | `ACTOR@conky` |
| Author and committer date | The instant the caller supplied. The command line uses the current time in UTC, to the second |
| Signature | Git SSH signing, `gpgsig`, made with the actor's key |
| Subject | `KIND PAGE`: `write NAME` or `refused NAME` |
| Body | Optional, between the subject and the trailers. A model answer's resolved prompt |
| Trailers | The last paragraph, one `Key: value` per line, in the order given below |

The message is written verbatim (`--cleanup=verbatim`). Trailers are read back by taking the last paragraph and splitting each line at the first `: `. A key on several lines (`Read`) is joined with `, `.

```text
write note

Say hi

Kind: write
Page: note
Model: none
```

The slot of event kinds is `conky.vault.KINDS = (write, refused)`.

### A write

A write commit changes one page. Subject `write PAGE`. Trailers in order: `Kind`, `Page`, then the ones that apply, then `Cause`.

| Trailer | Value |
|---|---|
| `Kind` | `write` |
| `Page` | The page name |
| `Budget` | Only when the write sets the field `budget`: its `asks`, or `none` when it removes it. The count of asks starts again here ([a budget](rules.md#a-budget)) |
| `Cause` | The full id of the triggering commit, when the write is a reaction, an answer's page, or a retry; or the commit in another theatre's history that a letter was taken from ([connectors](connectors.md#the-post-connector)) |
| `Read` | On a write by a codec reflex whose source page differs from its target: the source page |
| `From` | On a write by a codec reflex: the name of the codec page |

### A model answer

A model answer is a write by the page that asked ([rules and reactions](rules.md#asking-a-model)). It has the trailers of a write, including `Cause` when a watch entry asked, and these, in this order:

| Trailer | Value |
|---|---|
| `Model` | The name of the provider page, `detected:KIND` for a model found from the environment, or `none` when no model answered and a plain sentence was written |
| `Model-Name` | The `model` field of that page as sent, or the command's name. Left out for `none` |
| `Effort` | The `effort` of a command or `chat` provider page, only when the page named one and, for `chat`, the model takes one |
| `Cache` | `hit` when the answer came from the cache. No tokens were spent, so `Tokens-In` and `Tokens-Out` are left out ([the cache](providers.md#cache)) |
| `Tokens-In` | Prompt tokens, only when the provider reported them |
| `Tokens-Out` | Completion tokens, only when the provider reported them |
| `Cache-Read-Tokens` | Prompt tokens read from the provider's prompt cache, only when a `chat` provider reported them |
| `Cache-Created-Tokens` | Prompt tokens written to the provider's prompt cache, only when a `chat` provider reported them |
| `Read` | A page whose fields or body were embedded in the prompt or in text it brought in, one trailer for each distinct page in order of first use, and none when no page was embedded |

The resolved prompt sits between the subject and the trailers, exactly as sent, so the question is in the history beside its answer. A retry after a refusal sends the prompt with a note of the refusal after it, and the note is in the body.

`Read` records what the page looked at. A page counts as read when an embed in the prompt, or in text an embed brought in at any depth, named it and the named field exists, or, with no field, its body is not empty, or, for `#members`, the space has members. A page cut for depth or for a loop is not read. An embed of a page's context names the spaces whose words it shows, not the page.

When an entry may write pages ([an answer that is pages](rules.md#an-answer-that-is-pages)), each page of the answer is a following write, with the trailers of any reaction: it is by the page that asked, and its `Cause` is the commit of the answer. No new trailer is added.

The answer is a field like any other. The secret used to reach the provider is never written to the vault, in a page, a trailer or a message ([providers](providers.md#secrets)).

### A refusal

A refused write is an empty commit, signed the same way. It changes no page. Subject `refused PAGE`.

| Trailer | Value |
|---|---|
| `Kind` | `refused` |
| `Page` | The page name |
| `Reason` | One line saying why: a refusal kind, a colon, the text. Runs of whitespace are collapsed |
| `Attempt` | Compact JSON of the attempted field changes, keys sorted. `{}` for an ask or a failed reaction |
| `Body-Bytes` | The length of the supplied body in bytes, only when a body was supplied |
| `From` | The space whose rule refused the write, only when the rule came from a space above the page and not from the page itself |
| `Cause` | The triggering commit, only when the refused write was a reaction, a retry, or the foreign commit of a letter |

The reason names the space, as in `(from den)`. `From` repeats it as a trailer so that refusals can be found by space without parsing the reason, and `conky log` shows it as `from <space>`. A refusal that a model's answer earned also carries the `Model`, `Model-Name`, `Read` and other trailers of the answer that was refused, and the prompt as its body.

```text
refused lemon

Kind: refused
Page: lemon
Reason: rule: Sell 5 cups at most. (from den)
Attempt: {"cups":9}
From: den
```

### Refusal kinds

The reason begins with one of six words, the constant `conky.vault.Refusal`. The texts are exact; capitals are placeholders.

| Kind | Where it comes from | Exact text |
|---|---|---|
| `cycle` | `vault.py` | `cycle: reactions nested deeper than 12` |
| `shape` | `vault.py` | `shape: NAME names a watch relation: use another page name` |
| `shape` | `page.py` | `shape: field name KEY must be non-empty text`, `shape: rules must be a list`, `shape: watch must be a list`, `shape: kind must be 'codec' or absent`, `shape: bindings must be a list of from/to maps: each has from (a JSON Pointer) and to (a field name)`, `shape: each binding must have from (a JSON Pointer) and to (a field name)`, `shape: from must be a JSON Pointer: a string starting with '/'`, `shape: to must be a non-empty field name` |
| `shape` | `rules.py` | `shape: EXPRESSION is not a valid expression`, `shape: EXPRESSION reads NAME, which is not here: the names allowed are ...`, `shape: watch on PAGE: ...` |
| `shape` | `voice.md` | `within-shape`, `within-entry`, `within-repeat`, `theatre-within`, `theatre-name`, `members-name`, `context-name`, `budget-shape`, `shows-shape`, `shows-most`, `shows-first`, `shows-scores`, `aka-shape`, `rule-shape`, `rule-words`, `watch-shape`, `each-watch-shape`, `event-field`, `model-shape`, `effort-shape`, `effort-levels`, `effort-levels-api`, `effort-not-read` |
| `shape` | `vault.py` (an answer) | `shape: page block NAME: WHY` |
| `rule` | `vault.py` | `rule: WORDS (from SPACE)`, `rule: RULE (from SPACE) is false`, `rule: RULE (from SPACE) failed to evaluate: WHY`, `rule: within chain loops back to NAME`, `rule: space NAME does not exist`, `rule: RULE (from SPACE) failed to evaluate: WHY for MEMBER, within it` |
| `watch` | `vault.py` | `watch: WHEN (on WATCHER) failed: WHY`, with `from SPACE` after the watcher for a reflex handed down |
| `model` | `vault.py` | `model: no model from PROVIDER answered: WHY`, `model: no model answered, so no pages were written: to give Conky one, set ANTHROPIC_API_KEY, set OPENAI_API_KEY with CONKY_MODEL, put claude or codex on the PATH, or write a provider page and name it` |
| `limit` | `vault.py` | `limit: page NAME is the space this write is bound to, so it cannot change it: use another page name`, `limit: page NAME is not within space SPACE: set within to it or a space inside it`, `limit: page NAME lies outside space SPACE, so this write cannot change it`, `limit: page NAME names a secret or a command, which a write bound to a space may not: leave that to the person who sets up the provider`, `limit: a watch entry of NAME writes into TARGET, outside space SPACE: name SPACE or a space inside it`, and the answer-to-the-space lines |
| `limit` | `voice.md` | `budget-spent`, `budget-bound`, `each-watch-ask`, `breach-several` |

Several of these texts are written in code and not in `voice.md`: the whole `cycle`, `rule` (the frame around the rule's own words), `watch`, `model` and part of `limit` and `shape` families. `voice.md` holds the sentences that say how to fix a page. The names in the `voice.md` rows above are the section names of `src/conky/voice.md`, where the text of each is written.

Real examples:

```text
shape: within names a watch relation: use another page name
shape: The name members is taken: it lists the pages within a space. Another name is needed.
rule: Sell 5 cups at most. (from den)
rule: page.cash >= 8 (from den) is false for kid, within it
watch: other.nope > 1 (on w) failed: other.nope does not exist here: test for it first, as has(other.nope)
cycle: reactions nested deeper than 12
limit: Page desk has made all 0 asks that the budget of desk allows, so no model was asked. Write the budget of desk again to refill it.
limit: A space cannot hand down an ask until it has a budget to share. Give den a budget, or put the ask on the page that should ask.
```

## Identity and signing

An actor is a name of lowercase letters, digits, `-` and `_`, with identity `<actor>@conky`. Its line in `keys/allowed_signers` is:

```text
<actor>@conky namespaces="git" ssh-ed25519 AAAA...
```

| Element | Value |
|---|---|
| Key type | ed25519, no passphrase, made by `ssh-keygen -q -t ed25519 -N "" -C ACTOR -f KEYDIR/ACTOR` |
| Private key | `KEYDIR/ACTOR`, mode 600, never in the vault |
| Public key | `KEYDIR/ACTOR.pub`, and the line above in `keys/allowed_signers` |
| Key directory | `--keys`, else the settings, else `~/.conky/keys` |
| When the line is added | In the actor's first commit, a write or a refusal. A page that reacts is itself an actor, with its own key and line |
| A name already listed with another key | A write is refused before it is made: `the key for 'NAME' in DIR is not the one keys/allowed_signers lists for that name, and a name cannot be taken over: pass --keys <directory> with its key` |
| A name already listed and no private key here | `no private key for 'NAME' in DIR: pass --keys <directory>` |

Signing is Git's native SSH signing. `conky init` sets these in the repository's own configuration:

| Option | Value |
|---|---|
| `gpg.format` | `ssh` |
| `gpg.ssh.allowedSignersFile` | `keys/allowed_signers`, relative to the repository root |
| `commit.gpgsign` | `true` |

The commit command is `git -c user.signingkey=KEYFILE commit -q -S --allow-empty --cleanup=verbatim -F -`, with author and committer name, email and date set from the environment. Verification passes `-c gpg.format=ssh -c gpg.ssh.allowedSignersFile=PATH` on every Git call.

Within one machine the key directory is the credential: whoever holds it can act under the names whose keys are in it. What cannot happen is a history in which a write claims a name that its signature does not carry ([decision 0053](../decisions/0053-a-rule-sees-who-acts-and-a-name-cannot-be-borrowed.md)). A vault made before this check in which two names share one key does not verify; refound it with a key per name.

## What verify checks

`verify` stops at the first problem. It checks, in this order:

| # | Check | Message |
|---|---|---|
| 1 | `marionette.md` is not tracked and is in no commit | `` marionette.md is in the history, and it holds settings for one machine: remove it with `git rm --cached marionette.md` and rewrite the history without it, then keep it out with the local exclude list `` |
| 2 | The working tree is clean | `` the working tree has changes that were not made through conky: run `conky --vault PATH rebuild` to discard them `` |
| 3 | `git fsck --strict` passes | `git -c failed: DETAIL: restore the vault from another clone` |

Then, for each commit on `main`, oldest first:

| # | Check | Message |
|---|---|---|
| 4 | A good signature from a key in `keys/allowed_signers` | `commit ID has no good signature from a key in keys/allowed_signers (status S): restore the vault from another clone` |
| 5 | A `Kind` trailer of `write` or `refused`. Other trailers are accepted and not checked | `commit ID has no valid Kind trailer: it was not made by conky` |
| 6 | A write changes only files under `pages/` and `keys/allowed_signers`. A refusal changes nothing except `keys/allowed_signers` | `commit ID (KIND) changes FILE, which a KIND must not` |
| 7 | The principal of the key that signed is `<author>@conky` | `commit ID names 'AUTHOR' but was signed as 'SIGNER': a name cannot be borrowed, so restore the vault from another clone` |
| 8 | A commit that changes `keys/allowed_signers` only appends lines for names not yet listed | `commit ID changes or removes a line of keys/allowed_signers, or lists a name twice: a name is claimed by first use and its key cannot change, so restore the vault from another clone (changing a key is not built yet)` |

The signatures are checked by `git log` over contiguous ranges of `main` at once, as many as `CONKY_VERIFY_JOBS` says (the machine's cores by default, at least 64 commits to a range), and the records are joined and checked oldest first, so the first problem named is the same as in one pass ([decision 0078](../decisions/0078-verify-checks-signatures-in-parallel.md)). A value that is not a whole number of 1 or more is refused with what to set.

`verify` does not evaluate rules. A commit made outside conky, signed by a listed key and shaped like a write, passes whatever it says. Rules are enforced when a write goes through conky. An empty vault with no commits verifies. A success prints `ok: N commits verified`.

## Rebuild

`rebuild` restores the working tree to the state of `main`. It runs `git reset -q --hard main` when there are commits, then `git clean -fdq -- pages keys`, so it discards changes to tracked files and removes untracked files under `pages/` and `keys/`. It makes no commit and prints `restored the working tree from the committed history`.

Before every write the working tree must be clean (`git status --porcelain` is empty). Otherwise the write is an error that names the command to discard the changes.

## Reading with plain Git

| You want | Command |
|---|---|
| The history | `git log` |
| The seals checked | `git -c gpg.ssh.allowedSignersFile=keys/allowed_signers log --show-signature` |
| The trailers of a commit | `git log -1 --format=%B COMMIT` |
| Who gave a line its value | `git blame pages/NAME.md` |
| Move a vault | `git clone -b main SOURCE DEST`, `git push`, `git bundle create FILE main` |
| The conky view of the history | `conky log` (oldest first, with cause, model, read and from) |

A bundle made with `main` has no `HEAD`, so clone it with `-b main`.

## Requirements and isolation

Git 2.34 or newer and `ssh-keygen` from OpenSSH 8.2 or newer, checked when a vault is opened. Every Git subprocess runs with `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1` and `GIT_TERMINAL_PROMPT=0`, so the machine's own Git settings cannot change a result and Git never waits for a prompt.

## What is refused and why

Every form a page can declare has examples of it written wrongly under `tests/invalid/`, and `tests/test_invalid.py` writes each one and asserts that it is refused with the stated kind. A file is a plan: the starting pages, the wrong write or the wrong model answer, and the kind it must be refused as. The table lists all of them. The reason text of each is the one in [Refusal kinds](#refusal-kinds).

| Example (`tests/invalid/NAME.yaml`) | The wrong form | Refused as | Because |
|---|---|---|---|
| `a-budget-of-a-fraction-of-an-ask` | write `desk` with `{"budget": {"asks": 1.5}}` | `shape` | Asks are counted whole. |
| `a-budget-of-a-negative-number-of-asks` | write `desk` with `{"budget": {"asks": -1}}` | `shape` | A page cannot be given fewer than no asks. |
| `a-budget-of-asks-that-are-text` | write `desk` with `{"budget": {"asks": "two"}}` | `shape` | Asks are a number. |
| `a-budget-of-true-asks` | write `desk` with `{"budget": {"asks": true}}` | `shape` | A truth is not a number of asks. |
| `a-budget-that-is-not-a-mapping` | write `desk` with `{"budget": 5}` | `shape` | A budget is a mapping with asks, not a number. |
| `a-budget-with-an-unknown-key` | write `desk` with `{"budget": {"asks": 2, "tokens": 9}}` | `shape` | The only key of a budget is asks: tokens and money are not metered. |
| `a-budget-with-no-asks` | write `desk` with `{"budget": {}}` | `shape` | A budget that counts nothing is not a budget. |
| `a-chat-provider-with-an-effort-of-two-words` | write `helper` with `{"effort": "very high"}` | `shape` | A chat provider's effort is one plain word, sent as it is written. |
| `a-chat-provider-with-an-empty-model` | write `helper` with `{"model": ""}` | `shape` | A chat provider reaches its model by name, family first, so an empty name names nothing. |
| `a-command-provider-with-an-effort-not-in-the-list` | write `helper` with `{"effort": "extreme"}` | `shape` | The built-in claude accepts a stated list of efforts, and extreme is not on it. |
| `a-command-provider-with-an-effort-that-is-a-number` | write `helper` with `{"effort": 3}` | `shape` | An effort is one plain word, and a number is not one. |
| `a-command-provider-with-an-empty-model` | write `helper` with `{"model": ""}` | `shape` | A provider page of api command that names a model must name it with text that is not empty. |
| `a-field-named-context` | write `den` with `{"context": "me"}` | `shape` | context is computed from the spaces above a page, so a page may not store a field of that name. |
| `a-page-named-link` | write `link` with `{"cash": 1}` | `shape` |  |
| `a-page-named-refusal` | write `refusal` with `{"cash": 1}` | `shape` |  |
| `a-page-named-within` | write `within` with `{"cash": 1}` | `shape` |  |
| `a-plain-rule-reading-an-unknown-name` | write `den` with `{"rules": ["bogus.x > 1"]}` | `shape` |  |
| `a-refusal-watch-reading-an-unknown-name` | write `den` with `{"watch": [{"on": "refusal", "when": "bogus.x > 1", "set": {"seen": "1"}}]}` | `shape` |  |
| `a-rule-mapping-with-another-key` | write `den` with `{"rules": [{"when": "page.cash > 1"}]}` | `shape` |  |
| `a-rule-reading-an-unknown-field-of-event` | write `den` with `{"rules": [{"each": "event.nope == 'alice'"}]}` | `shape` |  |
| `a-rule-that-is-only-words` | write `stall` with `{"rules": ["// Sell 50 cups at most."]}` | `shape` | The words say why; the condition still comes first. |
| `a-rule-with-a-syntax-error` | write `den` with `{"rules": ["page.cash >="]}` | `shape` |  |
| `a-rule-with-slashes-and-no-words` | write `stall` with `{"rules": ["!has(page.cups) \|\| page.cups <= 50 //"]}` | `shape` | Words follow `//`: a rule that has the slashes says what to do instead. |
| `a-space-block-with-another-field-beside-its-watch` | an answer writes page `den`: `cash: 5000 watch: - on: refusal when: "true" set: seen: event.id` | `limit` | A block for the space holds rules and watch entries and no other field. |
| `a-space-showing-by-a-field-its-space-lacks` | write `den` with `{"shows": {"first": "page.steps - space.origin"}}` | `shape` | `first` can be worked out for the members it reads. |
| `a-space-showing-by-a-syntax-error` | write `den` with `{"shows": {"first": "page.weight +"}}` | `shape` | `first` is an expression that parses. |
| `a-space-showing-by-an-unknown-name` | write `den` with `{"shows": {"first": "other.weight"}}` | `shape` | `first` reads page, space and text only. |
| `a-space-showing-by-arithmetic-no-member-can-do` | write `den` with `{"shows": {"first": "page.steps - 0.5"}}` | `shape` | `first` gives a number for the members it reads: a whole number and a fraction do not mix. |
| `a-space-showing-by-what-is-not-a-number` | write `den` with `{"shows": {"first": "page.place"}}` | `shape` | `first` gives a number, not text and not true or false. |
| `a-space-showing-more-than-the-cap` | write `den` with `{"shows": {"most": 21}}` | `shape` | `most` cannot exceed the cap on a list of members. |
| `a-space-showing-with-an-unknown-key` | write `den` with `{"shows": {"least": 3}}` | `shape` | `shows` has the keys most and first and no others. |
| `a-space-showing-zero` | write `den` with `{"shows": {"most": 0}}` | `shape` | A space shows at least one member: `most` is a whole number from 1 to the cap. |
| `a-theatre-name-that-is-not-a-page-name` | write `theatre` with `{"name": "Lemon Tree"}` | `shape` | the theatre's name travels with the vault as a page name. |
| `a-theatre-within-a-space` | write `theatre` with `{"within": "camp"}` | `shape` | the theatre is the outermost space, so the page named theatre lies within nothing. |
| `a-watch-set-reading-an-unknown-name` | write `den` with `{"watch": [{"on": "den", "when": "page.cash > 1", "set": {"seen": "bogus.x"}}]}` | `shape` |  |
| `a-watch-when-reading-an-unknown-name` | write `den` with `{"watch": [{"on": "den", "when": "bogus.x > 1", "set": {"seen": "1"}}]}` | `shape` |  |
| `a-within-list-that-makes-a-loop` | write `den` with `{"within": ["tent"]}` | `rule` | A list of spaces that leads back to the page is a loop. |
| `a-within-naming-a-space-that-does-not-exist` | write `kid` with `{"within": ["den", "nowhere"]}` | `rule` | Every space a page names must exist. |
| `a-within-naming-a-space-twice` | write `kid` with `{"within": ["den", "den"]}` | `shape` | Each space is named once in within. |
| `a-within-naming-the-page-itself` | write `kid` with `{"within": ["den", "kid"]}` | `rule` | A page cannot be within itself, even in a list. |
| `a-within-that-is-not-a-name-or-a-list` | write `kid` with `{"within": {"den": 1}}` | `shape` | within is a name or a list of names. |
| `a-within-with-an-entry-that-is-not-a-name` | write `kid` with `{"within": ["den", 5]}` | `shape` | Each entry of within is a page name. |
| `an-added-each-watch-with-ask` | an answer writes page `den`: `watch: - each: on: refusal when: "true" ask: {provider: helper, prompt: hi, ...` | `limit` | An answer may give its space handed-down reflexes, not asks. |
| `an-added-watch-reading-an-unknown-name` | an answer writes page `den`: `watch: - on: refusal when: "true" set: seen: bogus.x` | `shape` | An added watch entry is proven when written, like any other. |
| `an-added-watch-with-ask` | an answer writes page `den`: `watch: - on: refusal when: "true" ask: {provider: helper, prompt: hi, into: said}` | `limit` | An answer may give its space reflexes, not asks: nothing meters an ask yet. |
| `an-aka-that-is-not-a-list` | write `okafor` with `{"aka": "Mrs Okafor"}` | `shape` | aka is a list, not one phrase. |
| `an-aka-with-a-phrase-of-one-character` | write `okafor` with `{"aka": ["x"]}` | `shape` | A phrase is at least two characters, so one letter cannot link every page that has it. |
| `an-aka-with-a-phrase-that-is-not-text` | write `okafor` with `{"aka": ["Mrs Okafor", 7]}` | `shape` | A phrase is text. |
| `an-aka-with-an-empty-phrase` | write `okafor` with `{"aka": ["Mrs Okafor", ""]}` | `shape` | A phrase is not empty. |
| `an-aka-with-no-phrase` | write `okafor` with `{"aka": []}` | `shape` | aka holds at least one phrase. |
| `an-answer-giving-a-page-a-budget` | an answer writes page `kid`: `within: den budget: {asks: 99}` | `limit` | A budget the model could raise would be no budget: an answer cannot set one. |
| `an-each-rule-reading-an-unknown-name` | write `den` with `{"rules": [{"each": "bogus.x > 1"}]}` | `shape` |  |
| `an-each-rule-the-pages-within-break` | write `den` with `{"rules": [{"each": "page.cash >= 8"}]}` | `rule` |  |
| `an-each-rule-with-a-syntax-error` | write `den` with `{"rules": [{"each": "page.cash >="}]}` | `shape` |  |
| `an-each-rule-with-slashes-and-no-words` | write `stand` with `{"rules": [{"each": "!has(page.cups) \|\| page.cups <= 50 //   "}]}` | `shape` | Words follow `//` in an `each` rule too. |
| `an-each-watch-beside-another-key` | write `den` with `{"watch": [{"each": {"on": "bell", "when": "true", "set": {"n": "1"}}, "on": "bell"}]}` | `shape` |  |
| `an-each-watch-inside-an-each-watch` | write `den` with `{"watch": [{"each": {"each": {"on": "bell", "when": "true", "set": {"n": "1"}}}}]}` | `shape` |  |
| `an-each-watch-reading-an-unknown-name` | write `den` with `{"watch": [{"each": {"on": "bell", "when": "bogus.x > 1", "set": {"n": "1"}}}]}` | `shape` |  |
| `an-each-watch-with-ask` | write `den` {"watch": [{"each": {"on": "bell", "when": "true", "ask": {"provider": "helper", "prompt": | `limit` | A space hands down reflexes that set fields: nothing meters an ask yet. |
| `an-each-watch-wrapping-text` | write `den` with `{"watch": [{"each": "true"}]}` | `shape` |  |

## Limits of the history

History can be rewritten locally. Removing the last commit shows only against another copy, such as a remote or a clone. A vault commits locally and pushes in batches; a Git host is a backup and a way to share, not a live database. One signed commit per write limits throughput to the order of tens a second. See [decision 0002](../decisions/0002-git-is-the-store.md) and [open questions](../project/open-questions.md).

## What is not built

| Item | State |
|---|---|
| Rotating or revoking a key | Not built. A name's key cannot change ([`part.key.rotate`](architecture.md#part.key.rotate)) |
| Tables and files beside a page | Not built ([`data.table`](architecture.md#data.table), [`data.file`](architecture.md#data.file)) |
| Several pages in one commit | Not built ([`part.write.group`](architecture.md#part.write.group)) |
| A lock for several writers | Not built ([`part.write.serial`](architecture.md#part.write.serial)) |
| A Rust core | Planned ([`part.core.rust`](architecture.md#part.core.rust)) |
