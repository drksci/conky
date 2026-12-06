# Tasks

Proving command for this change: `cargo test -p conky-link` from `rust/` (both bodies, under five seconds warm). For a landing, once: the two WebAssembly checks in 7.1 and `scripts/check` in full.

Each test carries the name of the scenario it holds. Stop and report if task 2.1 fails: the design names the alternatives, and the choice goes back to the architect.

## 1. Ground rules and the workspace

- [x] 1.1 Write the decision record for rebuilding the core in Rust one layer at a time, from the link upwards (it narrows 0011 to "reference until retired" and replaces the "later" of 0012), with the dependency table for this layer and why each crate is taken.
- [x] 1.2 Change `CLAUDE.md` in the same commit: the Truth line (for the Rust core a requirement is a SHALL in `openspec/specs/` whose scenarios are held by tests), where Rust code and its checks live, and that every layer builds for the host, `wasm32-unknown-unknown` and `wasm32-wasip2`.
- [x] 1.3 Make the roadmap step for the Rust core the one tracked for this work, one entry a layer, and keep exactly one step marked `next`.
- [x] 1.4 Add the workspace: `rust/Cargo.toml`, `rust/rust-toolchain.toml` (naming both WebAssembly targets), `rust/crates/conky-link/` with the feature `iroh` on by default and the features of the dependencies pinned as the design states. Commit `rust/Cargo.lock`. Add `rust/target/` to `.gitignore`.
- [x] 1.5 Extend `scripts/check`: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, and the two WebAssembly checks of 7.1, where `cargo` and the targets are installed, with one line saying what to install where they are not. Add the same as a job in the hosted checks.

## 2. Walk the unknown by hand before building on it

- [x] 2.1 In one test, with iroh alone: two endpoints from `Builder::empty()` on loopback, each with a secret from fixed bytes, connect by identity and address, exchange a few bytes on one stream, and close. Show that the identity each end reports is the other's public key, and that a third endpoint with another key is not accepted as the first.

## 3. Identity

- [x] 3.1 `Secret` and `Identity`: from 32 bytes, the text form and its reading, the errors.
- [x] 3.2 `Secret::generate` on native targets only.
- [x] 3.3 Display and debug forms that never hold the secret.

## 4. The contract and the memory body

- [x] 4.1 The `Endpoint` and `Connection` traits, `Settings` with its defaults, and the error type with its messages.
- [x] 4.2 The `Mesh` value and the memory endpoint: dial by identity, the identity check, admission by list and by decision, protocol labels.
- [x] 4.3 Streams over channels: order, finishing, several at once.
- [x] 4.4 Closing, and the errors after it.
- [x] 4.5 Faults on a memory connection: drop, stall, cut.

## 5. The network body

- [x] 5.1 The iroh endpoint behind the feature: loopback by default, no relay, no lookup, no port mapping; the listening address as a setting.
- [x] 5.2 Addresses as plain text values, dial with a time allowed, admission before any stream is delivered.
- [x] 5.3 Streams, finishing and closing mapped onto the contract, and iroh's errors turned into the link's own.

## 6. One suite, both bodies

- [x] 6.1 Write the suite once over the traits and run it against the memory body and the network body.
- [x] 6.2 The fault scenarios against the memory body; the "nobody there" and "other end closes" scenarios against both.
- [x] 6.3 A test that passes an identity and addresses to a second process and is dialled from there.
- [x] 6.4 Skip the network body's tests with one line where loopback cannot be bound.

## 7. Targets and time

- [x] 7.1 `cargo check -p conky-link --target wasm32-unknown-unknown` and `cargo check -p conky-link --target wasm32-wasip2 --no-default-features`, in `scripts/check` and in the hosted checks.
- [x] 7.2 Time `cargo test -p conky-link` on a warm build and record the figure in the status page. Over five seconds is a finding to fix, not to accept.

## 8. Words and records

- [x] 8.1 Add the names this layer exposes to `docs/reference/vocabulary.md` and a short page for the layer under `docs/primitives/`.
- [x] 8.2 Say in `docs/project/status.md` what is built and what is not: no finding of peers, no relay, the browser builds and reaches nobody, no network body as a component, the suite not run inside a browser.
- [x] 8.3 Add the changelog line.
- [x] 8.4 Run `scripts/check` once, in full, for the landing.

## 9. Review changes

- [x] 9.1 Tests assert their scenarios: default settings checked against iroh's own view of the endpoint (no lookup, no relay, loopback sockets) with a control, no port mapper in the dependency tree checked in `scripts/check`, `closing_one_leaves_the_others` over three connected endpoints, and the wrong endpoint told from nothing answering by its error variant.
- [x] 9.2 Every future of the contract is `Send` and every value of it is `Send` and `'static`, so a layer above can spawn them; a test spawns the work on a multi-thread runtime against both bodies.
- [x] 9.3 A stream splits into an owned reading half and an owned writing half, with a test that reads and writes one stream at once in separate tasks, against both bodies.
