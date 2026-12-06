# Tasks

Proving command for this change: `cargo test -p conky-cell -p conky-port -p conky-plug` from `rust/` (both link bodies, each crate under five seconds warm). For a landing, once: the WebAssembly checks and the dependency check of 9.1, and `scripts/check` in full.

Each test carries the name of the scenario it holds. No crate from outside the workspace is added: stop and report if any task seems to need one, or if a task in section 1 fails; the choice goes back to the architect. The cell comes first (sections 2 and 3), then the port (section 4), each green before the plug crate is begun.

## 1. Walk the unknowns by hand before building on them

- [x] 1.1 In a scratch test of `conky-cell`, with the folder home on the host: write `description.md.new` beside `description.md` and rename it over; confirm the folder then holds `secret` and `description.md` only and the file holds the new bytes. Then `cargo check -p conky-cell --target wasm32-wasip2` with the rename in the folder home's code, to confirm WASI gives it. Record both results in the cell's README.
- [x] 1.2 By hand, with the frontmatter module: take the `ports` field of the description in `design.md` with its `default: none` line removed, set `plug` on the second entry, set it again to another value, and remove it; confirm after each that only that line differs from the text before, that the value of an identity starting with a digit is quoted, and that the port layer's `Board::of` reads the same board each time. Record the result in the plug crate's README.
- [x] 1.3 With `conky-plug` added as an empty crate (task 5.1): the two WebAssembly checks succeed with no feature flag, and `cargo tree -p conky-plug -e features,normal` shows no `iroh` and no `tokio` feature beyond `sync`.

## 2. The cell: a description is rewritten

- [x] 2.1 `frontmatter.rs`: one call that sets or removes one key of one entry of a block sequence, writing the value by the rule for a value, replacing an existing line of that key in place or adding it as the entry's last line, and keeping every other byte. Unit tests for each case and for an entry index that does not exist.
- [x] 2.2 `description.rs`: the same description with one further field's lines replaced; `cell`, `identity` and `name` refused; the limit and the form checked as when made.
- [x] 2.3 `home.rs`: the home's contract gains a rewrite. The memory home replaces its value. The folder home writes `description.md.new` and renames it over `description.md`; on a failure it removes the new file and returns an error that names the file and says to make the folder writable or use the memory home.
- [x] 2.4 `cell.rs` and `life.rs`: the current description is shared between the cell and its life; `Cell::rewrite(change)` holds the cell's lock across the change, refuses a new description that changes `cell`, `identity` or `name` or breaks the form or the limit, keeps it in the home, then replaces the current one; the life answers `conky/cell/1` with the description current when each stream is answered; a handle that reads the current description is lent to a layer above. `Cell::description` gives the description by value.
- [x] 2.5 `Dial { identity, addresses, within }` in the cell crate, used by `ask`, `Cell::ask` and `Cell::dial`; callers and tests brought to it.
- [x] 2.6 Tests to add, on both bodies where a body is involved: `rewritten_and_opened_again` (two processes, folder home), `a_running_cell_gives_the_rewritten_description`, `a_rewrite_that_is_refused`, `a_home_that_cannot_be_written` (rewrite; Unix host, skipped with one line elsewhere), `two_rewrites_at_once`, `rewritten_while_stopped`, `rewritten_in_a_folder`. `cargo test -p conky-cell` passes under five seconds warm, and the README table matches the spec as changed.

## 3. The cell is green again

- [x] 3.1 Every existing test of `conky-cell` passes with `Dial` and `description()` by value, with no test removed.

## 4. The port: opening from a slot, the current description

- [x] 4.1 `open.rs`: `ports_of`, `open` and `open_from` take a `Dial`; the `too_many_arguments` allowances are removed. `open_from` accepts an `out` port or a `slot` and sends that port's type; any other port is refused before a dial, and the error lists the outputs and slots.
- [x] 4.2 `answer.rs`: a refusal writes the description read through the cell's lent handle when the stream is refused, not the text kept at start. The board enforced is still the one read at start.
- [x] 4.3 Test to change: `opening_from_a_port_that_is_not_an_output` (the error lists outputs and slots). Tests to add on both bodies: `from_a_slot_to_an_input`, `a_refusal_after_a_rewrite`. `cargo test -p conky-port` passes under five seconds warm, and the README table matches the spec as changed.

## 5. The plug crate

