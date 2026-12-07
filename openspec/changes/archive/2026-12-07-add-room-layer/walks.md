# Walks by hand (section 1)

Done on 7 December 2026 in a scratch crate outside the repository, `wasmtime` 51.0.1 with default features off and `runtime`, `cranelift`, `component-model` and `async`, Rust 1.97.0, one Linux x86_64 host.

## 1.1 The engine builds, and stays out of the default tree

- Cold debug build for the host, `cargo build --features wasmtime`: 44.7 s wall clock (2 min 20 s of CPU).
- Packages: the scratch lock file held 127 packages; the normal tree with the feature is 120 lines and, without it, one. In the workspace's `rust/Cargo.lock`, adding `conky-room` with the optional `wasmtime` adds 65 packages besides `conky-room` itself (a second `sha2`, 0.10.9, among them, brought by Wasmtime; the one the crate uses is 0.11.3, already in the lock). None of them is in the default tree.
- Without the feature the scratch crate checks for `wasm32-unknown-unknown` and `wasm32-wasip2`, and `cargo tree -e features,normal` holds no `wasmtime`.
- No feature beyond the four was needed. The `wat` feature of `wasmtime` was added for the walks as a development dependency.

## 1.2 Unknown imports trap, and the trap names the import

`bindgen!` over `wit/room.wit` with `imports: { default: async }` and `exports: { default: async }`, `board::add_to_linker`, then `define_unknown_imports_as_traps`, in a WAT component that imports `board`, `wasi:filesystem/preopens@0.2.0` (`get-directories`) and `wasi:io/streams@0.2.0` (the resource `output-stream` and a function returning an owned one) and exports `take`. It instantiated, `take` ran for a port that called nothing, and the two calls trapped. The error text, by `{:#}`:

```text
unknown import: `wasi:filesystem/preopens@0.2.0#get-directories` has not been defined
unknown import: `wasi:io/streams@0.2.0#make` has not been defined
```

The resource-bearing import was stubbed, so the tripwire did not fire. After a trap the instance cannot be entered again (`wasm trap: cannot enter component instance`), which is what "stops the cell" and "a fresh instance at the next start" rely on. The import's name is written `interface#function`.

One difference from `design.md`: `from` is a keyword in WIT, so the record is written with `%from: string`. The component's field is still named `from`, as the spec says.

## 1.3 A looping call is stopped without a thread or a clock

A component whose `take` loops for ever, in a store with `u64::MAX` fuel and `fuel_async_yield_interval(Some(10_000))`, its call in a future polled on a current-thread Tokio runtime beside a spawned task that sends a stop signal: the stop was reached, dropping the call returned, and no thread or timer was used. The future of the generated async export (`call_take`) is `Send` (checked by a function bound `T: Send` on the future), provided the store's data is `Send`, so a cell's life can hold it. The store was usable after the drop in the walk, but the design never reuses it.

## 1.4 The C fixture, built with the system toolchain

The WASI SDK could not be fetched, so the guest is freestanding C built with `/usr/bin/clang --target=wasm32 -nostdlib -fno-builtin` and `/usr/bin/wasm-ld --no-entry`, turned into a component with `wasm-tools component embed` and `component new` (wasm-tools 1.264.0, installed as a developer tool). The C is `tests/fixtures/echo.c`, the commands and versions are in `tests/fixtures/build.sh`, and the component is `tests/fixtures/echo-c.wasm`: 2,550 bytes, `sha256:b58333a3303f95f67050090a382fed23a7d899cb2116b8c0db87c9d268692627`, the same on a second build. Its imports are `conky:room/board@0.1.0` (`send`) and `wasi:filesystem/preopens@0.2.0` (`get-directories`). With the room's linker it instantiates, echoes, and at `file` traps naming `wasi:filesystem/preopens@0.2.0` (`a_guest_written_in_c`). The tripwire (a WASI import before the first message) did not fire.

Differences from the task as written: no C library, so `file` calls the WASI import directly, where `fopen` would reach it through the library; the bindings are by hand, not from `wit-bindgen-cli`; the import's type is the simplest that works. A fixture built with the WASI SDK would be closer to a real guest and needs nothing changed in the room.
