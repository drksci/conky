# Design

## Context

- The architecture is built from the mesh up: the link first, then the cell on it, then ports, plugs and wires, then what a cell holds (the record, pages, reflexes, spaces). This layer is the floor and nothing below it exists.
- The reference has a carrier interface with a local driver that copies a bundle file ([decision 0054](../../../docs/decisions/0054-a-letter-crosses-between-two-theatres-over-a-carrier.md)). That is a later layer here (carrying a bundle). What is taken from it now is the discipline: the local body gets no shortcut a real one could not take.
- [Decision 0026](../../../docs/decisions/0026-it-always-works.md): every part has a default that needs nothing. For the link that is the memory body, and for the network body it is loopback with nothing configured.
- conky is meant to run on a server, a laptop, a phone and in a browser. Every layer therefore states the targets it builds for: the host, `wasm32-unknown-unknown` (the browser) and `wasm32-wasip2` (a component in a room).
- An earlier trial carried a signed repository between two peers with three candidates. iroh was set aside then because its Python binding was alpha and because it moves bytes only. Neither holds here: the core is Rust, and moving bytes is this layer's whole job.

## Goals / Non-Goals

**Goals:**

- One contract for bytes between keyed endpoints, with a body that needs nothing and a body that crosses machines.
- Identity and admission by key, decided by the endpoint's caller.
- Failures that are said, with a way to cause each on purpose in a test.
- The crate builds for the three targets, and the memory body runs on all of them.
- One suite, both bodies, under five seconds on a warm build.

**Non-Goals:**

- Finding peers, names, relays, reaching through a home router. A later layer. Here the caller gives the address.
- Cells, ports, messages with types. The link carries bytes.
- Carrying bundles or anything else with meaning.
- Keeping a key on disk. The caller supplies 32 bytes; where they are kept is the cell's business.
- Signing anything other than what the transport signs for itself. Signing commits is the record's layer.
- A relay of the project's own, and running the suite inside a browser. This layer proves that the browser target builds, not that it runs there.

## Decisions

### The contract

In outline, with names to be settled in the code and the vocabulary:

| Call | Gives |
|---|---|
| `Identity::from_text`, `identity.to_text()` | An identity and its 64-character form |
| `Secret::from_bytes([u8; 32])`, `Secret::generate()` (native only) | A secret key; `secret.identity()` |
| `Endpoint::open(secret, settings)` | An endpoint of the body chosen in the settings |
| `endpoint.identity()`, `endpoint.addresses()` | Who it is and where it can be dialled |
| `endpoint.dial(identity, addresses, protocol, within)` | A connection, or an error |
| `endpoint.accept()` | The next admitted connection, with the caller's proven identity |
| `connection.open_stream()`, `connection.accept_stream()` | A stream with a reading side and a writing side |
| `stream.write`, `stream.finish`, `stream.read` | Bytes, in order |
| `stream.split()` | An owned reading half and an owned writing half, each movable to its own task |
| `endpoint.close()` | Nothing listening |

`Settings` holds: the body, the identities admitted or a decision function, the protocol labels accepted, and for the network body the address to listen on and, later, a relay. Every value has a default, and the defaults admit nobody and listen on loopback.

The calls are asynchronous, since the network library is. Each returns `impl Future + Send`, and `Endpoint`, `Connection` and the stream types are `Send` and `'static` (the endpoint and connection also `Sync`), so a layer above that is generic over a body can `tokio::spawn` its work on a multi-thread runtime. No crate is added for this: the traits are written with `impl Future + Send` return types, not with `trait_variant`. A body is therefore not one that borrows; it owns what it needs. On `wasm32-unknown-unknown` iroh's futures are `Send` too, so the same signatures hold there with no `cfg` and both WebAssembly checks pass; if a later iroh makes them `!Send` in the browser, that target gets a marker trait that is `Send` everywhere else, and this page says so then.

A stream reads and writes through `&mut self`, so one task cannot read while another writes. `Stream::split(self)` gives an owned `StreamReader` and an owned `StreamWriter` (the traits `Stream` itself is built from, so a whole stream is used as before). The cell reads and writes a stream at once, which is why it is here. Finishing the writing half finishes the writing side of the stream. The contract is two traits (`Endpoint`, `Connection`) and the bodies implement them, so a body written later, such as one a host hands to a component, is another implementation and no layer above changes.

### iroh for the network body

`iroh` 1.6.0 (number 0, MIT or Apache-2.0) gives exactly this layer: an endpoint whose identity is an ed25519 public key (`SecretKey::from_bytes(&[u8; 32])`, `Builder::secret_key`), connections dialled by that key over QUIC with TLS, mutual proof of identity, protocol labels (`Builder::alpns`), and streams both ways. `Builder::empty()` starts with no address lookup and relays disabled, which is the default this layer requires; port mapping is a default feature of the crate and is left out.

Measured on an empty crate: with default features off and `tls-ring` on, 223 crates and a cold native build of 62 seconds. It checks for `wasm32-unknown-unknown` (39 seconds). It does not check for `wasm32-wasip2`: `tokio` refuses the features iroh needs there.

What its documentation says of the browser, read on 6 December 2026: iroh compiles to WebAssembly for browsers with default features off; every connection from a browser goes through a relay over a WebSocket, still encrypted end to end; direct connections and hole punching do not work there because a browser cannot send UDP packets to an address. So in a browser the network body builds, and it reaches another endpoint only when a relay is configured. None is by default.

Alternatives weighed:

