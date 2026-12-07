# conky-wall

The wall: a cell holds cells, and every crossing of its wall goes through a socket on its board, where the holder's list lets it through and the holder passes it on with a hop. Layer 5 of the Rust core. See `docs/primitives/wall.md`, the requirements in `openspec/specs/wall/spec.md`, and the decision record of this layer. It stands on `conky-wire`, `conky-plug`, `conky-port`, `conky-cell` and `conky-link` with its network body left out, and takes no crate from outside the workspace.

```bash
cd rust
cargo test -p conky-wall                                  # both link bodies, a second or two warm
cargo check -p conky-wall --target wasm32-unknown-unknown # the browser
cargo check -p conky-wall --target wasm32-wasip2          # a component
```

## Which test holds which scenario

Tests are named after their scenario. `suite` means a function in `tests/common/suite.rs`, written once over the link's `Endpoint` and run by `tests/memory.rs` against the memory body and by `tests/network.rs` against the network body under the same name. The network tests need to bind loopback; where that fails they print one line that says so and stop. `units.rs` needs no link. Every scenario uses one board: inputs `take` and `greet`, an output `news` and wall ports `door`, `post` and `back`, all of text, and each cell is started through `conky_wall::start`.

| Scenario | Test | Where |
|---|---|---|
| A holder in its description | `a_holder_in_its_description` (the exact text of the spec, and read back) | units.rs |
| A holds field that is not one | `a_holds_field_that_is_not_one` (the five forms, each said differently) | units.rs |
| A key from a later layer in a held entry | `a_key_from_a_later_layer_in_a_held_entry` | units.rs |
| Held and let go | `held_and_let_go` (also `held_and_let_go_among_others`) | units.rs |
| Holding what is not a cell to hold | `holding_what_is_not_a_cell_to_hold` | units.rs |
| A cell outside cannot open a held cell's port | `a_cell_outside_cannot_open_a_held_cells_port` | suite |
| A cell outside cannot ask a held cell | `a_cell_outside_cannot_ask_a_held_cell` | suite |
| A held cell reaches its holder and the cells beside it | `a_held_cell_reaches_its_holder_and_the_cells_beside_it` | suite |
| A held cell cannot wire straight out | `a_held_cell_cannot_wire_straight_out` | suite |
| A cell its holder does not hold | `a_cell_its_holder_does_not_hold` | suite |
| A held cell opens a wall port of its holder | `a_held_cell_opens_a_wall_port_of_its_holder` | suite |
| A held cell at a port that does not admit it | `a_held_cell_at_a_port_that_does_not_admit_it` | suite |
| Held after the start | `held_after_the_start` | suite |
| Through the wall inward | `through_the_wall_inward` | suite |
| Through the wall outward | `through_the_wall_outward` | suite |
| Messages cross in order | `messages_cross_in_order` | suite |
| An answerer offered for a wall port | `an_answerer_offered_for_a_wall_port` | suite |
| An opener the wall does not admit | `an_opener_the_wall_does_not_admit` | suite |
| Admitted at one socket only | `admitted_at_one_socket_only` | suite |
| Admitted while running | `admitted_while_running` | suite |
| A wall port with no plug | `a_wall_port_with_no_plug` | suite |
| A held cell that is not running | `a_held_cell_that_is_not_running` | suite |
| The report of an opener not admitted | `the_report_of_an_opener_not_admitted` | suite |
| The report of a crossing that cannot go on | `the_report_of_a_crossing_that_cannot_go_on` | suite |
| Two walls deep | `two_walls_deep` | suite |
| Refused at the inner wall | `refused_at_the_inner_wall` | suite |
| A finish through two walls | `a_finish_through_two_walls` | suite |
| A finish refused further in | `a_finish_refused_further_in` | suite |
| The inner holder cannot be skipped | `the_inner_holder_cannot_be_skipped` | suite |
| The exit test | `the_exit_test` (memory body) | suite, `memory.rs` |
| The exit test across the link | `the_exit_test_across_the_link` (network body, loopback) | `network.rs` |
| The browser target | `cargo check -p conky-wall --target wasm32-unknown-unknown`, in `scripts/check` |  |
| The component target | `cargo check -p conky-wall --target wasm32-wasip2`, in `scripts/check` |  |
| No network library is brought in | the `cargo tree -p conky-wall -e features,normal` check in `scripts/check` |  |
| An error about a wall port | `an_error_about_a_wall_port` (also the error about an answerer for a wall port, in an_answerer_offered_for_a_wall_port) | suite |

