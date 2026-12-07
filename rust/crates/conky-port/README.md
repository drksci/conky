# conky-port

The port: a cell's board of named, typed sockets, declared in its description and held at its edge. Layer 2 of the Rust core. See `docs/primitives/port.md`, the requirements in `openspec/specs/port/spec.md`, and decision 0083. It stands on `conky-cell` and on `conky-link` with its network body left out.

```bash
cd rust
cargo test -p conky-port                                  # both link bodies, about a second warm
cargo check -p conky-port --target wasm32-unknown-unknown # the browser
cargo check -p conky-port --target wasm32-wasip2          # a component
```

## Which test holds which scenario

Tests are named after their scenario. `suite` means a function in `tests/common/suite.rs`, written once over the link's `Endpoint` and run by `tests/memory.rs` against the memory body and by `tests/network.rs` against the network body under the same name. The network tests need to bind loopback; where that fails they print one line that says so and stop. `units.rs` needs no link.

| Scenario | Test | Where |
|---|---|---|
| A port is made | `a_port_is_made` | `units.rs` |
| A port that is not one | `a_port_that_is_not_one` | `units.rs` |
| A wall port is made | `a_wall_port_is_made` | `units.rs` |
| Labels that differ | `labels_that_differ` | suite |
| Bytes that are not the type | `bytes_that_are_not_the_type` | suite |
| The standard order and the short names | `the_standard_order_and_the_short_names` | `units.rs` |
| Two ports with one name | `two_ports_with_one_name` | `units.rs` |
| Wall ports come last | `wall_ports_come_last` | `units.rs` |
| An input in the description with its list | `an_input_in_the_description_with_its_list` | `units.rs` |
| An admit that is not one | `an_admit_that_is_not_one` | `units.rs` |
| Admitted and turned away | `admitted_and_turned_away` | `units.rs` |
| Admitting a port that takes nothing in | `admitting_a_port_that_takes_nothing_in` | `units.rs` |
| A cell is made with a board | `a_cell_is_made_with_a_board` (the exact text of the spec) | `units.rs` |
| A type that needs quotes | `a_type_that_needs_quotes` | `units.rs` |
| A ports field that is not a board | `a_ports_field_that_is_not_a_board` (a key given twice is not YAML, and is refused where the description is read) | `units.rs` |
| A board that does not fit | `a_board_that_does_not_fit` | `units.rs` |
| The board comes back from the home | `the_board_comes_back_from_the_home` (a folder home, one process), `the_board_comes_back_in_another_process` (a second process) | `units.rs`, `network.rs` |
| A description with no ports field | `a_description_with_no_ports_field` | `units.rs` |
| A key from a later layer | `a_key_from_a_later_layer` | `units.rs` |
| A cell lists its ports to another cell | `a_cell_lists_its_ports_to_another_cell` (two processes) | `network.rs` |
| The same listing on the memory body | `the_same_listing_on_the_memory_body` (run on both bodies) | suite |
| A cell that declares no ports | `a_cell_that_declares_no_ports` | suite |
| A listing that is not a board | `a_listing_that_is_not_a_board` | suite |
| An answerer for a declared input | `an_answerer_for_a_declared_input` | suite |
| An answerer for a port the board does not declare | `an_answerer_for_a_port_the_board_does_not_declare` | suite |
| An input with no answerer | `an_input_with_no_answerer` | suite |
| A wall port is answered as an input is | `a_wall_port_is_answered_as_an_input_is` | suite |
| A wall port with no answerer | `a_wall_port_with_no_answerer` | suite |
| An input with no list | `an_input_with_no_list` | suite |
| A stream is opened and answered | `a_stream_is_opened_and_answered` (a bare endpoint names the type itself) | suite |
| An opener that does not wait | `an_opener_that_does_not_wait` | suite |
| The same exchange over both bodies | `the_same_exchange_over_both_bodies` (the bytes on the link, run on both) | suite |
| A megabyte through a port | `a_megabyte_through_a_port` | suite |
| A port the cell does not have | `a_port_the_cell_does_not_have` | suite |
| The wrong type | `the_wrong_type` | suite |
| A port that takes nothing in | `a_port_that_takes_nothing_in` | suite |
| A first line that is not one | `a_first_line_that_is_not_one` | suite |
| The board comes back with the refusal | `the_board_comes_back_with_the_refusal` | suite |
| An opener the port does not admit | `an_opener_the_port_does_not_admit` (the refusal names the identities the entry admits) | suite |
| Admitted while running | `admitted_while_running` | suite |
| A refusal reported | `a_refusal_reported` | suite |
| A refusal that names another identity | `a_refusal_that_names_another_identity` | suite |
| An answer that is neither | `an_answer_that_is_neither` (the answer is held open at 33 bytes, so an opener that read more would miss its deadline) | suite |
| A label that is not a port | `a_label_that_is_not_a_port` | suite |
| Bytes behind a refused first line | `bytes_behind_a_refused_first_line` | suite |
| Each answerer gets its own streams | `each_answerer_gets_its_own_streams` | suite |
| An opener that is not admitted | `an_opener_that_is_not_admitted` | suite |
| From an output to an input | `from_an_output_to_an_input` | suite |
| From a slot to an input | `from_a_slot_to_an_input` (the slot's type is the type sent: a stream from a slot of another type is refused with `type`) | suite |
| From a wall port to an input | `from_a_wall_port_to_an_input` | suite |
| Opening from a port that is not an output | `opening_from_a_port_that_is_not_an_output` (no address is given, so a dial would fail differently; the error lists the outputs and slots) | suite |
| An output of another type | `an_output_of_another_type` | suite |
| Opening from a stopped cell | `opening_from_a_stopped_cell` | suite |
| A bare endpoint opens a port | `a_stream_is_opened_and_answered` | suite |
| A stalled opener and a second one | `a_stalled_opener_and_a_second_one` | `memory.rs` |
| Two streams on one connection | `two_streams_on_one_connection` | suite |
| Cut in the middle of a port's stream | `cut_in_the_middle_of_a_ports_stream` | `memory.rs` |
| An endpoint that has no board | `an_endpoint_that_has_no_board` | suite |
| The browser target | `cargo check -p conky-port --target wasm32-unknown-unknown`, in `scripts/check` | |
| The component target | `cargo check -p conky-port --target wasm32-wasip2`, in `scripts/check` | |
| No network library is brought in | the `cargo tree -p conky-port -e features,normal` check in `scripts/check` | |
| An error after a refusal | `an_error_after_a_refusal` | suite |
| A refusal after a rewrite | `a_refusal_after_a_rewrite` (the bytes after `refused: unknown` are the rewritten description and equal what `conky/cell/1` gives; the board is unchanged) | suite |

Other tests: `the_limits_are_constants` holds the 32 streams and the 98 bytes of a first line, and `the_thirty_third_stream_waits_for_a_place` holds the 32 streams of a connection on the memory body.

## The first check with the reference

A description with a `ports` field and a body, written by `conky-cell`'s rule, was read by the reference's page reader (`conky.page.parse`). `identity`, `name` and each port's `name`, `kind` and `type` came back as text, and the values `'true'`, `'7 of 9'`, `'it''s: me'` and `'wasi:http/handler@0.2.0'` came back as the text inside the quotes.
