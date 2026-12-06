---
kind: decision
title: A cell is a key with a name, kept at home
status: accepted
date: 2026-12-06
source: maintainers
arch:
  covers:
  - part.core.rust
  items:
  - kind: unplaced
    name: the cell is a key with a name, kept at home
    text: The cell, layer 1 of the Rust core, is one keyed, named thing whose description travels and whose secret stays in a home on the machine, and that answers one question over the link.
---

# 0082 A cell is a key with a name, kept at home

## Context

- [Decision 0081](0081-the-core-is-rebuilt-in-rust-layer-by-layer.md) rebuilds the core in Rust from the link upward and says every entity is a cell. The link ([the link](../primitives/link.md)) names an endpoint by a key and leaves to the layer above where the key is kept and what the endpoint is called.
- [Decision 0020](0020-everything-is-somebody.md): a cell has a name as well as a key. [Decision 0026](0026-it-always-works.md): the default needs nothing, which here is the memory home.
- The Python reference keeps private keys in a folder outside the vault so that a vault travels alone. The home carries that law down.

## Decision

- **Two halves.** A cell's description (its identity and its name) is what it is, and travels. Its secret, its addresses and whether it is running are where it runs, and stay on the machine. Addresses are kept out of the description so that it does not change each time the cell starts.
- **The description's form** is lines of `field: value`, the first `cell: 1`, then `identity` and `name`, at most 4096 bytes, with unknown fields skipped. It needs no parser crate, a person can read it with `cat`, and a page can show it later. JSON, CBOR, the component model's canonical ABI and a Cap'n Proto message were weighed and each needs a crate or cannot be read in the home.
- **A name** is 1 to 64 characters, with no control character and no space at either end. It is a label, not unique, and fixed when the cell is made.
- **A home** keeps a cell between runs: a memory home that needs nothing and builds everywhere, and a folder home of two files, `secret` (64 hexadecimal characters, mode `0600` on Unix) and `description`, the description written last. Opening checks that the description names the secret's identity.
- **A life** is make, open, start, stop, start again, with the same identity and name each time. A cell is generic over the link's `Endpoint`. It starts no thread, runtime or program: starting hands the caller the cell's life as a future to drive. Each admitted connection is answered by a future of its own, polled with the accept in safe code, at most 32 at a time.
- **One question**, on the label `conky/cell/1`: the asker opens a stream and finishes it without writing, and the cell writes its description and finishes. The asker accepts the description only if it is well formed, within the limit, and names the identity the link proved. Admission is the link's own, so a cell answers nobody unless its caller admitted them.
- **The secret** goes from the home to the link's endpoint and nowhere else.

## Prior art

Erlang processes (a name beside the identifier; here a restarted cell keeps its identity, since the identity is a key), Akka actor paths (an address is where a thing sits, so addresses stay out of the description), the actor crates `ractor`, `kameo`, `actix` and `xtra` (mailboxes, typed messages, supervision and their own runtime belong to later layers, and none names an actor by a key), the WebAssembly component model's resource handles (valid inside one instance only, so not an identity), Cap'n Proto RPC (restoring a reference on a new connection is what a key already gives) and OpenSSH host keys (a private key in a file for its owner only, taken for the folder home). The full table is in the change `add-cell-layer`.

## Dependencies

One crate is taken that the design did not list: `getrandom` 0.4.3, native targets only, which is already in the link's tree and in no new package of the lock file. The link's `Secret` cannot give back its bytes, and a folder home has to write them, so a fresh secret is drawn here with the same call the link uses.

## Consequences

- Ports, plugs, wires, walls, rooms and meters are the layers above. A cell answers one fixed question.
- A cell is not found by its name, and nothing restarts a cell that stops. Two processes are not kept from starting one folder's cell at once. At most 32 admitted connections are held, and an admitted asker that never closes holds one; the meter's layer bounds this properly.
- The folder home is not built for `wasm32-unknown-unknown`, and its use as a component is built but not run.
- The forecast that tests this cut: layer 2 adds its ports under a label of its own and changes neither the description's form nor `conky/cell/1`. If it must, this layer is opened again first.

## Replaced in part

[Decision 0083](0083-a-cell-declares-its-ports-in-its-description.md) replaces the description's line form and the folder home's file name `description`: a description is a document in the form of a page and the file is `description.md`. The forecast above did not hold for the form, as this record said it would be tested, and the cell's spec was opened again.
