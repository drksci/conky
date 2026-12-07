---
kind: decision
title: The core is rebuilt in Rust, layer by layer
status: accepted
date: 2026-12-06
source: maintainers
arch:
  covers:
  - part.core.rust
  - law.vault.golden
  items:
  - kind: unplaced
    name: the core is rebuilt layer by layer
    text: The Rust core is built from the ground up, one architectural layer at a time, each specified first as an OpenSpec change and made solid before the layer above starts.
---

# 0081 The core is rebuilt in Rust, layer by layer

## Context

- [Decision 0012](0012-rust-core-planned.md) planned a Rust core for "once the vault format is settled" and built none of it. [Decision 0011](0011-python-reference-implementation.md) made Python the reference while the design was changing.
- The design has since settled enough to be written as requirements. The Python core needs Git, `ssh-keygen` and an interpreter, so it cannot run in a browser, on a phone or inside a sandbox.
- A rewrite done as one piece has no point at which part of it can be trusted. Done from the bottom, each layer can be proven before anything stands on it.

## Decision

- The core is rebuilt in Rust from the ground up, one architectural layer at a time. This replaces the "later" of 0012: the work is planned and started.
- Each layer is specified first as an OpenSpec change in `openspec/`: requirements stated as SHALL, each with scenarios. A layer is made solid before the layer above it is specified: every scenario is held by a named test, and the golden vault in `tests/golden/` is the conformance fixture that both cores read to identical results.
- The Rust workspace lives in `rust/` beside the Python reference until the reference retires. Python then gets mends only. Each layer's suite is run by both cores, and the Python core is removed in one change, with its own decision, when the top layer's suite passes.
- Decision 0011 is narrowed: the Python implementation is the reference until it is retired, and not after.
- Runtime and harness primitives are Rust. What sits behind a contract and is plugged in by a page (a model adapter, a connector, a store backend) is userland and may be written in any language.
- Every entity is a cell, built with the lightest body that holds it: a page where a page is enough, a program in a room only where one is needed.
- Tests stay light and fast. A layer's unit tests run in seconds, and the full check runs once per landing.
- The six crates for the record are accepted dependencies: `gix-hash`, `gix-object`, `gix-odb`, `gix-pack`, `gix-ref` and `ssh-key`. The umbrella `gix` crate is not taken, because it is far larger and still lacks bundles and signing, and `git2` is not taken, because it binds the C library libgit2 and so closes the browser. Each later layer names its own crates when it is specified. The link layer, the lowest, takes `iroh` behind a feature for its network body, `ed25519-dalek` for identities and the `sync` part of `tokio`; the layer above it never has to build `iroh`.

### Dependencies of the link layer

| Crate | Version | Why it is taken |
|---|---|---|
| `iroh` | 1.6.0, default features off, `tls-ring` on, behind the feature `iroh` | Proving identity over a network is cryptographic protocol work. It gives identity by key, QUIC streams and protocol labels, and builds for `wasm32-unknown-unknown`. |
| `ed25519-dalek` | 3.0.0, default features off | The identity must exist where iroh is not built. It turns 32 secret bytes into the public key and checks that 32 bytes are a key. |
| `tokio` | 1.54.1, `sync` only (`time` too, with the feature `iroh`) | Channels for the memory body, and the time allowed to a dial. The runtime is a development dependency of the tests only. |
| `getrandom` | 0.4.3, native targets only | A new secret from the operating system's randomness. Already in the trees of the two crates above; it is not built for WebAssembly, where the caller supplies the bytes. |

### Dependencies of the cell and port layers

| Crate | Version | Why it is taken |
|---|---|---|
| `saphyr` | 0.4.1, default features off (MIT or Apache-2.0; brings `saphyr-parser`, `hashlink`, `ordered-float`, `thiserror` and `arraydeque`) | Frontmatter is read as YAML 1.2 in one module of the cell, behind a narrow set of calls, so that no other code reads a frontmatter line. Approved by the owner on 7 December 2026. It builds for the host, `wasm32-unknown-unknown` and `wasm32-wasip2`. See [decision 0083](0083-a-cell-declares-its-ports-in-its-description.md). |

### Dependencies of the room layer

| Crate | Version | Why it is taken |
|---|---|---|
| `wasmtime` | 51.0.1, default features off, with `runtime`, `cranelift`, `component-model` and `async`, optional, behind the feature `wasmtime`, host only | A program half runs as a WebAssembly component with typed bindings, unknown imports as traps, fuel and async host calls. Approved by the owner on 7 December 2026 ([decision 0087](0087-a-cells-program-half-runs-in-a-room-that-gives-it-only-its-board.md)). `wat` 1.264 is a development dependency, for test components. |
| `sha2` | 0.11.3, default features off | The digest that names a program half. Already built in every layer's tree through `ed25519-dalek`, so it adds no package. Approved the same day. |

## The order of the layers

The layer order is set in the first OpenSpec change and is not fixed here. Nothing of the Rust core is built.

## Consequences

- The reference and the Rust core must agree on the same fixtures, so a break in either is found at the layer where it happens.
- The lowest layers are meant to be pure and to build for WebAssembly, which meets the aim of 0012.
- The Rust requirements are the statement of what is guaranteed (see the Truth section of `CLAUDE.md`). Nothing is built yet.
- The roadmap step R19 becomes `next`, and the budget work of R17 is built once, in Rust, at the layer where a character thinks.
