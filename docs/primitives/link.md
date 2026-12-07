---
kind: primitive
title: The link
status: current
date: 2026-12-06
source: maintainers
---

# The link

> [!NOTE]
> Layer 0 of the Rust core ([decision 0081](../decisions/0081-the-core-is-rebuilt-in-rust-layer-by-layer.md)), the lowest one. It lives in `rust/crates/conky-link/`, beside the Python reference, which does not use it. It is specified in `openspec/specs/link/spec.md`.

## Overview

The link carries bytes between two endpoints. Each endpoint is named by a key and proves it to the other, so a connection is only ever made with the endpoint that holds the secret of the identity that was dialled. The link knows nothing of cells, records or pages. The layers above it reach across a process, a machine or a network without knowing which.

An endpoint is made from 32 bytes the caller supplies. Its identity is the matching ed25519 public key, written as 64 lowercase hexadecimal characters. The link never reads a key from a file or the environment, and no error, debug form or byte it sends holds the secret.

## One contract, two bodies

The contract is two traits, `Endpoint` and `Connection`, and a `Stream` on each connection. Every future it returns is `Send`, so code generic over a body can spawn its work on a multi-thread runtime, and a stream splits into an owned reading half and an owned writing half that can be used at the same time. A dial that reaches an endpoint holding another key is told so (`WrongEndpoint`), and a dial that reaches nothing is told that (`NothingAnswered`). A dial names the identity wanted, the addresses to try, a protocol label and the time allowed. An endpoint admits only the identities its caller listed or its caller's decision approved, and with neither it admits nobody. It may also carry a dial list, the outward twin of `admit`: a dial to an identity the list does not hold fails with `NotDialable` before anything is sent. With no list it dials anyone. Reachable does not mean admitted.

| Body | Where it connects | What it needs |
|---|---|---|
| Memory | Endpoints in one process, through a `Mesh` value the caller makes | Nothing: no network, no file system, no clock |
| Network | Endpoints across processes and machines, over QUIC through iroh | A socket. With default settings it listens on loopback only and uses no relay, no address lookup and no port mapping |

One suite of tests runs against both. A fault is a setting of the memory body: a test can stall a link, drop its bytes after a point, or cut it, and the reader gets an error that says what happened. A failure never looks like the end of a stream.

## Targets

| Target | Memory body | Network body |
|---|---|---|
| Host | Builds and runs the suite | Builds and runs the suite on loopback |
| `wasm32-unknown-unknown` (browser) | Builds | Builds. A browser reaches another endpoint only through a relay, and none is configured at this layer |
| `wasm32-wasip2` (component) | Builds | Does not build; a component reaches others through its host, which is a later layer |

## What is not built

No finding of peers, no names, no relay, no reaching through a home router. The caller gives the address. The suite does not run inside a browser. Carrying bundles, cells and ports are the layers above.
