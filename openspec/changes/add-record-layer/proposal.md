# Proposal

## Why

The runtime is a Python reference that needs Git and `ssh-keygen` on the machine, so it cannot run in a browser, on a phone or inside a WebAssembly room ([decision 0012](../../../docs/decisions/0012-rust-core-planned.md)). The core is to be rebuilt in Rust from the lowest layer upwards, each layer specified, built and proven before the next is specified. This change is the record, the signed history of one cell, kept in Git's format and needing nothing but itself to be read and verified.

## What Changes

This change was written before the order of layers was settled. The link and the cell come first (`add-link-layer` is the lowest layer), and this change is read again, and its groundwork tasks and its signer brought in line with the layers below, before it is started.

- A Cargo workspace in `rust/` with one crate, `rust/crates/conky-record`, beside the Python reference in `src/conky/`, which is not touched.
- The record: append one signed event, read any earlier state, walk the history, verify, and carry a history as a bundle. It reads and writes Git's own formats and never starts the `git` or `ssh-keygen` programs.
- A record is a value, not a global: a process may hold many, each over its own store. A store has two bodies from the start, a folder on disk and memory.
- A record stores bytes at paths and knows nothing of pages. Page grammar, the `write` and `refused` kinds, trailers and rules belong to the layers above and are not in this change.
- The golden vault in `tests/golden/` becomes this layer's conformance fixture, read with no Git installed.
- New dependencies (each stated in `design.md` with why): `gix-hash`, `gix-object`, `gix-odb`, `gix-pack`, `gix-ref`, `ssh-key`.
- A decision record for the rebuild, the matching lines of `CLAUDE.md`, the roadmap and `scripts/check`.

Nothing is removed and no existing behaviour changes: the Python core, its tests and the vault format stay as they are.

## Capabilities

### New Capabilities

- `record`: the signed history of one cell. Events as signed commits in Git's format, signers and keys, reading any state, verification, identity and bundles.

### Modified Capabilities

None. There are no specs yet under `openspec/specs/`.

## Impact

- **Code:** new `rust/Cargo.toml`, `rust/crates/conky-record/`. No Python file changes.
- **Dependencies:** six crates named above, about 118 in the whole tree, all MIT or Apache-2.0. They need Rust 1.95 or newer.
- **Checks:** `scripts/check` runs the Rust unit tests where `cargo` is installed and says so in one line where it is not. The hosted checks gain a Rust job.
- **Docs:** a decision record, the roadmap step for the Rust core, `docs/project/status.md`, the changelog, and a short page for the layer under `docs/primitives/`.
- **Out of scope, said plainly:** the working tree of a vault is not kept in step by this layer; several writers at once are detected and refused, not arranged; key rotation is not built; SHA-256 repositories are not read.
