# conky-link

The link: bytes between endpoints that are each named by a key and proven to each other. Layer 0 of the Rust core. See `docs/primitives/link.md` the requirements in `openspec/specs/link/spec.md`, and the archived change `openspec/changes/archive/2026-12-06-add-link-layer/`.

```bash
cd rust
cargo test -p conky-link                                              # both bodies, about two seconds warm
cargo check -p conky-link --target wasm32-unknown-unknown             # the browser
cargo check -p conky-link --target wasm32-wasip2 --no-default-features   # a component
```

## Which test holds which scenario

Tests are named after their scenario. `suite` means the one suite in `tests/common/mod.rs`, run by `tests/memory.rs` against the memory body and by `tests/network.rs` against the network body, under the same name. A scenario that one body cannot hold is listed as such.

| Scenario | Test | Where |
|---|---|---|
| The same secret gives the same identity | `the_same_secret_gives_the_same_identity`, `the_identity_of_a_known_secret_is_the_published_public_key`, and across two processes `addresses_are_handed_to_a_second_process` | `identity.rs`, `network.rs` |
| An identity that is not one | `an_identity_that_is_not_one` | `identity.rs` |
| A fresh key on a native target | `a_fresh_key_on_a_native_target` | `identity.rs` |
| An endpoint is printed | `an_endpoint_is_printed` (suite), `a_secret_is_never_printed` | `identity.rs`, suite |
| Closing one leaves the others | `closing_one_leaves_the_others` (three connected endpoints, bytes before and after the close) | suite |
| A stream splits into halves | `a_stream_splits_into_halves` (one megabyte each way, in separate tasks) | suite, multi-thread |
| The futures can be spawned | `the_futures_can_be_spawned` | suite, multi-thread |
| The same exchange over both bodies | `the_same_exchange_over_both_bodies` | `both_bodies.rs` |
| Addresses are handed to a second process | `addresses_are_handed_to_a_second_process` (the memory body cannot cross a process, so it has no such test) | `network.rs` |
| Each end knows the other | `each_end_knows_the_other` | suite |
| The wrong endpoint answers | `the_wrong_endpoint_answers` (asserts the `WrongEndpoint` variant) | suite |
| A listed caller is admitted | `a_listed_caller_is_admitted`, `a_decided_caller_is_admitted` | suite |
| An unlisted caller is refused | `an_unlisted_caller_is_refused` | suite |
| Nobody is admitted by default | `nobody_is_admitted_by_default` | suite |
| A listed identity is dialled | `a_listed_identity_is_dialled` | suite |
| An unlisted identity is not dialled | `an_unlisted_identity_is_not_dialled` (the dial list is checked in `settings.rs`, shared by both bodies, before any address is tried) | suite |
| Any identity by default | `any_identity_by_default` | suite |
| A protocol the endpoint does not speak | `a_protocol_the_endpoint_does_not_speak` | suite |
| A megabyte arrives unchanged | `a_megabyte_arrives_unchanged` | suite |
| Both directions | `both_directions` | suite |
| Two streams at once | `two_streams_at_once` | suite |
| Cut in the middle | `cut_in_the_middle` (also `cut_at_once`, `dropped_bytes_leave_silence_and_no_end`); faults are a setting of the memory body, so the network body has no such test | `memory.rs` |
| The other end closes without finishing | `the_other_end_closes_without_finishing` | suite |
| Nobody there | `nobody_there` | suite |
| A stalled link | `a_stalled_link`; a stall is a setting of the memory body | `memory.rs` |
| Default settings | `default_settings` (loopback addresses) and `default_settings_configure_no_relay_and_no_lookup` with its control `the_view_shows_a_lookup_when_one_is_set` (iroh's own view); no port mapper in the dependency tree is checked in `scripts/check`. A body that listens on an address is the network body's | `network.rs`, `src/network.rs`, `scripts/check` |
| A caller opens it up | `a_caller_opens_it_up` | `network.rs` |
| Closed and dialled again | `closed_and_dialled_again`, `using_a_closed_endpoint_is_an_error` | suite |
| The browser target | `cargo check -p conky-link --target wasm32-unknown-unknown`, in `scripts/check` | |
| The component target | `cargo check -p conky-link --target wasm32-wasip2 --no-default-features`, in `scripts/check` | |
| A dial with no address | `a_dial_with_no_address` | suite |

The network tests need to bind loopback. Where that fails they print one line that says so and stop, and the memory tests still run.
