# Tasks

Proving command for this change: `cargo test -p conky-plug -p conky-wire` from `rust/` (both link bodies, each crate under five seconds warm). For a landing, once: the WebAssembly checks and the dependency check of 7.1, `python -m pytest -q tests/test_house.py`, and `scripts/check` in full.

Each test carries the name of the scenario it holds. No crate from outside the workspace is added: stop and report if any task seems to need one, or if a task in section 1 fails; the choice goes back to the architect. The plug comes first (section 2), green before the wire crate is begun.

## 1. Walk the unknowns by hand before building on them

- [x] 1.1 By hand, with the frontmatter module and the port layer: take the description in `design.md`, remove its `plug` line, set `plug` on the `out` entry with `set_key`, set it again to another value, and remove it; confirm after each that only that line differs, that the value is quoted, and that `Board::of` reads the same board each time. Record the result in the wire crate's README.
- [x] 1.2 In a scratch test on the memory body: open a stream, write a few bytes, cut the link with `MemoryLink::cut`; confirm that the reader's next read is the lost-link error, and that the opener's read of the back direction after it finishes its side is also an error and not the end. Then confirm that closing the opener's connection without finishing gives the reader an error and not the end. Record both in the wire crate's README; if either end sees a clean end, stop and report.
- [x] 1.3 With `conky-wire` added as an empty crate (task 3.1): the two WebAssembly checks succeed with no feature flag, and `cargo tree -p conky-wire -e features,normal` shows no `iroh` and no `tokio` feature beyond `sync`.

## 2. The plug: an output is plugged as a slot is

- [x] 2.1 `plugs.rs`: `Plugs::of` reads every `out` port and every `slot` in the standard order, each with its kind, short name, plug or empty, and default; `plug` or `default` on an `in` entry is refused, and twice on any entry; the errors say that only an output or a slot holds them.
- [x] 2.2 `rewire.rs`: `plug` and `unplug` accept an `out` port as they accept a slot; a port that is neither is refused, and the error lists the outputs and slots with their short names.
- [x] 2.3 `open.rs`: `open_slot` still opens slots only. The default's one line and `Defaulted` name the port, so an output's default can be said the same way.
- [x] 2.4 Tests to change: `a_plug_written_where_it_does_not_belong`, `a_default_that_is_not_one`, `known_over_a_link`, `a_cell_with_no_slots`, `a_port_that_is_not_a_slot` (plugging), `an_error_about_a_slot`, `the_board_does_not_see_the_plug`. Tests to add: `a_plugged_output_in_the_description` (the exact text of the spec), `outputs_before_slots`, `an_output_re_plugged`. Every other test of `conky-plug` passes unchanged, with no test removed. `cargo test -p conky-plug` passes under five seconds warm, and the README table matches the spec as changed.

## 3. The wire crate: messages and frames

- [x] 3.1 Add `rust/crates/conky-wire/` to the workspace's members: `conky-plug`, `conky-port`, `conky-cell`, `conky-link` with default features off, and `tokio` 1.54.1 with `sync` only if a wake signal is needed, as dependencies; `conky-link` with `iroh` and `tokio` with its runtime as development dependencies; the workspace's lints. Commit the change to `rust/Cargo.lock`, which gains no package but the crate itself.
- [x] 3.2 `Message` and `Hop`: a message made with a body and no hops; a hop as two plugs; the limits (1,048,576 bytes, 16 hops) as constants. Test `a_message_is_made`.
- [x] 3.3 Writing and reading a frame over the link's stream traits: the head line, the hop lines read with the plug's reader, the body; bounded line reads (32 and 196 bytes); every reason of "A frame that is not one is refused", first that holds. Unit tests for each form and each refusal.

## 4. Opening and sending