Paths the scenarios do not name, held in the same suite on both bodies:

| Path | Test |
|---|---|
| `Why::NotSent`: the far cell stops after it admitted the wall, and the next message cannot be sent on | `a_far_cell_that_closes_after_admission` |
| `Why::NotFinished`: the far cell refuses the stream at its end | `a_far_cell_that_refuses_at_the_end` |
| The `hops` refusal: a message that reaches the wall with 16 hops | `a_message_at_sixteen_hops_at_a_wall` |
| `Onward::within`: a deadline ends a finish that the far cell leaves unanswered | `a_deadline_from_onward_ends_a_finish` |

`cross` sets no deadline on receive or send by default: `Onward::new` gives a deadline that never comes, and only the open and the finish on use `Onward::within` at all. An admitted opener can therefore hold a wall stream open, and the wire on with it, for as long as it likes, until the meter (layer 7) bounds it.

The scenarios of the wire that this change widens (a wire from and to a wall port, an empty wall port, a receiving end that refuses) are held in `conky-wire`; its README says which. The scenarios of the link, the cell, the port and the plug that it widens are held in their crates.

## The walks by hand (tasks 1.1 to 1.3)

**Task 1.1, the frontmatter module on the document of the design (walked by hand, 7 December).**

- `read_entries` on the `ports` field gives `admit` as one string: the identity `fc51...8025` plain (it starts with a letter), `3d40...660c` as the text inside its quotes (written quoted because it starts with a digit). A list of two identities, the first starting with a letter, is written plain with one space between; read back, it is one string of identities separated by one space.
- `set_key(under, 0, "admit", Some(two identities))` replaces the `admit` line of `door` in place; `set_key(.., None)` removes it; setting it again puts it back as the entry's last line. Only that line differs in each case, and setting the one identity again gives back the original lines byte for byte.
- `read_entries` on `holds` gives `identity` as the text inside the quotes. `Description::with_field("holds", ...)` with a second entry added, then with the first removed: every other byte is kept (ports, plugs, admits), the results are 672 and 593 bytes, within 4096.
- Result: all as the design says. Nothing needs the frontmatter module widened.

**Task 1.2, where the dial list's check goes (walked on the link, both bodies).** Both bodies call `Settings::dialling().check(&identity)` as the first thing in `dial` after the closed check and before the address check (`memory.rs`, `network.rs`), and `Dialling` lives in `settings.rs`, which both bodies share. No `iroh` type is touched. A dial to an identity not on the list returns `Error::NotDialable` before anything is sent, on both bodies alike; `a_listed_identity_is_dialled`, `an_unlisted_identity_is_not_dialled` and `any_identity_by_default` run on both.

**Task 1.3, a crossing through a middle cell (the wire as it is).** The wire's test `hops_through_a_middle_cell` (memory and network bodies) is the walk: `src` sends to `mid/take`; `mid`'s answerer sends each message on from its own output `news`. The far cell sees `[src -> mid/take, mid/news -> dst/take]`, the middle cell saw only the first hop. The receiver at the far cell passes the message only because its last hop runs from the opener (the middle cell) to itself (`Receiver::route`). Two hops for one crossing, one added at the socket, exactly as the design says.

## Where the code differs from the outline of the design

- **`done` is held back until the wire on has been finished.** The design has the receiving end write `done` at the end of the stream and the wall finish the wire on after, so that a failure further in after `done` is not carried back. On the network body that cut crossings short: an opener closes its connection when it has read `done`, which ends what answers on that connection while the wall still has bytes in flight on its wire on, and a crossing two walls deep lost its message. The wall now takes the stream with `Receiver::holding_done`, and writes `done` to its opener only when its own finish succeeded, and `refused: wall` (with a report) when it did not. An opener's finish through a wall port therefore says that what lies beyond took every message, to any depth. The wire gained `Receiver::holding_done` and `Receiver::done` for it; a receiving end that does not use them behaves as before.
- `Answerers::ports` was added to `conky-port`, so that the wall can see which ports a caller gave an answerer for before it adds its own.
- `start` takes the caller's report as an `Option`, and `Onward` takes a source of deadlines with `Onward::within`; with none, a deadline never comes.
- A failure to open the wire on at all (an error, not a default) is reported as `Why::NotSent` with no plug.