- [x] 5.1 Add `rust/crates/conky-plug/` to the workspace's members: `conky-port`, `conky-cell`, `conky-link` with default features off, and `tokio` 1.54.1 with `sync` only if a wake signal is needed, as dependencies; `conky-link` with `iroh` and `tokio` with its runtime as development dependencies; the workspace's lints. Commit the change to `rust/Cargo.lock`, which gains no package but the crate itself.
- [x] 5.2 `Plug`: made from an identity and a port, read from and written to `<identity>/<port>`, with the errors of "Text that is not a plug". Tests `a_plug_is_made`, `a_plug_read_from_its_written_form`, `text_that_is_not_a_plug`.
- [x] 5.3 `Plugs::of`: each slot in the standard order with its short name, plug or empty, and default; every refusal of "A plug written where it does not belong". Tests `one_slot_plugged_and_one_empty`, `a_cell_with_no_slots`, `a_plug_written_where_it_does_not_belong`, `the_board_does_not_see_the_plug`, `a_slot_with_no_default_written`, `a_default_that_is_not_one`.

## 6. Plug, unplug, replug

- [x] 6.1 `plug` and `unplug` through `Cell::rewrite`: the port is checked to be a declared slot, the `plug` line set or removed with the frontmatter call of 2.1, the board checked equal before the rewrite is kept, an unplug of an empty slot rewrites nothing.
- [x] 6.2 Tests: `a_plugged_slot_in_the_description` (the exact text of the spec), `plugged_and_opened_again` (two processes, folder home), `re_plugged`, `unplugged`, `unplugging_an_empty_slot`, `a_port_that_is_not_a_slot`, `a_plug_that_does_not_fit`, `the_board_after_a_replug`, `two_slots_plugged_at_once`, `no_address_in_the_description`.

## 7. Opening a slot

- [x] 7.1 `Settings` with its default (no address, 5 seconds) and `open_slot`: the slot checked before any dial, the plug read from the current description, a `Dial` built from the settings, `open_from` from the slot, and every failure of the plug turned into `Filled::Default` with the plug and the error; an empty slot gives the default with no dial.
- [x] 7.2 The errors and the one line for a default, each saying what to do next.
- [x] 7.3 Tests on both bodies: `a_plugged_slot_is_opened`, `a_port_that_is_not_a_slot` (opening), `a_stopped_cell`, `re_pointed_while_running`, `an_empty_slot_is_opened`, `a_plugged_cell_that_is_not_running`, `a_plugged_port_of_another_type`, `a_plugged_cell_that_does_not_answer_in_time`, `the_default_settings`, `known_over_a_link`, `an_error_about_a_slot`, `a_default_said_in_one_line`.

## 8. The exit test

- [x] 8.1 `the_middleman` on the memory body and `the_middleman_across_the_link` on the network body on loopback, as the spec states them: three cells, two plugs in, one replug and one unplug out, the consumer's description byte for byte the same throughout and the source's differing only in its `plug` line. Skip the network one with one line where loopback cannot be bound.
- [x] 8.2 The crate's README: what the crate is, the three commands, the result of task 1.2, and the table of which test holds which scenario. `cargo test -p conky-plug` passes under five seconds warm.

## 9. Checks, docs and landing

- [x] 9.1 `scripts/check`: add `conky-plug` to the loop that checks each layer's dependency tree for `iroh` and for `tokio` beyond `sync`, and to the `cargo check` lines for `wasm32-unknown-unknown` and `wasm32-wasip2`. Confirm the hosted Rust job in `.github/workflows/ci.yml` runs the same lines, and add them there if it does not.
- [x] 9.2 A decision record, the next number in `docs/decisions/`: what fills a slot is a plug, an identity and a port written as the key `plug` on the slot's entry; the default `none`; a description is rewritten through its cell and kept whole in its home; a cell opens from an output or a slot; `Dial`. It cites this design's prior art and notes that the forecast of 0083 held.
- [x] 9.3 Add the names this layer exposes to `docs/reference/vocabulary.md` (`plug`, `unplug`, `replug`, `default`, `none`, `rewrite`, `Dial`, the keys `plug` and `default` of a slot's entry), and a page for the layer at `docs/primitives/plug.md` with the targets table, the table of what is left to layers 4 to 7, and what is not built. Bring `docs/primitives/cell.md` and `docs/primitives/port.md` up to the rewrite and to opening from a slot.
- [x] 9.4 Say in `docs/project/status.md` what is built and what is not: a rewrite keeps no history and is judged by no rule; a hand edit while running is read at the next open; one default, `none`; a plug names an identity, not a name; addresses come from the caller; an output is still unbound; a caller of the port crate can open from a slot by hand; the suite is not run inside a browser or as a component. Bring the built-so-far line of the roadmap's Rust step up to date.
- [x] 9.5 Add the changelog line.
- [x] 9.6 Run `scripts/check` once, in full, for the landing.
