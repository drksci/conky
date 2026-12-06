# Tasks

Proving command for this change: `cargo test -p conky-record` (unit tests and the golden fixture, under five seconds warm). For a landing, once: `cargo test -p conky-record -- --ignored` (agreement with Git) and the two WebAssembly checks in 8.3.

Each test carries the name of the scenario it holds. Stop and report if a task in group 2 fails: the design names the fallback, and the choice goes back to the architect.

## 1. Ground rules and the workspace

- [ ] 1.1 Write the decision record for rebuilding the core in Rust one layer at a time (it narrows 0011 to "reference until retired" and replaces the "later" of 0012), with the dependency table for this layer and why each crate is taken.
- [ ] 1.2 Change `CLAUDE.md` in the same commit: the Truth line (for the Rust core a requirement is a SHALL in `openspec/specs/` whose scenarios are held by tests), and where Rust code and its checks live.
- [ ] 1.3 Make the roadmap step for the Rust core the one tracked for this work, one entry a layer, and keep exactly one step marked `next`.
- [ ] 1.4 Add the workspace: `rust/Cargo.toml`, `rust/rust-toolchain.toml`, `rust/crates/conky-record/` with the features `folder` (default) and the pinned features of the dependencies as the design states. Commit `rust/Cargo.lock`. Add `rust/target/` to `.gitignore`.
- [ ] 1.5 Extend `scripts/check`: `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` where `cargo` is installed, one line saying what to install where it is not. Add the same as a job in the hosted checks.

## 2. Walk the two unknowns by hand before building on them

- [ ] 2.1 In one test, take the head commit of the golden vault, strip its `gpgsig` header, and verify the signature with `ssh-key` against the key listed for `alice@conky`. Show that altering one byte of the commit makes it fail.
- [ ] 2.2 In one test, read the header of `tests/golden/v1.bundle` and resolve every object of its pack in memory with `gix-pack`, with no file written. Show that the head commit's tree lists `keys` and `pages`.

## 3. Stores

- [ ] 3.1 Define the `Store` trait: read an object, write an object, read `main`, set `main` from an expected value.
- [ ] 3.2 The memory store.
- [ ] 3.3 The folder store: create with no working tree; open with or without one, with loose and packed objects and loose and packed references; refuse an append where a working tree exists.
- [ ] 3.4 One set of store tests run against both bodies.

## 4. Events and signing

- [ ] 4.1 The `Event`, its changes, and the checks on paths and actor names, each with its message.
- [ ] 4.2 Build the tree from the parent's tree and the changes, and the commit with author, committer, instant and verbatim message.
- [ ] 4.3 The `Signer` trait and the signature in the `gpgsig` header (namespace `git`, `sha512`).
- [ ] 4.4 The `KeyDirectory` signer: read OpenSSH keys, make a pair on first use, owner-only file mode.
- [ ] 4.5 `keys/allowed_signers`: add the actor's line in its first commit, refuse a name listed with another key, refuse a caller's change to that file.
- [ ] 4.6 The compare-and-set append and the lost-update error.

## 5. Reading

- [ ] 5.1 Head and identity.
- [ ] 5.2 Paths and file bytes at any event.
- [ ] 5.3 The history, oldest first, with the paths each commit changed.

## 6. Verification

- [ ] 6.1 Every reachable object read and hashed.
- [ ] 6.2 A good signature from a listed key, and the author bound to the signing principal.
- [ ] 6.3 Signers that only grow.
- [ ] 6.4 Ranges checked by several workers with the same first problem named.
- [ ] 6.5 A test for each failure scenario, built by writing the faulty history into a memory store.

## 7. Bundles

- [ ] 7.1 Read a version 2 bundle into either store; refuse one with no `main` or with prerequisites.
- [ ] 7.2 Write the bundle of `main`.
- [ ] 7.3 The round-trip test.

## 8. Conformance and agreement with Git

- [ ] 8.1 The golden scenarios: opened in memory, verified, ten commits, three signers, the files equal to `v1.pages.json`, the head and identity ids.
- [ ] 8.2 Ignored tests that run Git on what the record wrote (`fsck --strict`, `verify-commit` on every commit, `bundle verify`, `clone -b main`) and that open a clone Git made. Each is skipped with one line when `git` is not installed.
- [ ] 8.3 `cargo check -p conky-record --no-default-features` for `wasm32-unknown-unknown` and `wasm32-wasip2`, in the hosted checks.
- [ ] 8.4 Time `cargo test -p conky-record` on a warm build and record the figure in the status page. Over five seconds is a finding to fix, not to accept.

## 9. Words and records

- [ ] 9.1 Add the names this layer exposes to `docs/reference/vocabulary.md` and a short page for the layer under `docs/primitives/`.
- [ ] 9.2 Say in `docs/project/status.md` what is built and what is not: no working tree, no pages, no key rotation, no SHA-256, agreement with Git checked only at a landing.
- [ ] 9.3 Add the changelog line.
- [ ] 9.4 Run `scripts/check` once, in full, for the landing.
