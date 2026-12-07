# conky-wire

The wire: an output wired by its plug to another cell's input, and what flows along it, messages that each carry the hops they took. Layer 4 of the Rust core. See `docs/primitives/wire.md`, the requirements in `openspec/specs/wire/spec.md`, and decision 0085. It stands on `conky-plug`, `conky-port`, `conky-cell` and `conky-link` with its network body left out, and takes no crate from outside the workspace.

```bash
cd rust
cargo test -p conky-wire                                  # both link bodies, a few seconds warm
cargo check -p conky-wire --target wasm32-unknown-unknown # the browser
cargo check -p conky-wire --target wasm32-wasip2          # a component
```

## Which test holds which scenario

Tests are named after their scenario. `suite` means a function in `tests/common/suite.rs`, written once over the link's `Endpoint` and run by `tests/memory.rs` against the memory body and by `tests/network.rs` against the network body under the same name. The network tests need to bind loopback; where that fails they print one line that says so and stop. `units.rs` and the unit tests in `src/` need no link. Raw frames are written from a bare endpoint with the port's `open`, and a raw answerer reads what the wire wrote.

| Scenario | Test | Where |
|---|---|---|
| A wire writes nothing | `a_wire_writes_nothing` (both descriptions, in the cell and in its home, are the same bytes) | suite |
| A wire is opened | `a_wire_is_opened` (the cell checked the first line `take text/plain` against its board before it said `ok`; the plug that answered is named) | suite |
| A port that is not an output | `a_port_that_is_not_an_output` (`greet`, `clock`, `nws`; no address was asked for, so no dial was made) | suite |
| A stopped cell | `a_stopped_cell` | suite |
| An empty output | `an_empty_output` | suite |
| A plugged port of another type | `a_plugged_port_of_another_type` | suite |
| The default settings | `the_default_settings` | suite |
| Received at an input | `received_at_an_input` | suite |
| A message is made | `a_message_is_made` | `units.rs` |
| A body that is too long | `a_body_that_is_too_long` (nothing was written: the next message is the first the other end gets) | suite |
| A message on the stream | `a_message_on_the_stream` (the exact bytes of the spec, read by a raw answerer) | suite |
| An empty body | `an_empty_body` | suite |
| One hop | `one_hop` | suite |
| Hops through a middle cell | `hops_through_a_middle_cell` | suite |
| A last hop from someone else | `a_last_hop_from_someone_else` | suite |
| A last hop to another port | `a_last_hop_to_another_port` (and to another cell) | suite |
| A message with no hops | `a_message_with_no_hops` | suite |
| A loop is stopped | `a_loop_is_stopped` | suite, `memory.rs` |
| A head that is not one | `a_head_that_is_not_one` (the four forms; the forms of a head and of a hop line also in `src/frame.rs`) | suite |
| Too many hops declared | `too_many_hops_declared` | suite |
| Too large a body declared | `too_large_a_body_declared` | suite |
| The stream ends inside a message | `the_stream_ends_inside_a_message` | suite |
| Three messages in order | `three_messages_in_order` | suite |
| A megabyte message | `a_megabyte_message` | suite |
| Finished and read | `finished_and_read` | suite |
| Finished and refused | `finished_and_refused` | suite |
| Finished and not answered | `finished_and_not_answered` | suite |
| Cut after one message | `cut_after_one_message` (memory body only: the cut is made through the memory body's link) | `memory.rs` |
| The opener closes without finishing | `the_opener_closes_without_finishing` (the opener waits for the message to arrive before it closes, since a close may drop bytes in flight on the network body) | suite |
| Re-pointed while a wire is open | `re_pointed_while_a_wire_is_open` | suite |
| The exit test | `the_exit_test` (memory body) | suite, `memory.rs` |
| The exit test across the link | `the_exit_test_across_the_link` (network body, loopback) | `network.rs` |
| The browser target | `cargo check -p conky-wire --target wasm32-unknown-unknown`, in `scripts/check` | |
| The component target | `cargo check -p conky-wire --target wasm32-wasip2`, in `scripts/check` | |
| No network library is brought in | the `cargo tree -p conky-wire -e features,normal` check in `scripts/check` | |
| A wire from a wall port | `a_wire_from_a_wall_port` | suite |
| A wire to a wall port | `a_wire_to_a_wall_port` | suite |
| An empty wall port | `an_empty_wall_port` (also the error about a port that is neither, which lists the wall ports) | suite |
| Refused at a wall | `refused_at_a_wall` | suite |
| Refused by a room | `refused_by_a_room` (the reason `room`, after one whole message) | suite |
| Refused after a message | `refused_after_a_message` (nothing more is read) | suite |
| Done held back, then written or refused | `done_held_back_then_written`, `done_held_back_then_refused` (`Receiver::holding_done`, which the wall uses so that its opener is told `done` only when the wire on has been finished) | suite |
| An error about an output | `an_error_about_an_output` (also the default said in one line, for an output) | suite |
| A refusal said in one line | `a_refusal_said_in_one_line` | suite |

The scenarios of the plug that this change widens are held in `conky-plug`; its README says which.

## The walks by hand (tasks 1.1 and 1.2)

**Task 1.1, the key on an output.** The description of the design, with its `plug` line removed, was given a `plug` on its `out` entry by `frontmatter::set_key`, then a second value, then none (`a_plugged_output_in_the_description` and `an_output_re_plugged` in `conky-plug`). After each step only that line differed from the text before, the value was written between single quotes because an identity that starts with a digit is not a plain scalar, and the port layer's `Board::of` read the same board each time.

**Task 1.2, a cut and a close on the memory body.** In a scratch test, a stream was opened, three bytes were written and read, and the connection's link was cut with `MemoryLink::cut`. The reader's next read was `LinkLost`. The opener finished its side and read the back direction: that read was `LinkLost` too, not the end. In a second scratch run, closing the opener's connection without finishing gave the reader `PeerClosed`, not the end. Neither end saw a clean end, so the design holds. The scratch test was not kept; `cut_after_one_message` and `the_opener_closes_without_finishing` hold the same facts through the wire.

**Task 1.3, the targets.** With the crate added, `cargo check -p conky-wire --target wasm32-unknown-unknown` and `--target wasm32-wasip2` succeed with no feature flag, and `cargo tree -p conky-wire -e features,normal` shows no `iroh` and no `tokio` feature beyond `sync`.

## Where the code differs from the outline of the design

- A frame is read whole before its route is checked, so that the first reason that holds is the one the order of the spec gives: `malformed`, `hops`, `size`, `route`. The limits `hops` and `size` are refused from the head line alone, since nothing past a head that declares them is worth reading.
- A finish that is answered by something that is neither `done` nor `refused: <reason>`, or by no line before the end of the stream, is `Error::NotAnAnswer`, a word of this layer, and not a link error. A cut, a close and the deadline are the link's error.
- `Sender::close` and `Sender::connection` exist for the scenarios of a close without a finish and of a cut made through the memory body's link.
