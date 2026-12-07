# Tasks

Proving command for this change, from `rust/`: `cargo test -p conky-room && cargo test -p conky-room --features wasmtime && cargo test -p conky-wire` (both link bodies, each under five seconds warm). For a landing, once: the WebAssembly checks and the dependency check of 8.1, `python -m pytest -q tests/test_house.py`, and `scripts/check` in full.

Each test carries the name of the scenario it holds. No crate from outside the workspace is added but `wasmtime` and `sha2` as `design.md` lists them, and neither is added before the maintainer approves it: stop and report if a task seems to need another, or if a task in section 1 fails; the choice goes back to the architect. The wire comes first (section 2) and stays green, with every existing test keeping its name.

## 1. Walk the unknowns by hand before building on them

- [x] 1.1 Add `wasmtime` 51.0.1 to a scratch crate with default features off and `runtime`, `cranelift`, `component-model` and `async`. Record the number of packages it adds to the lock file and the cold build time for the host. Confirm that the scratch crate without the feature builds for `wasm32-unknown-unknown` and `wasm32-wasip2` and that its tree then holds no `wasmtime`. Tripwire: it does not build for the host, or needs a feature beyond these.
- [x] 1.2 By hand, with `bindgen!` over `wit/room.wit` as `design.md` gives it: a WAT component that imports `board`, `wasi:filesystem/preopens@0.2.0` with `get-directories` and `wasi:io/streams@0.2.0` with its `output-stream` resource, and exports `take`. Define `board`, then `define_unknown_imports_as_traps`; confirm the component instantiates, `take` runs, and a call to `get-directories` traps with an error that names the fully qualified import. Record the error's text in the crate's README. Tripwire: a resource-bearing import is not stubbed.
- [x] 1.3 By hand: a WAT component whose `take` loops for ever, in a store with fuel at its most and a yield every 10,000 units, its call driven inside a future polled on a current-thread runtime beside a stop signal; confirm the stop is reached, dropping the call returns, and the futures involved are `Send` so a cell's life can hold them. Record whether the generated async host bindings give `Send` futures and, if not, how the call is held. Tripwire: a looping call cannot be dropped without a thread or a clock.
- [x] 1.4 Build the C fixture: `echo.c` with bindings from `wit-bindgen-cli` for the world `cell`, compiled by the WASI SDK for `wasm32-wasip2` as a reactor; `take` sends its body on `news`, `file` calls `fopen` on any path. Record the tool versions in `build.sh`, the size (tripwire: 2 MB), the digest, and the list of its imports in the README. Confirm by hand, with 1.2's linker, that it instantiates, echoes, and traps at `file` naming an import of `wasi:filesystem`. Tripwire: it calls a WASI import before its first message.

## 2. The wire: the reason `room`

- [x] 2.1 `error.rs`: the reason `room`, written and read back as `refused: room`, with its one line saying the program half of the receiving cell refused the message or was stopped, and to read the report of the cell that started it. The public refusal of `receive.rs` accepts it.
- [x] 2.2 Test on the memory body: `refused_by_a_room`. `cargo test -p conky-wire` passes under five seconds warm, and the README table has its line.

## 3. The room crate: documents and rewrites

- [x] 3.1 Add `rust/crates/conky-room/` to the workspace's members: the five crates below and `conky-link` with default features off as dependencies, `sha2` with default features off, `tokio` 1.54.1 with `sync`, and `wasmtime` optional behind the feature `wasmtime` (off by default, host only), with `wat` in development only; `conky-link` with `iroh` and `tokio` with its runtime as development dependencies; the workspace's lints. Commit the change to `rust/Cargo.lock`. Confirm at once the two WebAssembly checks and that `cargo tree -p conky-room -e features,normal` shows no `wasmtime`, no `iroh` and no `tokio` feature beyond `sync`.
- [x] 3.2 `wit/room.wit`, exactly as `design.md` gives it.
- [x] 3.3 `Program::of` and `Program::digest_of`: `program` and `answers` read with every refusal of "A cell names its program half in its description". `name`, through `Cell::rewrite`, as "Naming a program rewrites the description" says.
- [x] 3.4 `Rooms::of` and `Rooms::default`: `rooms` read with every refusal of its requirement, unknown keys of an entry skipped, a kind not built here skipped and said; the default is every kind this build has.
- [x] 3.5 `Room`, `Kind` and `Said`, each line saying what to do where there is something to do.
- [x] 3.6 Tests in `tests/units.rs`: `a_program_named_in_a_description` (the exact text of the spec), `a_program_field_that_is_not_one`, `no_program_named`, `named_and_named_again`, `a_machine_that_offers_components`, `a_kind_from_a_later_layer`, `a_rooms_field_that_is_not_one`, `no_document` (with the feature).

## 4. The room crate: starting with no engine, and the starter's code

- [x] 4.1 `start`: the program read; answerers refused for a cell that names one; with no program, the wall's start with the answerers handed in, and the room `unconfined`; with a program and no bytes, no kind this build runs, or no engine, the wall's start with no answerers, and the room `none` with its reason; the report handed the room.
- [x] 4.2 Tests: `the_starter_s_own_code`, `answerers_for_a_cell_in_a_room`, `no_bytes_handed_in`, `a_machine_that_offers_no_component_room` (suite); `a_build_with_no_engine` in `tests/no_engine.rs`, compiled only without the feature.

