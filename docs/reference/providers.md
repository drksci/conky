---
kind: reference
title: Providers
status: current
date: 2026-11-29
source: maintainers
---

# Providers

## Overview

A provider is an ordinary page whose fields say how to reach a model. A watch entry's `ask` or `conky ask` names it, so changing a vault's model means editing one page ([decision 0019](../decisions/0019-providers-are-pages.md)). This page specifies the provider page, the three shapes, how secrets and commands are found, how a model is detected when none is named, what happens when a call fails or no model answers, and the cache of answers. How a question is put together is in [rules and reactions](rules.md#asking-a-model), and the same ground told from the top is the [characters layer](../primitives/characters.md).

Every statement here was checked against `src/conky/model.py`, `src/conky/cache.py` and `src/conky/vault.py`, and is held by `tests/test_model.py`, `tests/test_command.py`, `tests/test_effort.py`, `tests/test_asked_again.py` and `tests/test_cache.py`.

## Philosophy

Three rules of the project shape this page. A provider is a page and a secret is never written to a vault, so the page holds the name of a secret and never its value. A model sees its prompt and nothing else, so a program that stands in for a model starts in an empty folder with its tools off. It always works, so a missing or failing provider lowers the result and says so in the record, and a fallback ends in a sentence that needs nothing. The reasons are in the [philosophy of the characters layer](../primitives/characters.md#philosophy).

## Paradigms

| Habit | Here |
|---|---|
| Name a role, meet a model backstage. | A watch entry says `provider: helper`. The `helper` page says which model, and the environment says which secret. |
| One page for each price. | A page that names a small model and a low effort answers cheap questions. A page that names a large model answers dear ones. Both run in one vault in one run. |
| Stand in while building. | A program that prints a fixed answer is a complete provider. Tests and cards use one, and a live model is drawn only after a step has been walked. |
| Detection is the default, a page is the override. | With no provider named, the environment decides. A named page always wins. |

## The provider page

```yaml
---
api: chat
model: openrouter/anthropic/claude-sonnet-5-5
secret: openrouter
effort: low
max_tokens: 400
---
```

| Field | Meaning |
|---|---|
| `api` | The shape: `chat` or `command`. Required. |
| `model` | For `chat`: the model as the adapter names it, its family first, as in `anthropic/claude-sonnet-5-5`, `openrouter/anthropic/claude-sonnet-5-5` or `openai/<model>`. Required when asked. For `command` it is optional text that is not empty. |
| `url` | For `chat` only: the base address of a gateway or a local server, beginning `http://` or `https://`, given to the adapter as `api_base`. Optional: without it the family's own address is used. |
| `command` | For `command` only: the name of a program, never a command line. See [command](#command). |
| `effort` | How hard the model is to try, one plain word of letters, digits and hyphens, as in `effort: low`. Optional. For `chat` it is sent as `reasoning_effort` when the adapter says the model takes one, and is then recorded; a model that takes none is asked without it, and no effort is recorded. See [command](#command) for a program. |
| `secret` | The name of a secret, never the secret itself: lowercase letters, digits, `-` and `_`. Optional for `chat`. Ignored by `command`. |
| `max_tokens` | The most tokens the model may write, a positive whole number. Optional for `chat`, which sends 1024 when the page sets none (`MAX_TOKENS`). Ignored by `command`. |

A page with an `api` is checked in part when it is written. Its `model`, when present, must be text that is not empty, and its `effort`, when present, must be one plain word; for a built-in program the effort must be one the program accepts. A page with no `api` is not a provider page and is never checked. The rest of a provider page is checked when it is asked. Other fields and the body are ignored, so a provider page can carry notes. Rules constrain provider pages like any page, for example a space that allows only approved model names.

A missing page or a malformed field is recorded as a refusal with a reason that starts `model:` and names the field to correct. What happens next is in [when no model answers](#when-no-model-answers).

### A page written before the chat shape

A page of `api: anthropic` or `api: openai`, the two wire formats conky spoke by hand before [decision 0077](../decisions/0077-providers-reach-every-api-through-one-adapter.md), is read forward as a `chat` page each time it is read: its model gains the format as its family (`anthropic/<model>`, `openai/<model>`), and its url loses the path the format added (`/v1/messages`, `/chat/completions`), so it names the base the adapter adds that path to. The page itself is not rewritten. The table of former shapes is the constant `FORMER`.

## The wire formats

### chat

A `chat` provider calls its model through [LiteLLM](https://docs.litellm.ai/) ([decision 0077](../decisions/0077-providers-reach-every-api-through-one-adapter.md)), one adapter that speaks each family's own API: the Anthropic Messages API, OpenRouter, the OpenAI chat completions API and the others it lists. The page's `model` names the family, so a new service is reached by writing its name, with no new code.

- The call is one `litellm.completion(...)` with `stream=True` and `stream_options={"include_usage": True}`. The pieces are joined into the one answer conky records, so a long answer does not wait in silence.
- The prompt is one user message, with no system prompt or tools. For an Anthropic model, reached directly (`anthropic/...`) or through OpenRouter (`openrouter/anthropic/...`), it is one text block marked `cache_control: {"type": "ephemeral"}`, so its start is read from the provider's cache on the next call. Other families cache by themselves and are sent the prompt as plain text. No page field turns caching off.
- `max_tokens` is the page's value, or 1024. `reasoning_effort` is the page's `effort`, sent only when LiteLLM lists it among the parameters the model takes; LiteLLM carries it to Anthropic as `output_config.effort` and to OpenRouter as it is.
- Key: the page's secret, as `api_key`. LiteLLM will not call without a key, and given none it would read the machine's own `ANTHROPIC_API_KEY` or `OPENAI_API_KEY`; so a page with no secret is sent the word `none` (`NO_KEY`), which is no key, and the machine's keys are never read for a page.
- Address: a page with no `url` does not always reach the family's own address. LiteLLM then reads the machine's environment for one, such as `ANTHROPIC_API_BASE` or `OPENAI_API_BASE`, and sends the call there, with the page's key or the word `none`. Conky does not guard against this: whoever sets such a variable chooses where every `chat` page without a `url` is sent. A page that must reach one address names it in `url`.
- LiteLLM reads no `.env` file: conky sets `LITELLM_MODE=PRODUCTION` before it is imported, unless the environment already names a mode, since in its default mode it loads a `.env` from the working folder on import.
- `timeout` is `TIMEOUT`, and LiteLLM's own retries are off (`num_retries=0`, `max_retries=0`): the rule below is the only one.
- Answer: the joined text of the stream, trimmed.
- Token counts: `prompt_tokens` and `completion_tokens` from the usage the stream ends with, when present. `prompt_tokens` counts every prompt token, those read from or written to the cache included. `cache_read_input_tokens` and `cache_creation_input_tokens` are kept in the commit as `Cache-Read-Tokens` and `Cache-Created-Tokens`, so a run shows whether caching held.
- LiteLLM reads the model list it ships with (`LITELLM_LOCAL_MODEL_COST_MAP`) rather than fetching one, and is imported on the first `chat` call only.

### command

A program on the machine, for people who already have a model client installed. The page names the program, never a command line:

```yaml
---
api: command
command: claude
model: claude-haiku-5-5
effort: low
---
```

- `command` must be a plain name: lowercase letters, digits, `-` and `_`, starting with a letter or digit. Anything else, such as `rm -rf /`, `/bin/sh` or a list, is a malformed page. A page never supplies an argument list, so a vault cannot make a machine run anything.
- The prompt is written to the program's standard input. The answer is its standard output with trailing white space trimmed.
- The program and its arguments come from outside the vault, resolved like a secret: the environment variable `CONKY_COMMAND_<NAME>` (the name in upper case), then the file `<name>.command` in the key directory, then the built-in for that name when its program is on the PATH. The text is split into words with shell quoting rules and run directly, never through a shell. `CONKY_COMMAND_ECHO='python3 /path/echo.py'` runs `python3` with one argument. Text that cannot be split is a failure that says to correct its quoting.
- Every command provider is started in an empty temporary folder, so the program finds no project files or instructions where it starts: a model sees its prompt and nothing else. A program given through the environment variable or the file is run as written, so anyone who sets one is responsible for switching its tools off.
- `model` is optional. For the built-in `claude` it is passed as `--model`. For any other program it is used only as the name recorded in the commit. `max_tokens` is ignored.
- `effort` is optional and names how hard the model is to try. Each built-in names its own options, see the table below. A program given through the environment variable or the file takes any one plain word. Without an `effort` nothing about effort is told or recorded.
- Every command provider is started with two variables set for that one process and no other change to its environment: `CONKY_ASK_MODEL`, the page's `model`, and `CONKY_ASK_EFFORT`, the page's `effort`, each only when the page names one. A program or a wrapper run as written, which is given no option for either, reads them. Two pages that name two models or two efforts are answered by two different runs.
- The call times out after 120 seconds (`COMMAND_TIMEOUT`). Which failures are tried again is in [when a provider fails](#when-a-provider-fails).
- Token counts are not known, so `Tokens-In` and `Tokens-Out` are left out of the commit.

An answer is its text, trimmed. A stream with no answer text, or a reply that is not a stream, is a failure for `chat`. For a command, empty output is a failure.

### The built-in commands

| Name | Started as | Model | Effort |
|---|---|---|---|
| `claude` | `claude -p --tools "" --strict-mcp-config --disable-slash-commands --no-session-persistence --setting-sources "" --system-prompt <the plain line>` | `--model` with the page's `model`, else `ANTHROPIC_DEFAULT_MODEL`. | `--effort` with `low`, `medium`, `high`, `xhigh` or `max`. Any other word is refused when the page is written. |
| `codex` | `codex exec` | Not passed. | None accepted. An `effort` on a `codex` page is a `model:` failure whose reason says to remove it or to give the program through `CONKY_COMMAND_CODEX`. |

The plain line is the `plain` section of [`voice.md`](../primitives/characters.md#the-runtimes-voice): it replaces the program's own instructions with one line saying the prompt is all there is. The `claude` form was checked against `claude --help` and a live call, see [status](../project/status.md). The `codex` form is unverified: it was not installed where it was written. The built-ins are the constants `BUILTIN_COMMANDS` and `BUILTIN_OPTIONS`, and an environment variable or a file for the same name wins over them.

## Secrets

A secret is looked up by name, in this order:

1. The environment variable `CONKY_SECRET_<NAME>`, where `<NAME>` is the secret's name in upper case. The secret `openrouter` is read from `CONKY_SECRET_OPENROUTER`.
2. The file `<name>.secret` in the key directory, the one that holds signing keys (`--keys`, default `~/.conky/keys`). Surrounding white space is trimmed.

The secret never enters the vault: not a page, a trailer, a commit message or a refusal. A cloned vault carries no secret and verifies and reads without one. If the secret cannot be found, the question is refused with a reason that names both places. A key directory that does not exist means no secret and no command file, not an error. A secret or command file that cannot be read as text is a failure with a message that names the file. A secret is looked up only when the provider is actually called, so a cache hit never needs it.

## Detection

When a watch `ask` or `conky ask` names no provider, Conky detects one from the environment and the PATH. It never reads the vault. The order is:

1. `CONKY_PROVIDER`, when it is `anthropic`, `openai`, `claude` or `codex`: that model goes first, when it is available. `none` turns detection off. Any other value is ignored, and `conky model` says so. When the named choice is not available, `conky model` says what to set.
2. `ANTHROPIC_API_KEY` set: a `chat` provider with model `anthropic/claude-sonnet-5-5`, or `CONKY_MODEL` when set. A `CONKY_MODEL` with no family is given `anthropic/`.
3. `OPENAI_API_KEY` set and `CONKY_MODEL` set: a `chat` provider with model `openai/<CONKY_MODEL>`, or `CONKY_MODEL` as written when it names a family. No default OpenAI model id has been verified, so without `CONKY_MODEL` this step is skipped and `conky model` says why.
4. `claude` on the PATH: the built-in `claude` command.
5. `codex` on the PATH: the built-in `codex` command.

The default Anthropic model id is the constant `ANTHROPIC_DEFAULT_MODEL` in `src/conky/model.py`. A key is read straight from `ANTHROPIC_API_KEY` or `OPENAI_API_KEY`, so it is never copied anywhere. `CONKY_MODEL` does not change a command.

The commit of a detected answer records `Model` as `detected:<kind>`, for example `detected:claude`, and `Model-Name` as the model passed to the built-in `claude`, or else the model or command name, and `Effort` when the page named one. `conky model` prints the order that applies now and calls nothing.

### What conky model found

After that order, `conky model` prints what this machine offers, one finding to a line with where it was seen: `ANTHROPIC_API_KEY is set (the environment, by name)`, `claude is on the PATH (PATH)`. The look is read-only. It asks whether `ANTHROPIC_API_KEY` or `OPENAI_API_KEY` is set (by name, never the value), whether `claude`, `codex`, `llm`, `ollama`, `bwrap`, `docker` or `podman` is on the PATH, whether `CLAUDECODE` is set, and whether `127.0.0.1:11434`, the default address of `ollama`, answers within 0.3 seconds. It installs nothing, starts nothing, sends nothing off the machine and writes no file. The list is the constant `PROBE` in `src/conky/model.py`. Findings are shown as found: `llm`, `ollama` and the sandbox programs are not used, and the order above does not change. With nothing found it says so.

## When a provider fails

A provider that fails for a passing reason is asked again ([decision 0069](../decisions/0069-a-failed-provider-is-asked-again.md)). A passing reason is one that is the provider's own and may succeed later.

| Failure | Passing | Why |
|---|---|---|
| A command exits non-zero | Yes | The program may succeed on the next run. |
| A command prints no answer | Yes | Same. |
| `chat`: the service is unreachable | Yes | Reported as `cannot reach <provider>`. LiteLLM's connection error, or a server error with a refused or lost connection under it. |
| `chat`: the request times out after `TIMEOUT` | No | Reported as `gave no answer in 60 seconds`. It has already spent its whole wait. LiteLLM's `Timeout`, which it also raises for HTTP 408. |
| `chat`: a rate limit (429) or an overload (any 5xx) | Yes | LiteLLM's `RateLimitError`, `ServiceUnavailableError`, `InternalServerError` and the like, read by their status. |
| A command runs longer than 120 seconds | No | The wait has already been spent, and three of them would hold a character for six minutes. |
| A program that cannot be started, a command not set up or one that cannot be split, a secret not found | No | Asking again cannot help. |
| A provider page missing or malformed | No | Same. |
| A reply that is not a stream, or has no answer text | No | Same. |
| `chat`: a bad request, a bad key, an unknown model (4xx other than 408 and 429) | No | Same. LiteLLM's `BadRequestError`, `AuthenticationError`, `NotFoundError` and the like. |

> [!IMPORTANT]
> A timeout is never retried. A `chat` request silent past `TIMEOUT` (60 seconds) and a command past `COMMAND_TIMEOUT` (120 seconds) are both reported as `gave no answer in N seconds` and are not passing, as decision 0069 sets out.

Each provider is asked up to `TRIES` (3) times. The waits between tries are `WAITS` (2 seconds before the second try, 8 seconds before the third), slept in `Vault._try_provider` and never in a rule, a measure or a watch expression. They are not random, so two runs wait the same. The moment of the question is taken once, so a successful try is cached under the key of the first: the same question asked again by a replay of the same event is answered from the cache, not sent again. A failed try is never cached.

For a named provider page, one `model:` refusal is recorded after its last failed try, carrying the reason of the last failure: `model: no model from <page> answered: <reason>`. A failed try of a detected choice is not recorded. A try that fails is not counted as an ask under a [budget](rules.md#a-budget), because it records no answer.

The worst case for a command that fails quickly three times is the two waits, about ten seconds. A provider that times out holds a question for one timeout (120 seconds for a command, 60 for `chat`), not three. The waits are the constants `TRIES` and `WAITS` in `src/conky/model.py`, and a test fixture sets both to zero so no test ever sleeps.

### The messages

Each failure is a `ModelError` whose message says what to do next. They are written in `src/conky/model.py` and not yet in `voice.md`.

| Message begins | Passing |
|---|---|
| `provider page 'X' does not exist: write it with api, url, model and secret` | No |
| `provider page 'X' is malformed, <why>: correct that field` | No |
| `secret 'X' not found: set CONKY_SECRET_X or put it in X.secret in the key directory` | No |
| `command 'X' is not set up: set CONKY_COMMAND_X ...` | No |
| `command 'X' ... cannot be split into words: correct its quoting` | No |
| `command 'X' takes no effort: remove effort from the page ...` | No |
| `provider 'X' cannot start 'prog': install it or correct CONKY_COMMAND_X, then ask again` | No |
| `provider 'X' cannot run 'prog' (<error>)` | No |
| `provider 'X' gave no answer in 120 seconds` (a command) or `in 60 seconds` (`chat`) | No |
| `provider 'X' exited with status N` | Yes |
| `provider 'X' printed no answer` | Yes |
| `provider 'X' answered HTTP N` | Only for 429 and 5xx |
| `cannot reach provider 'X'` | Yes |
| `provider 'X' sent no answer text` | No |

The `<why>` of a malformed page is one of: `api must be one of chat, command`; `command must be the name of a program, never a command line`; `url must be an http or https address, or left out`; `model must be the model's name, as in anthropic/claude-sonnet-5-5`; `secret must be the name of a secret, not the secret itself`; `max_tokens must be a positive whole number`; or one of the `model`, `effort` sentences of `voice.md`.

## When no model answers

Asking never blocks work. These are the cases:

| Case | What happens |
|---|---|
| A provider page is named and answers | Its answer is written. Detection is not used. |
| A provider page is named and fails: page missing, malformed, secret or command not found, network error, timeout, non-zero exit, empty answer | A `model:` refusal is recorded after the named page's last failed try. A passing failure is tried up to `TRIES` times first. Then the detected models are tried in order. |
| No provider is named, and a detected model fails | The next detected model is tried. Nothing is recorded for the failed one. |
| Every model failed, or none is available (nothing configured, no key, no client on the PATH, or `CONKY_PROVIDER=none`) | A plain sentence is written to the `into` field. The watch entry's `otherwise` text is used when it has one, with embeds resolved. Otherwise the built-in sentence is used. |

`CONKY_PROVIDER=none` turns off detection only. A provider page an ask names is still tried.

The built-in sentence is `No model was around to answer "<question>", so <page> keeps this line in <field> until one is.` The question is the resolved prompt on one line, cut to 60 characters at a word boundary with `...` when longer (`PLAIN_LIMIT`).

A plain sentence is written as an ordinary signed write with the trailer `Model: none`, the resolved prompt as the commit body and the usual `Read` trailers, and no `Model-Name`. The field `<into>_asked` is not written, so the question is not settled: the next time the entry fires and a model is available, it is asked for real and the answer replaces the sentence. A reaction that would write the sentence the page already holds writes nothing. An ask with no `into` has nowhere to put a sentence, so the failure is recorded as one `model:` refusal and no page is written.

`conky ask` with no model prints the sentence on standard output and a one-line hint listing the ways to give Conky a model on standard error, and exits 0.

## Cache

A question is paid for once. Before any provider is called, Conky looks for the answer in a cache of costly answers ([decision 0030](../decisions/0030-pay-once.md)). The cache is derived data: it lives in `~/.conky/cache` beside the keys, never inside a vault and never in its history, and it can be deleted at any time. A vault verifies and behaves the same without it, and only the cost of asking again changes.

The key of an entry is the hash of:

- the provider's shape, its `url` or `command` name, its `model`, the most tokens it may write (1024 for `chat` when the page sets none), and its `effort` when it names one;
- the whole prompt as sent, including the instruction added when the entry may write pages, and the note added on the one second try after a refusal;
- the cause of the question: the commit that made a watch entry react, or for `conky ask` the latest commit of the vault.

Each part is length-prefixed before hashing, so two lists of parts never collide. The page's name and the secret's name are not in the key. Because the cause is in it, the same words asked after a new event are asked afresh, and a character does not repeat itself. The same question for the same event is not paid for twice, as in a retry after a crash, a replay or a test. The plain sentence and a failed call are never cached. A budget that is spent stops an ask before the cache is looked at.

A commit made from a hit has the usual trailers and one more, `Cache: hit`. It has no `Tokens-In` or `Tokens-Out`, since nothing was spent, so a sum of the token trailers over a history is what was spent.

An entry is a JSON file named by its hash, holding the answer text, the model told and the effort. A write is atomic, and an entry that cannot be read is a miss that the next live call replaces. The cache keeps at most 64 megabytes, or `CONKY_CACHE_MAX` megabytes, and drops the oldest entries first. A hit renews an entry, and the newest entry stays even when it alone is over the bound. A cache that cannot be written is skipped.

| Setting | Meaning |
|---|---|
| `CONKY_CACHE_DIR`, `--cache-dir` | Where the cache is. The option wins, then the variable, then the `cache` key of `marionette.md`, then `~/.conky/cache`. |
| `CONKY_CACHE_MAX` | The most megabytes to keep. A negative or unreadable value is refused. |
| `CONKY_CACHE`, `--cache-mode` | `on` reads and writes (the default). `off` does neither. `refresh` ignores existing entries and writes new ones. `only` reads but never writes and never calls a provider. The option wins. |

In mode `only`, a miss counts as a failure to answer. For a named provider one refusal `model: no model from <page> answered: all tries failed` is recorded, the detected models also miss, and the plain sentence is written. No provider is called.

[`conky cache`](cli.md#cache) shows the cache and `conky cache clear` empties it.

## Settings at a glance

| Name | Where | What |
|---|---|---|
| `CONKY_PROVIDER` | environment, or `provider` in `marionette.md` | Put `anthropic`, `openai`, `claude` or `codex` first, or `none` to turn detection off. |
| `CONKY_MODEL` | environment, or `model` in `marionette.md` | The model for a detected `anthropic` or `openai` choice, given that family when it names none. Required for `openai`. |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` | environment | A detected key. Read in place, never copied. |
| `CONKY_SECRET_<NAME>` | environment | The secret called `<name>`. |
| `<name>.secret` | key directory | The same, as a file. |
| `CONKY_COMMAND_<NAME>` | environment, or `command` in `marionette.md` | The program and options for a command provider. |
| `<name>.command` | key directory | The same, as a file. |
| `CONKY_ASK_MODEL`, `CONKY_ASK_EFFORT` | set by Conky for one program | The page's `model` and `effort`. |
| `CONKY_CACHE`, `CONKY_CACHE_DIR`, `CONKY_CACHE_MAX` | environment | The cache settings above. |

| Constant | Value | Meaning |
|---|---|---|
| `TIMEOUT` | 60 seconds | A `chat` call's silence limit. |
| `COMMAND_TIMEOUT` | 120 seconds | A command's run limit. |
| `TRIES` | 3 | Tries for a passing failure. |
| `WAITS` | 2, 8 seconds | Waits before the second and third try. |
| `MAX_TOKENS` | 1024 | `max_tokens` when a `chat` page sets none. |
| `PLAIN_LIMIT` | 60 characters | The question's length in the plain sentence. |
| `PROBE_TIMEOUT` | 0.3 seconds | The local address check of `conky model`. |

## Example settings

These map the shape onto common cases. They are examples, not tested integrations: only stand-in servers on the local machine have tested them. Check each value against the service's own documentation and LiteLLM's list of providers.

| Case | `model` | `url` | `secret` |
|---|---|---|---|
| Anthropic | `anthropic/claude-sonnet-5-5` | none | the name of the key |
| OpenRouter | `openrouter/<vendor>/<model>`, as in `openrouter/anthropic/claude-sonnet-5-5` | none | the name of the key |
| A hosted service that follows the OpenAI chat completions format | `openai/<the service's model name>` | `https://api.example.com/v1` | the name of the key |
| A local server that follows the OpenAI format, on the same machine | `openai/<the name the server was started with>` | `http://localhost:8080/v1` | none |

The host in the third row is a placeholder. The port and path in the fourth row are those of one common local setup and vary by server.
