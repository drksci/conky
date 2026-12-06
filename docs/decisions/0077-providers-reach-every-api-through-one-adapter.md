---
kind: decision
title: Providers reach every API through one adapter
status: accepted
date: 2026-12-06
source: maintainers
arch:
  covers:
  - flow.ask.model
---

# 0077 Providers reach every API through one adapter

Supersedes [decision 0074](0074-an-anthropic-provider-calls-through-the-official-sdk.md).

## Context

- Conky spoke two wire formats by hand, `openai` with `urllib` and `anthropic` through the official SDK (decision 0074). Every new service meant new request code, and each format had its own errors, effort field and cache field to keep in step.
- A vault wants to reach Anthropic, OpenRouter, OpenAI and the rest by a model's name, with the answer streamed so that a long one does not wait in silence, its effort carried, the stable start of its prompt cached, and the cache counts recorded.
- Conky's core keeps outside libraries to a minimum, and a need that adds a dependency goes to the owner. The owner approved this dependency on 6 December 2026.
- Prior art, read for this decision: LiteLLM's documentation (`litellm.completion` with `stream=True` and `stream_options={"include_usage": True}`; provider prefixes such as `anthropic/` and `openrouter/`; `reasoning_effort`, which it carries to Anthropic as `output_config.effort`; `cache_control` on a content block; usage with `cache_read_input_tokens` and `cache_creation_input_tokens`; `api_base`, `api_key`, `timeout` and `num_retries`; and its exception table). Each was then tried against a stand-in server on the local machine with the pinned release.
- Alternatives weighed:
  - OpenRouter alone, through the OpenAI SDK. One gateway that reaches many models, but it is a service and not an adapter: a vault could not reach Anthropic directly or a local server in its own format, and every call would pass through one company.
  - `any-llm` (Mozilla AI) and `aisuite`. Both give one call over many providers, with smaller codebases and fewer dependencies, but neither carries effort, prompt caching and cache counts across providers as LiteLLM does, and both are less widely used.
  - Keeping the hand-written formats. The cost of each new service stays with conky.

## Decision

- The `openai` and `anthropic` shapes are replaced by one shape, `chat`. A `chat` page names `model` in LiteLLM's form (its family first), and optionally `url` (given as `api_base`), `secret`, `effort` and `max_tokens`.
- The call is one `litellm.completion(..., stream=True)`, gathered into the one answer conky records. `max_tokens` is the page's value or 1024.
- The effort is sent as `reasoning_effort` only when LiteLLM lists it among the parameters the model takes, and is recorded only then.
- For an Anthropic model, reached directly or through OpenRouter, the prompt is one text block marked `cache_control: {"type": "ephemeral"}`. Other families cache by themselves and are sent plain text.
- `Cache-Read-Tokens` and `Cache-Created-Tokens` are read from the usage the stream ends with. `Tokens-In` is LiteLLM's `prompt_tokens`, which counts cached tokens too.
- LiteLLM's retries are off (`num_retries=0`, `max_retries=0`). Its errors are mapped to the failures conky already records (decision 0069): a timeout is not passing; a connection error, or a server error with a refused or lost connection under it, is passing; any other error is passing for 429 and 5xx and not otherwise.
- A page that names no secret is given the word `none` as its key, because LiteLLM will not call without one and, given none, reads the machine's own key from the environment.
- A page with no `url` is sent where LiteLLM finds the family's address, and LiteLLM reads the environment for one (`ANTHROPIC_API_BASE`, `OPENAI_API_BASE` and the like) before its default. Conky does not guard this: a machine that sets such a variable sends every `chat` page without a `url` there, with the page's key or the word `none`. Guarding it would mean keeping LiteLLM's list of address variables in step by hand, which is the work this decision removes. A page that must reach one address names it in `url`.
- LiteLLM is imported with `LITELLM_MODE=PRODUCTION` unless the environment names a mode, because in its default mode it loads a `.env` file from the working folder on import, and a model's call must not read whatever lies in the folder it is run from.
- A page of a former shape is read forward each time it is read: `api: anthropic` and `api: openai` become `chat`, the model gains the format as its family, and the url loses the path the format added. Nothing is rewritten in a vault.
- The command providers (`claude`, `codex`) and the fallback chain are unchanged.
- The dependency is pinned to one exact release, `litellm==1.110.2`, published on PyPI on 20 November 2026. Before it was added, PyPI's JSON API was read for the release: it is not yanked, and the wheel downloaded for this machine (`litellm-1.110.2-cp310-abi3-manylinux_2_28_x86_64.whl`) matched its published SHA-256 (`9d94d1c7...46d8917`). The releases compromised on PyPI in March 2026, 1.82.7 and 1.82.8, are no longer listed there; the pin is well past them. The `anthropic` dependency of decision 0074 is removed.

## Consequences

- A new service that LiteLLM speaks is reached by writing its model name on a page, with no change to conky.
- Conky carries LiteLLM and what it brings, which is large: the OpenAI SDK, `httpx`, `aiohttp`, `tiktoken`, `tokenizers`, `huggingface-hub`, `boto3`, `jinja2` and others. It is imported on the first `chat` call only, so a run with no `chat` page does not load it.
- The pin is moved by a new decision that checks the new release the same way.
- The bench meter answers a request that asks for a stream as a stream, since every `chat` call asks for one.
- Tests run LiteLLM against stand-in servers on the local machine that stream both formats. No live call has been made.
