# Design

## Context

- The vault format is written out in [`docs/reference/vault.md`](../../../docs/reference/vault.md) and held by the golden vault in `tests/golden/`: a version 2 Git bundle of ten commits by three signers, with SHA-1 ids, each commit signed with an ed25519 key in Git's SSH format (namespace `git`, hash `sha512`).
- The Python reference reaches Git and `ssh-keygen` as subprocesses (`src/conky/git.py`, 235 lines). That is what this layer replaces, and only that. Page grammar, the `Kind` trailer, the checks that a write touches only `pages/`, rules and everything else in `vault.py` and `page.py` belong to the layers above.
- [Decision 0002](../../../docs/decisions/0002-git-is-the-store.md) makes Git's history the authority. [Decision 0012](../../../docs/decisions/0012-rust-core-planned.md) plans a Rust core that needs no Git and compiles to WebAssembly, passing the same golden vault. [Decision 0053](../../../docs/decisions/0053-a-rule-sees-who-acts-and-a-name-cannot-be-borrowed.md) binds a name to its key. [Decision 0078](../../../docs/decisions/0078-verify-checks-signatures-in-parallel.md) lets signatures be checked in parallel with the same first problem named.
- The design above this layer treats every entity as a cell with its own boundary, and a cell may have a history of its own. So this layer is the record of one cell, and a process holds many. It is not a singleton called "the vault".

## Goals / Non-Goals

**Goals:**

- Read, write and verify a history in Git's format with no `git` and no `ssh-keygen`.
- One contract over two stores, a folder and memory.
- Agreement with Git in both directions: Git accepts what the record writes, and the record reads what Git wrote.
- The golden vault opened and verified in memory.
- A crate that checks for `wasm32-unknown-unknown` and `wasm32-wasip2`.
- Unit tests, the golden fixture included, in under five seconds on a warm build.

**Non-Goals:**

- Pages, trailers, event kinds, rules, spaces, models. The record stores bytes at paths.
- Keeping a working tree in step. A folder store writes a repository with no working tree and refuses to append to one that has a working tree. A vault that the Python reference works on is therefore read by this layer and not written by it. The layer that gives people files to open decides how a working tree is kept, and is specified then.
- Arranging several writers. A lost update is detected and refused; a lock or a queue is a later layer.
- Rotating or revoking a key. Not built in the reference either.
- SHA-256 repositories, bundles of version 3, shallow or partial histories, tags, branches other than `main`, merges.
- Fetching or pushing over a network. A bundle is how a record travels at this layer.
- A command-line program. The tests and Git are what consume this layer.

## Decisions

### The contract

One type, `Record`, generic over a `Store`. In outline, with names to be settled in the code and the vocabulary:

| Call | Gives |
|---|---|
| `Record::create(store)`, `Record::open(store)` | A record over a store |
| `Record::from_bundle(bytes, store)`, `record.to_bundle()` | A record from a bundle; the bundle of `main` |
| `record.append(event, signer)` | The id of the new commit |
| `record.head()`, `record.identity()` | An id, or none in an empty record |
| `record.paths(at)`, `record.file(at, path)` | The paths and the bytes at an event |
| `record.history()` | Entries oldest first: id, parent, actor, instant, message, changed paths |
| `record.signers(at)` | The actors and public keys listed |
| `record.verify(workers)` | The number of commits verified, or the first problem |

An `Event` is an actor, an instant (seconds since the epoch, UTC), a message and a list of changes (`set path bytes`, `remove path`). A `Signer` is a trait with two calls: the public key of an actor and a signature over given bytes. `KeyDirectory` is the default signer and matches the reference's key directory, so keys made by either core serve both.

A `Store` is a small trait over objects and one reference: read an object by id, write an object, read `main`, and set `main` from an expected old value to a new one. The compare-and-set on `main` is what makes "an append never loses an event" hold, and it is the hook a later layer needs to take a change only if the main line has not moved.

### Git's formats through the gitoxide plumbing crates, not the `gix` crate and not libgit2

