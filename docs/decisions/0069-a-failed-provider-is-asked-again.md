---
kind: decision
title: A provider that fails for a passing reason is asked again
status: accepted
date: 2026-11-29
source: maintainers
arch:
  covers:
  - law.fallback.always
  - stage.think.provider
  - slot.tries
---

# 0069 A provider that fails for a passing reason is asked again

## Context

- The spec `conky-workspace/specs/118-a-failed-provider-is-asked-again.md` identified that a provider that fails for a transient reason was never retried. The lab's connector lost four turns in forty seconds to a transient `claude` failure in run 9, each one costing the asking page its answer and writing a plain sentence. The GAP was confirmed by probing a clean clone of conky where a command that exits 1 once and answers on the second try was run once and the page was given the plain sentence.
- Conky's law "It always works" says a missing or failing piece lowers the result and says so, and a fallback is tried in a stated order. The order among providers existed (named page, then detection, then the plain sentence), but no provider was tried more than once.
- Prior art: a retry policy with a maximum number of attempts and a set of retryable status codes (gRPC's retry policy, HTTP `Retry-After` and the 408, 429 and 5xx codes in RFC 9110 and RFC 6585), with capped backoff but no randomness so that two runs wait the same.

## Decision

- `ModelError` gains a `passing` attribute. A failure is passing when it is the provider's own and may succeed on retry: for a command, a non-zero exit or empty output; for HTTP, unreachable (OSError), 408, 429 or 5xx. Everything else is not passing and is not retried: a page missing or malformed, a secret not found, a program that cannot start, a command not set up, a reply that is not JSON or holds no answer text, HTTP 4xx other than 408 and 429, and a timeout (which has already cost its whole wait and would hold a character for minutes across three tries).
- A provider is tried up to `TRIES = 3` times for passing failures. The waits between tries are `WAITS = (2, 8)` seconds for the second and third tries, slept in the runtime (in `vault.py`'s `_think`), never in a rule, a measure or a watch expression, which stay pure, and never random: two runs wait the same.
- The moment of the question is taken once, before the first try, so a try that answers is cached under the key a replay of the same event looks up. A failed try is never cached.
- For a named provider page, one `model:` refusal is recorded after its last failed try, with a reason naming the last failure. A failed detected choice is not recorded, as before.
- A failed try is not an ask. The budget counts answers recorded (decision 0058); a failed try records none.
- The constants are in `src/conky/model.py`. The test fixture sets both to zero so no test ever sleeps.

## What the old behaviour guaranteed

- A named provider page is tried once. Changed: it is tried up to three times for a passing failure. Kept: a permanent failure is tried once.
- A failure of a named provider is a `model:` refusal. Kept: one refusal is still recorded, now after the last try, with a reason that names the failure.
- A detected choice is tried once and a failure is skipped. Changed: it is tried up to three times for a passing failure. Kept: nothing is recorded for its failure.
- A timeout is not retried (decision 0019 and the providers doc). Kept: timeout remains non-passing.
- A failed call is never cached. Kept.
- A try that fails is not an ask. Kept.
- A rule-refused answer is asked again once with its reason. Kept, not touched.

## Consequences

- A passing failure on a named provider now records one `model:` refusal after the last try, with the attempt text in a trailer, instead of one refusal per try (the architect's amendment to the spec).
- The worst case for a command that times out three times is about six minutes. A timeout is not passing, so the worst case for a command that exits non-zero three times in quick succession is 2 + 8 seconds of wait, about ten seconds.
- No new form, field, key or page word. No card: a card's pages cannot make a live provider fail on cue.
- Every test of the fallback path (`tests/test_command.py`, `tests/test_model.py`) now runs the provider up to `TRIES` times. Where the test sets `COMMAND_TIMEOUT` to 1 and runs a command that sleeps for 30, it succeeds: the timeout is not passing, so it is not retried. The test of a command that exits non-zero (the parametrize `test_every_failure_is_a_model_refusal_that_says_what_to_do` with `how="exit"`) passes unchanged: the one refusal is recorded after the last try.
- The docs that said a provider is not retried (the wire formats, the command section) are updated. The new decision supersedes decision 0019's line about retrying.

## Status

Built. Not verified: no live provider has failed and been asked again; the waits are not tuned against a real service. The waits are the constants in `src/conky/model.py` and can be changed without restarting the runtime or changing a page.

## Reference

- `TRIES = 3` in `src/conky/model.py`. `WAITS = (2, 8)`.
- Prior art: gRPC's retry policy (RFC 9110), HTTP `Retry-After` header (RFC 9110, section 15.6.3), HTTP 408, 429, 5xx (RFC 9110 sections 15.5.1, 15.5.2, 15.6), Erlang/OTP supervisor restart limit.