## 5. The room crate: the component room

- [x] 5.1 Behind the feature: the digest checked; the engine made with the component model, async calls and fuel on, in one function; the component compiled and pre-instantiated against a linker that defines `board` and then traps every unknown import; a store with the most fuel and a yield every 10,000 units; the instance.
- [x] 5.2 `board`: `describe` from the cell's current description; `send` checks that the port is an output (else the error lists the outputs), refuses a plug that names the cell's own identity at once, opens a wire with the plug settings and deadlines in `onward`, sends one message, finishes, and gives the default and its reason, or the finish's error, as the error's text.
- [x] 5.3 The answerer at each `in` port, in the order of `design.md`: the stream taken as a wire holding `done`; each message handed to `take` under the cell's one lock; `done` after the last; an error refuses with `room` and is reported with the input, the opener and the text; a trap refuses with `room`, is reported with its reason (the import's name when it is one), and stops the cell.
- [x] 5.4 Tests in the suite, each with an inline WAT component: `a_component_that_does_not_answer_the_interface`, `bytes_that_are_not_the_program`, `a_message_taken_and_sent_on`, `messages_taken_in_order`, `the_hops_a_message_took_are_handed_in`, `a_send_on_an_empty_output`, `a_send_on_a_port_that_is_not_an_output`, `a_send_to_its_own_cell`, `a_program_half_that_describes_itself`, `a_component_that_tries_to_read_a_file`, `a_component_that_tries_to_open_a_socket`, `a_component_that_imports_what_it_never_calls`, `a_message_refused_by_the_program_half`, `a_trap`, `a_program_half_in_a_loop`, `a_component_room`, `a_held_program_half_cannot_send_straight_out`, `a_held_program_half_through_its_holder_s_wall`, `an_error_about_the_program_s_bytes`.
- [x] 5.5 `a_guest_written_in_c`, with the fixture of 1.4.

## 6. The exit test

- [x] 6.1 `the_exit_test` on the memory body in one process and on the network body on loopback, as the spec states it: the same function on both bodies. Skip the network run with one line where loopback cannot be bound.
- [x] 6.2 The crate's README: what the crate is, the commands (with and without the feature, and the two WebAssembly checks), the results of tasks 1.1 to 1.4, the fixture's digest and how to rebuild it, and the table of which test holds which scenario. `cargo test -p conky-room --features wasmtime` passes under five seconds warm.

## 7. Docs

- [x] 7.1 A decision record, the next number in `docs/decisions/`: a cell's program half is named on its page by `program` (an OCI-form SHA-256 digest) and `answers` (`conky:room/cell@0.1.0`); a machine's local document offers rooms in `rooms`; the one interface, its imports and exports mapped to the board; nothing but the board given and every other import a trap that stops the cell; fuel on with a yield every 10,000 units; the room used said as `component`, `unconfined` or `none`; what cannot run lowers the result; the engine behind the feature `wasmtime`; `wasmtime-wasi` not taken until a grant; native programs a second change of this layer. It cites this design's prior art, and says that the forecast of 0086 held and the wire gained the reason `room`.
- [x] 7.2 Add the names this layer exposes to `docs/reference/vocabulary.md`, each once (`room` as the plain word, the fields `program`, `answers` and `rooms`, the kinds `component`, `unconfined` and `none`, the interface `conky:room/cell@0.1.0` with `describe`, `send` and `take`, the wire reason `room`, the feature `wasmtime`), and bring the rows for `description`, `answerer` and `refused: <reason>` up to them. Run `python -m pytest -q tests/test_house.py` and see it pass. Add `docs/primitives/room.md` with both documents' examples, the interface, the mapping table, the targets table, the table of what is left to later layers, and what is not built. Bring the wire's page up to the delta.
- [x] 7.3 Say in `docs/project/status.md` what is built and what is not: nothing is counted and a component's memory is bounded only by the engine's default; no grant of a folder, host, clock or randomness; native programs not built; the browser's own engine not used, so a program half does not run on either WebAssembly target; the room used is kept nowhere; a compiled component is not cached; the suite is not run inside a browser or as a component. Bring the built-so-far line of the roadmap's Rust step up to date.
- [x] 7.4 Add the changelog line.

## 8. Checks and landing

- [x] 8.1 `scripts/check`: add `conky-room` to the loop that checks each layer's dependency tree for `iroh` and for `tokio` beyond `sync`, with `wasmtime` also absent; to the `cargo check` lines for `wasm32-unknown-unknown` and `wasm32-wasip2`; and one `cargo test -p conky-room --features wasmtime`, so that "The browser target", "The component target" and "No engine or network library is brought in" are held there. Confirm the hosted Rust job in `.github/workflows/ci.yml` runs the same lines and caches the build, and add them if it does not. (Done: the job runs `scripts/check`, so it runs the same lines; the workflow has no build cache for any layer, and none is added here. `scripts/check` also lints the crate with the feature on.)
- [x] 8.2 Run `scripts/check` once, in full, for the landing.