Chosen: `gix-hash` 0.29.0 (feature `sha1`, which is collision-detecting), `gix-object` 0.67.0 (encode and decode commits, trees and blobs, including a commit's extra headers, which is where `gpgsig` sits), `gix-odb` 0.88.0 and `gix-pack` 0.78.0 (loose objects, reading and indexing packs, writing a pack), `gix-ref` 0.70.0 (loose and packed references). All MIT or Apache-2.0.

Measured on an empty crate with these and `ssh-key`: 118 crates in the tree, a cold native build of about ten seconds, and a clean check for both WebAssembly targets when `gix-pack` is taken with default features off and its `wasm` feature. With `gix-pack`'s default features the WebAssembly check fails, so the features are pinned in the workspace manifest.

Alternatives weighed:

- **The `gix` crate (0.91.0).** One version to pin, but 305 crates with default features off, and its own status page lists bundles and signed commits as not done, so it would add weight and none of the missing parts.
- **`git2` (0.21.0), bindings to libgit2.** Mature, but C: it closes the browser and the WebAssembly room, which is the reason for the rebuild.
- **Running `git` as the reference does.** Refused by the requirement that nothing else be installed.
- **Writing the object and pack codecs by hand.** Loose objects are small work; packs with deltas are not, and gitoxide's are tested against Git's own suite. Reinventing them is not justified.

These crates are before version 1.0 and their interfaces move. They are used only inside the `Store` bodies and the object codec of this crate, and no type of theirs appears in the record's public contract, so replacing one is a change inside this layer.

### Signatures through `ssh-key`

`ssh-key` 0.7.0 (RustCrypto, Apache-2.0 or MIT) reads and writes OpenSSH keys and has `SshSig`, the OpenSSH signature format Git uses: PEM in and out, a namespace, `sha256` and `sha512`, and `PublicKey::verify(namespace, message, signature)`. Features taken: `alloc`, `ed25519`, `sha2`, and its random key generation on native targets only.

The bytes signed are the commit object without its `gpgsig` header, as Git defines. The allowed-signers file is a simple line format; parsing the three fields the record writes (principal, `namespaces="git"`, key) is done in this crate, and a line the record cannot read is a verification problem, not a guess.

Alternative: `ed25519-dalek` with a hand-written `SSHSIG` encoder. Fewer crates, but it rewrites a format that `ssh-key` already holds with tests.

### Bundles are read and written in this crate

Neither Git library offers bundles. A version 2 bundle is a short text header (a signature line, prerequisite lines, reference lines, a blank line) followed by a pack. The header is parsed and written here; the pack goes to `gix-pack`. A bundle with prerequisites is refused with a message, since a record travels whole. The pack written is not delta-compressed: histories at this layer are small, and Git accepts such a pack.

### Verification without `git fsck`

The reference runs `git fsck --strict`. This layer states the property instead of the tool: every object reachable from `main` is read and hashed, and its id must match. Checks 4, 7 and 8 of the vault format (a good signature from a listed key, the author bound to the signing principal, signers that only grow) are carried over as written. Checks 1, 2, 5 and 6 concern `marionette.md`, the working tree, the `Kind` trailer and which files an event kind may touch; they belong to the page layer and are not made here.

Signatures are judged against the signers listed at the head, as the reference does. Because the list only grows and a key cannot change, that is the same as judging each commit against the signers in force when it was made.

Parallel checking splits the history into contiguous ranges as [decision 0078](../../../docs/decisions/0078-verify-checks-signatures-in-parallel.md) does, with threads from the standard library, and joins the results in order. On WebAssembly it runs on one thread.

### One crate, features for what a target cannot hold

`conky-record` has a default feature `folder` (the folder store and the key directory). Without it the crate holds the memory store, bundles, reading and verifying, and that is what is checked for WebAssembly. No async runtime, no logging crate and no error-derive crate: errors are one enum with hand-written messages, since every message is part of the contract.

### Where the code and the tests live

A Cargo workspace in `rust/` (`rust/Cargo.toml`, `rust/Cargo.lock` committed, `rust/rust-toolchain.toml` pinning 1.95 or newer) with `rust/crates/conky-record/`, kept in its own folder until the full cut over (owner, 7 December 2026). Tests read the fixtures in `tests/golden/` by relative path (`../../../tests/golden/` from the crate), so both cores share one copy. Tests that need the `git` program or the Python reference are marked ignored and run for a landing with `cargo test -- --ignored`.

## Risks / Trade-offs

- **`ssh-key` has not yet been run against the golden signatures.** The first task verifies one golden commit by hand before anything is built on it. If it fails on a detail of Git's use of the format, the fallback is `ed25519-dalek` with the envelope written here, and the dependency table changes before the work goes on.
- **Indexing a pack held in memory.** `gix-pack`'s ready-made path writes an index to a directory. The memory store needs the entries resolved without a file system. The second task walks this by hand on the golden bundle. The fallback is to resolve deltas into a map of objects in this crate, which is small for histories of this size and is replaced when size demands.
- **Dependencies before 1.0.** An upgrade may break the build. The versions are pinned, the lock file is committed, and none of their types cross the contract.
- **118 crates is not few.** Most are small parts of gitoxide and RustCrypto. The count is written in the dependency table so that a change to it is seen, and the heavy alternative was measured at 305.
- **No working tree.** A person who opens a folder written by this layer sees no files until they clone it. This is deliberate for one layer and is stated in the status page.
- **Agreement with Git is checked only where Git is installed.** The cross-check is skipped with one line elsewhere, so a landing is made on a machine that has it.
- **Signatures judged against the head's signers.** Sound only while keys cannot change. When key rotation is designed, this requirement is the one to revisit, and the spec says so in its decision record.
