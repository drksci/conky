# Tasks

Proving command for this change: `cargo test -p conky-cell` from `rust/` (both link bodies, under five seconds warm). For a landing, once: the two WebAssembly checks and the dependency check of 8.1, and `scripts/check` in full.

Each test carries the name of the scenario it holds. No new crate is taken. Stop and report if task 2.1 or 2.2 fails, or if any task seems to need a crate the design does not list: the choice goes back to the architect.

## 1. The crate

- [x] 1.1 Add `rust/crates/conky-cell/` to the workspace's members: `conky-link` with default features off and `tokio` 1.54.1 with `sync` as dependencies; `conky-link` with `iroh` and `tokio` with its runtime as development dependencies; the workspace's lints. Commit the change to `rust/Cargo.lock`, which gains no new package but the crate itself.

## 2. Walk the unknowns by hand before building on them

- [x] 2.1 With the crate still empty: `cargo check -p conky-cell --target wasm32-unknown-unknown` and `cargo check -p conky-cell --target wasm32-wasip2` succeed with no feature flag, and `cargo tree -p conky-cell -e features,normal` shows no `iroh` and no `tokio` feature beyond `sync`, while `cargo test -p conky-cell` still builds the network body for the tests.
- [x] 2.2 In one test, with the link alone: an endpoint accepts on `conky/cell/1`; a second opens a stream and finishes it without writing; the first sees the stream, writes three lines and finishes; the second reads them to the end and closes. Run it on the memory body and on the network body. Then stall the first connection on the memory body and show that a second connection, polled from the same future, is still answered.

## 3. The description

- [x] 3.1 `Description`: identity and name, the name's rule, the text form and its reading, the 4096-byte limit, skipping fields it does not know, and the errors.
- [x] 3.2 The exact-text test with the secret and identity the spec names.

## 4. The home

- [x] 4.1 The home contract and the memory home.
- [x] 4.2 The folder home: `secret` written first with `create_new` and mode `0600` on Unix, `description` last; left out of the build for `wasm32-unknown-unknown`.
- [x] 4.3 `Cell::make` and `Cell::open` with every refusal of the spec: a home that holds a cell, an empty home, part of a cell, a description that is not the secret's, a folder that cannot be written.
- [x] 4.4 The second-process test for opening a folder home.

## 5. The life

- [x] 5.1 `start`: read the secret from the home, add `conky/cell/1` to the caller's settings, open the endpoint through the caller's `open`, and return the life as a future. `addresses`, `is_running`, and the refusal of a second start.
- [x] 5.2 The life: accept, answer each stream of a connection with the description, hold at most 32 connections, poll them together without a runtime. A unit test holds the limit of 32.
- [x] 5.3 `stop`: the signal, the endpoint closed, the life ended; stopping a stopped cell does nothing.

## 6. Asking

- [x] 6.1 `ask` over any endpoint and from a running cell: dial with the time allowed, open and finish a stream, read at most 4096 bytes, check the form and the identity, close; the whole raced against the caller's deadline.
- [x] 6.2 The link's errors carried through with their meaning, each with what the caller is to do.

## 7. One suite, both bodies

- [x] 7.1 Write the suite once over the link's `Endpoint` and run it against the memory body and the network body: describing, stop and start as the same one, admission, an endpoint that is not a cell, a driven life and a life nobody drives.
- [x] 7.2 The lying endpoints, written with the link alone: a description that names another identity, an answer of 5000 bytes. On the memory body: an answer cut short, a stalled asker and a second one.
- [x] 7.3 The two-process tests on the network body: two cells in two processes each describe themselves to the other; a cell made in one process is started in another. Skip them with one line where loopback cannot be bound.
- [x] 7.4 The recording body, in the tests only: every byte two cells write is kept and searched for both secrets as bytes and as hexadecimal text; the same search over every error, display and debug form the suite produces.
- [x] 7.5 The crate's README: what the crate is, the three commands, and the table of which test holds which scenario.

## 8. Targets and time

- [x] 8.1 Extend the Rust part of `scripts/check` so that it covers the new crate: the WebAssembly loop checks `conky-cell` for `wasm32-unknown-unknown` and `wasm32-wasip2` beside `conky-link`, and the check fails with one line saying what to do if `cargo tree -p conky-cell -e features,normal` shows `iroh` or a `tokio` feature beyond `sync`. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` already run over the whole workspace; confirm that they pick the crate up. Make the same change in the Rust job of the hosted checks.
- [x] 8.2 Time `cargo test -p conky-cell` on a warm build and record the figure in the status page. Over five seconds is a finding to fix, not to accept.

## 9. Words and records

- [x] 9.1 Write the decision record for the cell: the two halves, the description's form, the home, the one question, and the prior art weighed, with its `arch` frontmatter so the generated index picks it up.
- [x] 9.2 Add the names this layer exposes to `docs/reference/vocabulary.md` (`cell`, `description`, `home`, `memory home`, `folder home`, the label `conky/cell/1`) and a page for the layer at `docs/primitives/cell.md`, with the targets table and what is not built.
- [x] 9.3 Say in `docs/project/status.md` what is built and what is not: no ports, plugs, wires, walls, rooms or meters; no finding by name; nothing restarts a cell; two processes are not kept from starting one cell; the folder home not run as a component; the suite not run inside a browser. Bring the built-so-far line of the roadmap's Rust step up to date.
- [x] 9.4 Add the changelog line.
- [x] 9.5 Run `scripts/check` once, in full, for the landing.
