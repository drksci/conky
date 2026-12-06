# conky-plug

The plug: what fills a cell's slot, a name written on the slot's entry in the cell's own description. Layer 3 of the Rust core. See `docs/primitives/plug.md`, the requirements in `openspec/specs/plug/spec.md`, and decision 0084. It stands on `conky-port`, `conky-cell` and `conky-link` with its network body left out, and takes no crate from outside the workspace.

```bash
cd rust
cargo test -p conky-plug                                  # both link bodies, a few seconds warm
cargo check -p conky-plug --target wasm32-unknown-unknown # the browser
cargo check -p conky-plug --target wasm32-wasip2          # a component
```

## Which test holds which scenario

Tests are named after their scenario. `suite` means a function in `tests/common/suite.rs`, written once over the link's `Endpoint` and run by `tests/memory.rs` against the memory body and by `tests/network.rs` against the network body under the same name. The network tests need to bind loopback; where that fails they print one line that says so and stop. `units.rs` and `rewire.rs` need no link.

| Scenario | Test | Where |
|---|---|---|
| A plug is made | `a_plug_is_made` | `units.rs` |
| A plug read from its written form | `a_plug_read_from_its_written_form` | `units.rs` |
| Text that is not a plug | `text_that_is_not_a_plug` (each of the five cases, the part named and the sentence of what a plug is) | `units.rs` |
| A plugged slot in the description | `a_plugged_slot_in_the_description` (the exact thirteen lines of the spec) | `rewire.rs` |
| The board does not see the plug | `the_board_does_not_see_the_plug` | `units.rs` |
| A plug written where it does not belong | `a_plug_written_where_it_does_not_belong` (on an `in` entry, on an `out` entry, and two values that are not plugs); `a_plug_written_twice_is_not_a_description` (a key given twice is not YAML, so the cell layer refuses the document and no description holds it) | `units.rs` |
| A slot with no default written | `a_slot_with_no_default_written` | `units.rs` |
| A default that is not one | `a_default_that_is_not_one` (`default: local`; the second case of the spec is the key twice, which is the refusal above) | `units.rs` |
| One slot plugged and one empty | `one_slot_plugged_and_one_empty` | `units.rs` |
| Known over a link | `known_over_a_link` | suite |
| A cell with no slots | `a_cell_with_no_slots` | `units.rs` |
| Re-plugged | `re_plugged` | `rewire.rs` |
| Unplugged | `unplugged` | `rewire.rs` |
| Unplugging an empty slot | `unplugging_an_empty_slot` (the home is not asked: a folder in the way of the new file would fail a rewrite) | `rewire.rs` |
| A port that is not a slot (plugging) | `a_port_that_is_not_a_slot` | `rewire.rs` |
| A plug that does not fit | `a_plug_that_does_not_fit` | `rewire.rs` |
| Plugged and opened again | `plugged_and_opened_again` (a second process opens the folder) | `rewire.rs` |
| The board after a replug | `the_board_after_a_replug` | `rewire.rs` |
| Two slots plugged at once | `two_slots_plugged_at_once` (two threads at a barrier) | `rewire.rs` |
| A plugged slot is opened | `a_plugged_slot_is_opened` | suite |
| A port that is not a slot (opening) | `a_port_that_is_not_a_slot` (no address was asked for, so no dial was made) | suite |
| A stopped cell | `a_stopped_cell` | suite |
| Re-pointed while running | `re_pointed_while_running` | suite |
| An empty slot is opened | `an_empty_slot_is_opened` | suite |
| A plugged cell that is not running | `a_plugged_cell_that_is_not_running` | suite |
| A plugged port of another type | `a_plugged_port_of_another_type` | suite |
| A plugged cell that does not answer in time | `a_plugged_cell_that_does_not_answer_in_time` (a cell started and not driven) | suite |
| No address in the description | `no_address_in_the_description` | suite |
| The default settings | `the_default_settings` | suite |
| The middleman | `the_middleman` (memory body) | suite, `memory.rs` |
| The middleman across the link | `the_middleman_across_the_link` (network body, loopback) | `network.rs` |
| The browser target | `cargo check -p conky-plug --target wasm32-unknown-unknown`, in `scripts/check` | |
| The component target | `cargo check -p conky-plug --target wasm32-wasip2`, in `scripts/check` | |
| No network library is brought in | the `cargo tree -p conky-plug -e features,normal` check in `scripts/check` | |
| An error about a slot | `an_error_about_a_slot` | suite |
| A default said in one line | `a_default_said_in_one_line` | suite |

## The first walk by hand (task 1.2)

The `ports` field of the description in the design, with its `default: none` line removed, was given a `plug` on its second entry, a second value, and then no `plug`, by `frontmatter::set_key` (`a_key_is_added_as_the_last_line_of_its_entry`, `a_key_is_replaced_where_it_stands` and `a_key_is_removed_and_the_rest_kept` in `conky-cell`, and `the_board_after_a_replug` here). After each step only that line differed from the text before, an identity that starts with a digit was written between single quotes, and the port layer's `Board::of` read the same board. One finding: a key given twice in an entry is not YAML, so `Description::from_text` refuses it before the plugs can be read.