- **A hand-written handshake over TCP or a Unix socket.** Small, and no dependency. Refused: proving identity over a network is cryptographic protocol work, and writing one is the kind of reinvention the project avoids. It would also have to be thrown away for the first real network.
- **`quinn` and `rustls` directly.** This is what iroh is built on (through its own fork). Taking them directly means writing the key-as-identity certificates, and later the relays and hole punching, by hand.
- **libp2p.** A larger framework with its own identity and protocol negotiation. More parts than this layer needs.
- **Radicle and Yggdrasil**, the other two of the earlier trial. Radicle replicates Git repositories and belongs, if anywhere, at the layer that carries bundles. Yggdrasil is a network a machine joins, not a library a crate links.

Telling the wrong endpoint from nothing answering: iroh reports a key mismatch as a failed handshake, a transport error with the TLS alert `unknown_ca` (48) raised by the dialler, because the certificate shown does not hold the key asked for. The network body maps exactly that to `WrongEndpoint`. A refused connection or silence is not an error iroh reports before the time allowed ends, so it stays `NothingAnswered` when the time runs out. An alert from the peer (`no_application_protocol`, 120) is `ProtocolRefused`, and the close code the admitting endpoint uses is `Refused`. Tests assert each variant, not words in a message.

What default settings mean is built, not only pinned: the network body clears the relay transports and the address lookup on its builder by name, the Cargo features leave port mapping out, `scripts/check` fails if a port mapper appears in `cargo tree -p conky-link -e features,normal`, and a unit test reads iroh's own view of a default endpoint (no lookup service, no home relay, no relay in its address, sockets on loopback only) beside a control that shows the same view does list a lookup when one is set. iroh does not expose the configured relay map, so the relay half of the check is its home relay status and address, which are empty without a relay.

iroh is behind the feature `iroh`, on by default. No type of iroh's appears in the contract. A layer above depends on `conky-link` and is never made to build iroh if it turns the feature off.

### ed25519-dalek for the key

The identity must exist where iroh is not built. `ed25519-dalek` 3.0.0 (pure Rust, BSD-3-Clause; already in iroh's tree) turns 32 secret bytes into the public key and checks that 32 public bytes are a key. With `tokio`'s `sync` part it comes to 21 crates and checks for both WebAssembly targets. The same key type is what Git's SSH signing uses, so a later layer can sign a commit with the key that names the endpoint.

A new secret comes from the operating system's randomness on native targets only. On WebAssembly the caller supplies the 32 bytes, which keeps the crate free of a randomness import there. The native source is `getrandom` 0.4.3, which both iroh and ed25519-dalek already have in their trees, taken directly and only for non-WebAssembly targets.

### The memory body

Endpoints of the memory body register in a `Mesh` value the test or the caller makes; there is no global registry. A dial looks up the address in that value, as the network body's dial does, and the identity found there must be the one dialled. The body is chosen by the type that opens the endpoint (`MemoryEndpoint::open(&mesh, &secret, settings)`, `NetworkEndpoint::open(&secret, settings)`), not by a field of `Settings`. Streams are channels from `tokio::sync`, which builds on every target. The identity check is real: the dialled identity must be the one the listening endpoint derived from its secret. Admission, protocol labels, finishing and closing behave as the network body's do, and the suite is what holds the two together.

Faults are settings on a connection of the memory body: drop after N bytes, stall, cut. Time for a stalled read is supplied by the caller as a future, so the memory body needs no clock of its own and the tests do not sleep.

### Three targets, stated per body

| Target | Memory body | Network body |
|---|---|---|
| Host (Linux, macOS, Windows) | Builds and runs the suite | Builds and runs the suite on loopback |
| `wasm32-unknown-unknown` (browser) | Builds; runs where a caller drives it | Builds; connects only through a relay, and none is configured at this layer |
| `wasm32-wasip2` (component) | Builds; runs where a caller drives it | Does not build. A component reaches other cells through its host, which is a body added at the layer that runs components |

The checks: `cargo check --target wasm32-unknown-unknown` with default features, and `cargo check --target wasm32-wasip2 --no-default-features`.

### Where the code and the tests live

`rust/Cargo.toml` (a workspace, `Cargo.lock` committed, `rust-toolchain.toml` pinning a version that every dependency accepts and naming the two WebAssembly targets) and `rust/crates/conky-link/`. Tests use the `tokio` runtime as a development dependency. Tests of the network body bind loopback on a port the system chooses, so they run in parallel.

## Risks / Trade-offs

- **223 crates and a one-minute cold build at the floor.** This is the cost of not writing a secure transport. It is behind a feature, the lock file is committed, and warm builds and the suite stay inside the time budget. If it proves too heavy for the layers above, they build against the memory body and the feature is turned on only where a network is wanted.
- **An asynchronous contract.** Everything above that touches a link is asynchronous too. The pure layers later (the record, pages, rules) do not depend on this crate, so they are not affected.
- **The browser reaches nobody at this layer.** Stated, not hidden. The fallback when it is needed is a relay the caller names, which iroh supports, and that setting is added by the layer that deals with reach. A direct browser link would need WebTransport or WebRTC, which iroh's documentation names only as a possibility.
- **No network body as a component.** The fallback is the host body described above. Until it exists a component uses the memory body.
- **Two bodies may drift.** One suite runs against both, and a scenario that cannot be run against one of them is a finding to report, not to skip.
- **Loopback may be unavailable in a sandboxed check.** The network body's tests are then skipped with one line that says so, and the memory body's still run.
- **iroh's interface may change across versions.** It is used in one module, and no type of it crosses the contract.
