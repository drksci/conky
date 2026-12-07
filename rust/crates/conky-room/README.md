# conky-room

Layer 6 of the Rust core: the room. A cell's program half is named on its page by `program` (the digest of a component's bytes) and `answers` (`conky:room/cell@0.1.0`), and a machine's local document offers rooms in `rooms`. This is part 1 of the change `add-room-layer`: the documents, the rewrites, the wire's new reason, and a start that needs no engine. The component room, which runs a program half in WebAssembly behind the feature `wasmtime`, is not built yet: with the feature on, a program that could run is said to be `none` and not built yet.

`wit/room.wit` is the interface. In WIT `from` is a keyword, so the hop's field is written `%from`; the component's field is named `from`.

## Commands

From `rust/`:

```text
cargo test -p conky-room
cargo test -p conky-room --features wasmtime
cargo check -p conky-room --target wasm32-unknown-unknown
cargo check -p conky-room --target wasm32-wasip2
cargo tree -p conky-room -e features,normal
```

The last shows no `wasmtime`, no `iroh` and no `tokio` feature beyond `sync`.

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
| The wire's `refused: room` | `refused_by_a_room` | `conky-wire` suite |

The suite is `tests/common/suite.rs`, run on the memory body by `memory.rs` and on the network body on loopback by `network.rs`.

## The walks by hand

See `openspec/changes/add-room-layer/walks.md`. The text of the error a trapped unknown import gives (task 1.2):

```text
unknown import: `wasi:filesystem/preopens@0.2.0#get-directories` has not been defined
```

## Not built yet

The component room, `board`, the answerers at each input, fuel and the yield, the C fixture, the exit test, the decision record and the docs, all of which are later parts of the change.
