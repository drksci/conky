---
kind: reference
title: Python API
status: current
date: 2026-12-06
source: maintainers
---

# Python API

Conky is a library first and a command line second: `conky.cli` is a thin caller of the names below. Everything here is read from `src/conky/__init__.py` and `src/conky/vault.py`. The package ships `py.typed`, so a type checker reads its annotations. The installed version is `conky.__version__`, the same text as `conky --version`.

```python
from conky import Vault

vault = Vault.init("stand")  # an empty vault, on branch main
result = vault.write("cooler", {"cups": 40}, actor="maya", at="2026-12-06T09:00:00Z")
print(result.ok, result.id)  # True, the commit id
print(vault.read("cooler").fields["cups"])  # 40
vault.verify()  # raises VerifyFailed on the first problem
```

## What a program may import

| Name | What it is |
|---|---|
| `conky.Vault` | A Git repository of pages. Every call below is a method of it. |
| `conky.Page` | One page: `within`, `rules`, `watch`, `fields` and `body`. A value that is never changed in place. |
| `conky.Result` | The outcome of a write or an ask: `ok`, `id`, `reason`, `plain`, `pages`. |
| `conky.BadInput` | Raised for input conky cannot act on. The message says what to do next. |
| `conky.VerifyFailed` | Raised by `verify`, naming the first problem. |
| `conky.__version__` | The installed version, as text. |

## Vault

| Call | What it does |
|---|---|
| `conky.Vault.init(path, keys_dir=None, cache=None)` | Create an empty vault at `path` and return it. Raises `BadInput` if the folder already is one. |
| `conky.Vault(path, keys_dir=None, cache=None)` | Open an existing vault. `keys_dir` holds the private keys (default `~/.conky/keys`) and is made absolute once. Raises `BadInput` for a folder that is not a vault, or when Git or `ssh-keygen` is missing. |
| `conky.Vault.write(page, set, body=None, *, actor, at, cause=None, bound=None)` | Judge a change against the rules in force, then seal it as a commit. A refusal is also sealed, as an empty commit, and comes back as `Result(ok=False)` with its reason. |
| `conky.Vault.ask(page, into=None, *, writes=None, provider=None, prompt, actor, at, cause=None)` | Put a prompt to a model and write the answer to a field, or pages into a space. With no `provider` the model is detected from the environment. |
| `conky.Vault.read(page)` | Return the page with its embeds resolved, as a copy the caller may change. Raises `BadInput` for a page that does not exist. |
| `conky.Vault.log()` | Return the history, oldest first, one text line per commit. |
| `conky.Vault.verify()` | Check the tree, the objects, the seals and the history. Changes nothing. |
| `conky.Vault.rebuild()` | Restore the working tree to the committed state, discarding stray edits. |

## Conventions

- **Names.** A page or actor name is lower case letters, digits, `_` and `-`, up to 64 characters, starting with a letter or digit. Any other name raises `BadInput`.
- **Values.** `set` holds plain JSON data. Anything else raises `BadInput`.
- **Time.** `at` is the instant of the write, as text such as `2026-12-06T09:00:00Z`. The library reads no clock; only the command line does, so the caller says when.
- **Keys.** The first write of an actor makes its key in `keys_dir` and records its public half in the vault. The vault holds no private key.
- **Stray edits.** A write or ask raises `BadInput` while `pages/` holds changes that were not made through conky; `rebuild` clears them.
- **Order.** One writer per vault at a time. Reads need no lock.

For what a write checks, see [the write gate](../primitives/history.md). For every refusal kind and trailer, see [the vault format](vault.md). For the same calls as commands, see [the command line](cli.md).