- [x] 4.1 `open`: the port checked to be an output before any dial; the plug read from the cell's current description with `Plugs::of`; a `Dial` built from the plug's `Settings`; the port's `open_from` from the output; an empty output and every failure of the plug turned into the default with the reason, as `open_slot` does.
- [x] 4.2 `send`: the limits checked before any byte is written; one hop added (the cell's identity and output, then the plug); the frame written. `finish`: the writing side finished, the answer read within the caller's deadline (at most 32 bytes), `done` as success, `refused: <reason>` as an error with the reason, anything else as the link's error; the connection closed.
- [x] 4.3 Tests on both bodies where a body is involved: `a_wire_is_opened`, `a_port_that_is_not_an_output`, `a_stopped_cell`, `an_empty_output`, `a_plugged_port_of_another_type`, `the_default_settings`, `a_body_that_is_too_long`, `a_message_on_the_stream` (the exact bytes of the spec, read by a raw answerer), `an_empty_body`, `a_wire_writes_nothing`, `an_error_about_an_output`.

## 5. Receiving

- [x] 5.1 `Receiver::new(incoming, identity)`: each frame read and checked; the last hop checked against the proven opener and the cell's own identity and input; a refusal writes `refused: <reason>`, finishes and reads no more; the end after a whole message writes `done` and finishes; a link error is passed on with its meaning.
- [x] 5.2 Tests on both bodies where a body is involved: `received_at_an_input`, `one_hop`, `hops_through_a_middle_cell`, `a_last_hop_from_someone_else`, `a_last_hop_to_another_port`, `a_message_with_no_hops`, `a_loop_is_stopped`, `a_head_that_is_not_one`, `too_many_hops_declared`, `too_large_a_body_declared`, `the_stream_ends_inside_a_message`, `three_messages_in_order`, `a_megabyte_message`, `finished_and_read`, `finished_and_refused`, `finished_and_not_answered`, `cut_after_one_message`, `the_opener_closes_without_finishing`, `re_pointed_while_a_wire_is_open`, `a_refusal_said_in_one_line`. Raw frames are written from a bare endpoint with the port's `open`.

## 6. The exit test

- [x] 6.1 `the_exit_test` on the memory body in one process and on the network body on loopback, as the spec states it: the same function run on both bodies, the same three bodies, the same hop, the end, and a finish that succeeds. Skip the network run with one line where loopback cannot be bound.
- [x] 6.2 The crate's README: what the crate is, the three commands, the results of tasks 1.1 and 1.2, and the table of which test holds which scenario. `cargo test -p conky-wire` passes under five seconds warm.

## 7. Checks, docs and landing

- [x] 7.1 `scripts/check`: add `conky-wire` to the loop that checks each layer's dependency tree for `iroh` and for `tokio` beyond `sync`, and to the `cargo check` lines for `wasm32-unknown-unknown` and `wasm32-wasip2`, so that the scenarios "The browser target", "The component target" and "No network library is brought in" are held there. Confirm the hosted Rust job in `.github/workflows/ci.yml` runs the same lines, and add them there if it does not.
- [x] 7.2 A decision record, the next number in `docs/decisions/`: an output is wired by the key `plug` on its entry, as a slot is plugged; a message is a text head line with its hop count and length, a line per hop and the body; the last hop is checked and 16 is the limit; a finish waits for `done`; the plug's `Settings` stay synchronous until the reach needs otherwise. It cites this design's prior art, and says that the forecast of 0084 held for the key's form and the first line of a stream and not for where the key may stand.
- [x] 7.3 Add the names this layer exposes to `docs/reference/vocabulary.md`, each once (`wire`, `message`, `hop`, the head line `message <hops> <length>`, the answers `done` and `refused: ` with the reasons `malformed`, `hops`, `size` and `route`), and bring the rows for `plug`, `unplug`, `replug` and `default` up to outputs. Run `python -m pytest -q tests/test_house.py` and see it pass. Add a page for the layer at `docs/primitives/wire.md` with the targets table, the table of what is left to layers 5 to 7, and what is not built. Bring `docs/primitives/plug.md` up to plugged outputs.
- [x] 7.4 Say in `docs/project/status.md` what is built and what is not: earlier hops are not checked or signed; one input per output; messages flow one way; no receipt per message; no opening again after a cut; one connection per wire; whether an input takes bytes or messages is chosen in code; two fixed limits and nothing counted; the suite is not run inside a browser or as a component. Bring the built-so-far line of the roadmap's Rust step up to date.
- [x] 7.5 Add the changelog line.
- [x] 7.6 Run `scripts/check` once, in full, for the landing.
