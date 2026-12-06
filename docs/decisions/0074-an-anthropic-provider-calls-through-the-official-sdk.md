---
kind: decision
title: An anthropic provider calls through the official SDK
status: superseded
date: 2026-12-06
source: maintainers
arch:
  covers:
  - flow.ask.model
---

# 0074 An anthropic provider calls through the official SDK

Superseded by [decision 0077](0077-providers-reach-every-api-through-one-adapter.md).

## Context

- A vault whose provider page is the Anthropic Messages API wants its calls made at a named effort, and wants the stable start of its prompts read from the provider's cache. Both are request fields that change with the API: `output_config.effort` and a top-level `cache_control`.
- The `anthropic` shape built its request by hand with `urllib`. Each new field was one more thing to keep in step with the API, and its errors were read from raw HTTP.
- Conky's core keeps outside libraries to a minimum, and a need that adds a dependency goes to the owner. The owner approved this one.
- Prior art: the official `anthropic` Python SDK, read for the signature of `messages.create` (it takes `output_config` and `cache_control`), its typed errors (`APIStatusError`, `APITimeoutError`, `APIConnectionError`) and its `base_url`, `timeout` and `max_retries` options. It is the client the API's own documentation uses.

## Decision

- An `anthropic` provider makes its call with `anthropic.Anthropic(...).messages.create(...)`. The `openai` shape stays as it was, by hand.
- The page's `url` must end with `/v1/messages`; the SDK is given what comes before it as `base_url`, so a gateway or a local stand-in is reached by writing its address.
- The call always carries `cache_control: {"type": "ephemeral"}`. It carries `output_config: {"effort": ...}` only when the page names an effort, one of low, medium, high, xhigh or max, refused when written otherwise. An `openai` page with an effort is still refused. No page field turns caching off.
- The commit records `Cache-Read-Tokens` and `Cache-Created-Tokens` from the response's usage, when it reports them.
- The SDK's own retries are off (`max_retries=0`), and its typed errors are mapped to the failures conky already records: an HTTP status error is passing for 408, 429 and 5xx; a timeout is not passing (decision 0069); a connection error is passing. Conky's retry rule stays the only one.
- The SDK is given the page's secret and nothing else; the machine's `ANTHROPIC_API_KEY` is never read by it.

## Consequences

- Conky has a third dependency, `anthropic`, pinned `>=2.17,<3`, and what it brings (an HTTP client and typed models).
- New request fields reach an `anthropic` page by adding an argument, not by keeping a wire format in step.
- The SDK's retries and conky's would otherwise add up; keeping one rule keeps decision 0069's counts and the cache's behaviour unchanged.
- Tests run the SDK against a stand-in server on the local machine. No live call has been made.
