# conky-room

Layer 6 of the Rust core: the room. A cell's program half is named on its page by `program` (the digest of a component's bytes) and `answers` (`conky:room/cell@0.1.0`), and a machine's local document offers rooms in `rooms`. This is parts 1 and 2 of the change `add-room-layer`: the documents, the rewrites, the wire's new reason, a start that needs no engine, and the component room, which runs a program half in WebAssembly behind the feature `wasmtime` (off by default, host only). The engine is Wasmtime 51.0.1 with the component model, async calls and fuel; the board is the only import a program half is given, and every other import traps and stops the cell.

`wit/room.wit` is the interface. In WIT `from` is a keyword, so the hop's field is written `%from`; the component's field is named `from`.

## Commands

From `rust/`:

```text
cargo test -p conky-room                      # no engine: the documents, the starts, the no-engine build
cargo test -p conky-room --features wasmtime  # the component room, on both link bodies
cargo check -p conky-room --target wasm32-unknown-unknown
cargo check -p conky-room --target wasm32-wasip2
cargo tree -p conky-room -e features,normal
```

The last shows no `wasmtime`, no `iroh` and no `tokio` feature beyond `sync`. The suite with the engine runs in about a second warm; a cold build of Wasmtime takes under a minute. The tests that need the engine are in `tests/component_memory.rs` and `tests/component_network.rs`, compiled only with the feature.

## Which test holds which scenario

| Scenario | Test | Where |
|---|---|---|
| A program named in a description | `a_program_named_in_a_description` | `units.rs` |
| A program field that is not one | `a_program_field_that_is_not_one` | `units.rs` |
| No program named | `no_program_named` | `units.rs` |
| Named and named again | `named_and_named_again` | `units.rs` |
| A machine that offers components | `a_machine_that_offers_components` | `units.rs` |
| A kind from a later layer | `a_kind_from_a_later_layer` | `units.rs` |
| A rooms field that is not one | `a_rooms_field_that_is_not_one` | `units.rs` |
| No document | `no_document` (the offered rooms depend on the feature) | `units.rs` |
| The starter's own code | `the_starter_s_own_code` | suite |
| Answerers for a cell in a room | `answerers_for_a_cell_in_a_room` | suite |
| No bytes handed in | `no_bytes_handed_in` | suite |
| A machine that offers no component room | `a_machine_that_offers_no_component_room` (a build with no engine says so first) | suite |
| A build with no engine | `a_build_with_no_engine`, compiled only without the feature | `no_engine.rs` |
| A component that does not answer the interface | `a_component_that_does_not_answer_the_interface` | suite (feature) |
| Bytes that are not the program | `bytes_that_are_not_the_program` | suite (feature) |
| A message taken and sent on | `a_message_taken_and_sent_on` | suite (feature) |
| Messages taken in order | `messages_taken_in_order` | suite (feature) |
| The hops a message took are handed in | `the_hops_a_message_took_are_handed_in` | suite (feature) |
| A send on an empty output | `a_send_on_an_empty_output` | suite (feature) |
| A send on a port that is not an output | `a_send_on_a_port_that_is_not_an_output` | suite (feature) |
| A send to its own cell | `a_send_to_its_own_cell` | suite (feature) |
| A program half that describes itself | `a_program_half_that_describes_itself` | suite (feature) |
| A component that tries to read a file | `a_component_that_tries_to_read_a_file` | suite (feature) |
| A component that tries to open a socket | `a_component_that_tries_to_open_a_socket` | suite (feature) |
| A component that imports what it never calls | `a_component_that_imports_what_it_never_calls` | suite (feature) |
| A message refused by the program half | `a_message_refused_by_the_program_half` | suite (feature) |
| A trap | `a_trap` | suite (feature) |
| A program half in a loop | `a_program_half_in_a_loop` | suite (feature) |
| A component room | `a_component_room` | suite (feature) |
| A held program half cannot send straight out | `a_held_program_half_cannot_send_straight_out` | suite (feature) |
| A held program half through its holder's wall | `a_held_program_half_through_its_holder_s_wall` | suite (feature) |
| A guest written in C | `a_guest_written_in_c` | suite (feature) |
| The exit test | `the_exit_test`, the same function on the memory body and on the network body on loopback | suite (feature) |
| An error about the program's bytes | `an_error_about_the_program_s_bytes` | suite (feature) |
| The browser target, the component target | `cargo check -p conky-room --target wasm32-unknown-unknown`, `--target wasm32-wasip2` | the commands above |
| No engine or network library is brought in | `cargo tree -p conky-room -e features,normal` | the command above |
| The wire's `refused: room` | `refused_by_a_room` | `conky-wire` suite |

The suite is `tests/common/suite.rs` and, with the engine, `tests/common/component.rs`, run on the memory body by `memory.rs` and `component_memory.rs` and on the network body on loopback by `network.rs` and `component_network.rs`. The test guests are components in the text format in `tests/common/guest.rs`, turned into bytes by the `wat` crate, a development dependency only.

## The walks by hand

See `openspec/changes/add-room-layer/walks.md`. The text of the error a trapped unknown import gives (task 1.2):

```text
unknown import: `wasi:filesystem/preopens@0.2.0#get-directories` has not been defined
```

## The C fixture (task 1.4)

`tests/fixtures/echo-c.wasm` is a program half written in C, from `tests/fixtures/echo.c`, rebuilt by `sh tests/fixtures/build.sh`, which records the commands and the tool versions (clang 18.1.3 and wasm-ld 18.1.3 from the system, wasm-tools 1.264.0 installed as a developer tool with `cargo install wasm-tools --locked`, which no crate depends on).

- Size: 2,550 bytes (the limit is 2 MB).
- Digest: `sha256:b58333a3303f95f67050090a382fed23a7d899cb2116b8c0db87c9d268692627`. A second build gave the same digest.
- Imports: `conky:room/board@0.1.0` (`send`, and the type `hop`) and `wasi:filesystem/preopens@0.2.0` (`get-directories`). It exports `take`.
- On `take` it sends each body on `news`; on `file` it calls the filesystem import, which the room traps.

Differences from the plan, because the WASI SDK could not be fetched where this was built: the C has no C library, so `file` calls the filesystem import directly, in place of `fopen` reaching it through a standard library; the bindings are written by hand in the canonical ABI, not generated by `wit-bindgen-cli`; and the import's type in `tests/fixtures/wit/deps/wasi-filesystem/preopens.wit` is the simplest that works (`func() -> list<u8>`), not the real interface's. The room traps by the import's name, which is what the test holds. A rebuild with the WASI SDK and `wit-bindgen-cli` is a better fixture and changes nothing in the room.

## What the engine's room does and does not do

- The engine is made in one function; the component is compiled, its imports checked against a linker that defines the board and then makes every other import a trap, and instantiated in a store with the most fuel and a yield every 10,000 units.
- A trap's error names the import as `interface#function`, for example ``unknown import: `wasi:filesystem/preopens@0.2.0#get-directories` has not been defined``.
- One call at a time for the cell, by a small lock of the crate's own (`src/component/engine/lock.rs`), because `tokio` is not a dependency of this part; it is a stand-in for `tokio::sync::Mutex` that can be replaced when `tokio` with `sync` is approved for this crate.

## Not built yet

The decision record and the docs, the changelog line, and the checks in `scripts/check` and the hosted job, which are the later parts of the change.
