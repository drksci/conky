# room Specification

## Purpose

Layer 6 of the Rust core: a cell's program half, named on its description by digest, runs as a WebAssembly component that can only describe its cell, send from its outputs and take at its inputs; every other import traps, and the room used (component, unconfined or none) is always said.

## Requirements

### Requirement: A cell names its program half in its description

A cell's description MAY name its program half in two fields: `program`, the digest of a component's bytes written `sha256:` and 64 lowercase hexadecimal characters, and `answers`, the interface the component answers, which at this layer SHALL be `conky:room/cell@0.1.0`. Each SHALL be written by the description's rule for a value. A description with neither field SHALL have no program half of its own: its program half is its starter's code.

#### Scenario: A program named in a description

- **WHEN** a cell named `echo` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and the board `take` (`in`, `text/plain`, admitting `fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`) and `news` (`out`, `text/plain`), and its program is then named with the digest of the empty bytes
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: echo`, `ports:`, `- name: take`, `  kind: in`, `  type: text/plain`, `  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`, `- name: news`, `  kind: out`, `  type: text/plain`, `program: 'sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'`, `answers: 'conky:room/cell@0.1.0'`, `---`

#### Scenario: A program field that is not one

- **WHEN** the program is read from a description whose `program` is not `sha256:` and 64 lowercase hexadecimal characters, whose `program` has no `answers` beside it or `answers` no `program`, or whose `answers` names another interface
- **THEN** no program is given, and the error says which of these was wrong and gives the form of both fields

#### Scenario: No program named

- **WHEN** the program is read from a description with neither field
- **THEN** the description names no program, and no error is returned

### Requirement: Naming a program rewrites the description

Naming a program SHALL set `program` and `answers`, replacing each line in place when it is there and otherwise adding it as the last field; naming none SHALL remove both. Each SHALL be a rewrite through the cell, kept in its home, every other byte kept, and SHALL take effect at the cell's next start.

#### Scenario: Named and named again

- **WHEN** a cell with no program has its program named, then named with another digest, then named as none
- **THEN** the first rewrite adds the two fields last, the second changes only the `program` line, and the third gives back exactly the text form from before the first

### Requirement: The machine's local document says which rooms it offers

The rooms a machine offers SHALL be read from the field `rooms` of its local document, a document in the form of a page: a block sequence, one entry for each kind of room in the order to try, each holding the key `kind`. At this layer the kind `component` SHALL be built. A kind this layer does not build SHALL be skipped and said. With no document or no `rooms` field, the rooms offered SHALL be every kind this build has.

#### Scenario: A machine that offers components

- **WHEN** the rooms are read from a document whose frontmatter is `rooms:` and `- kind: component`
- **THEN** the rooms offered are `component`

#### Scenario: A kind from a later layer

- **WHEN** the rooms are read from a document whose `rooms` lists `sandbox` and then `component`, and whose `component` entry also holds the key `program` with any text
- **THEN** the rooms offered are `component`, `sandbox` is said to be skipped as not built here, and no error is returned

#### Scenario: A rooms field that is not one

- **WHEN** the rooms are read from a document whose `rooms` is a single value, has an entry with no `kind`, or lists one kind twice
- **THEN** no rooms are given, and the error says which and that `rooms` is a list of entries, each with a `kind`, once

#### Scenario: No document

- **WHEN** no local document is given, on a build with the feature `wasmtime`
- **THEN** the rooms offered are `component`

### Requirement: A program half answers one interface

A program half SHALL be a WebAssembly component answering the world `cell` of `conky:room@0.1.0`, kept in the crate as `wit/room.wit`: it imports the interface `board`, with `describe: func() -> string` and `send: func(port: string, body: list<u8>) -> result<_, string>`, and exports `take: func(port: string, body: list<u8>, hops: list<hop>) -> result<_, string>`, where a hop is a record of two strings, `from` and `to`. A component that does not answer it SHALL be refused at the start.

#### Scenario: A component that does not answer the interface

- **WHEN** a cell is started in a room with the bytes of a component that exports no `take`, and its description names those bytes
- **THEN** the start is refused, the cell is stopped, and the error names what the component lacks and the interface `conky:room/cell@0.1.0`

### Requirement: The bytes handed in are the program named

The starter SHALL hand the room the bytes of the program its description names. Bytes whose SHA-256 digest is not the description's `program` SHALL be refused at the start, with an error that gives both digests. When no bytes are handed in, the program half SHALL NOT run, and the room said SHALL be `none`, saying the bytes of that digest were not handed in.

#### Scenario: Bytes that are not the program

- **WHEN** a cell whose description names the digest of one component is started in a room with the bytes of another
- **THEN** the start is refused, the cell is stopped, and the error gives the digest named and the digest of the bytes handed in

#### Scenario: No bytes handed in

- **WHEN** a cell whose description names a program is started with no bytes
- **THEN** the cell is running, the room said is `none` and names the digest not handed in, and an opener of `take` is refused with the reason `unanswered`

### Requirement: Each message at an input is taken by the program half

For each stream the port layer lets through at an input of a cell whose program half runs, the room SHALL take the stream as a wire and hand each message to the component's `take`, with the input's name, the body and its hops, in order, one call at a time for the whole cell. The room SHALL write `done` only after `take` returned success for every message of the stream.

#### Scenario: A message taken and sent on

- **WHEN** the program half of `echo` sends each body it takes on `news`, `news` is plugged to `<identity of dst>/take`, which admits `echo`, and `src` sends `a` to `echo.take` and finishes
- **THEN** `dst` receives `a` with one hop, from `<identity of echo>/news` to `<identity of dst>/take`, and `src`'s finish succeeds

#### Scenario: Messages taken in order

- **WHEN** `src` sends `a`, an empty body and `c` to `echo.take` and finishes
- **THEN** `dst` receives the three bodies in that order, and `src`'s finish succeeds only after the third was taken

#### Scenario: The hops a message took are handed in

- **WHEN** the program half sends on `news` the hops it was handed, written one per line, and `src` sends `a` from its output `out`
- **THEN** `dst` receives the line `<identity of src>/out <identity of echo>/take`

### Requirement: A program half sends only on its outputs

A program half's `send` SHALL open a wire from the named output of its cell to where its `plug` names, send one message with the body, and finish it, giving success when the far end wrote `done`. An empty output or a plug that cannot be opened SHALL give an error with the default and the reason. A port that is not an output SHALL give an error that lists the outputs. A send SHALL NOT wait on its own cell.

#### Scenario: A send on an empty output

- **WHEN** the program half sends on `news`, which holds no plug
- **THEN** `send` gives an error that says `news` is empty and its default is `none`, and nothing is dialled

#### Scenario: A send on a port that is not an output

- **WHEN** the program half sends on `take`
- **THEN** `send` gives an error that names `take` and lists the outputs with their short names

#### Scenario: A send to its own cell

- **WHEN** `news` is plugged to `<identity of echo>/take` and the program half sends on it
- **THEN** `send` gives an error at once that says a program half cannot send to its own cell, and nothing is dialled

### Requirement: A program half reads its own description

A program half's `describe` SHALL give the text form of its cell's description as it is at the call.

#### Scenario: A program half that describes itself

- **WHEN** the program half sends on `news` what `describe` gives, after `echo`'s `take` was admitted for another identity by a rewrite
- **THEN** `dst` receives exactly the text form of `echo`'s description as it is after the rewrite

### Requirement: A program half reaches nothing but its board

The room SHALL give a component no import but `board`. Every other import SHALL be defined so that calling it traps, and a component that calls one SHALL be stopped with its cell, the stream it was taking refused with the reason `room`, and the starter's report handed one line that names the import. A program half SHALL get no file, socket, clock, randomness, environment or endpoint.

#### Scenario: A component that tries to read a file

- **WHEN** the program half, at the input `file`, calls the import `wasi:filesystem/preopens@0.2.0` `get-directories`, and `src` sends `a` to `file` and finishes
- **THEN** the cell is stopped, `src`'s finish gives the reason `room`, and the report names `wasi:filesystem/preopens@0.2.0` and `get-directories`

#### Scenario: A component that tries to open a socket

- **WHEN** the program half, at the input `net`, calls the import `wasi:sockets/tcp-create-socket@0.2.0` `create-tcp-socket`
- **THEN** the cell is stopped, and the report names `wasi:sockets/tcp-create-socket@0.2.0` and `create-tcp-socket`

#### Scenario: A component that imports what it never calls

- **WHEN** a component imports `wasi:cli/stderr@0.2.0` and never calls it, and `src` sends `a` to its `take`
- **THEN** the cell starts, `a` is taken, and `src`'s finish succeeds

### Requirement: A program half may refuse a message

When `take` gives an error, the room SHALL refuse the stream with the reason `room`, read no more of it, and hand the starter's report one line that names the input, the opener and the error's text. The cell SHALL go on running.

#### Scenario: A message refused by the program half

- **WHEN** the program half's `take` gives the error `no` for the body `x`, and `src` sends `x` to `echo.take` and finishes
- **THEN** `src`'s finish gives the reason `room`, the report names `take`, the identity of `src` and `no`, and a later stream from `src` with `a` is taken

### Requirement: A program half that fails stops its cell

When a call into the component traps, the room SHALL stop the cell, refuse the stream it was taking with the reason `room`, and hand the starter's report one line that says why. A stopped cell SHALL be started again as the same one, with a fresh instance.

#### Scenario: A trap

- **WHEN** the program half executes `unreachable` at the input `fail`, and `src` sends `a` to `fail` and finishes
- **THEN** `src`'s finish gives the reason `room`, the cell is stopped, the report says the program half trapped, and the cell started again takes `a` at `take`

### Requirement: A program half that never returns is stopped with its cell

A component SHALL yield to its caller at least every 10,000 units of fuel, so that a stop reaches a cell whose program half never returns. Stopping such a cell SHALL end the call and drop the instance.

#### Scenario: A program half in a loop

- **WHEN** the program half loops for ever at the input `spin`, `src` sends `a` to `spin`, and the cell is stopped while the call runs
- **THEN** the stop returns, the cell is stopped, and `src`'s stream ends with the link's error

### Requirement: The room used is said

Starting a cell through the room SHALL give the room used, one of `component`, `unconfined` or `none`, with one line that says it, and SHALL hand that line to the starter's report. `component` SHALL say the program half is confined to its board; `unconfined`, that the program half is the starter's code and nothing holds it; `none`, why the program half does not run.

#### Scenario: A component room

- **WHEN** `echo`, whose description names the echo component, is started with its bytes on a build with the feature `wasmtime` and no local document
- **THEN** the room said is `component`, and its line names `echo` and says its program half is confined to its board

#### Scenario: The starter's own code

- **WHEN** a cell with no program is started through the room with an answerer at `take`
- **THEN** the room said is `unconfined`, its line says nothing holds the starter's code, and the answerer is handed each stream at `take`

### Requirement: What cannot run here lowers the result and says so

When the description names a program and no room this build and this machine offer can run it, the cell SHALL still start, describe itself and list its ports; its inputs SHALL be refused with the reason `unanswered`; and the room said SHALL be `none`, naming what is missing and what to do. Answerers handed in for a cell that names a program SHALL be refused at the start.

#### Scenario: A build with no engine

- **WHEN** on a build without the feature `wasmtime`, a cell that names a program is started with its bytes
- **THEN** the cell is running and describes itself, an opener of `take` is refused with `unanswered`, and the room said is `none` and says to build with the feature `wasmtime`

#### Scenario: A machine that offers no component room

- **WHEN** a cell that names a program is started with its bytes and a local document whose `rooms` lists only `sandbox`
- **THEN** the room said is `none` and says the machine offers no room that runs a component

#### Scenario: Answerers for a cell in a room

- **WHEN** a cell that names a program is started with an answerer at `take`
- **THEN** the start is refused, the cell is stopped, and the error names `take` and says the program half answers the inputs of a cell that names one

### Requirement: A held cell's program half reaches out only through its holder

A cell in a room SHALL be started through the wall with its holder's description, unchanged: its program half SHALL reach other cells only by `send`, from its cell's endpoint as the wall narrowed it, and SHALL hold no endpoint, secret or address of its own.

#### Scenario: A held program half cannot send straight out

- **WHEN** `hall` holds `echo`, `echo.news` is plugged straight to `<identity of out>/take`, which admits `echo`, and the program half sends on `news`
- **THEN** `send` gives an error with the default and the link's refusal that `echo` may dial only the identities its caller listed, and `out` is handed nothing

#### Scenario: A held program half through its holder's wall

- **WHEN** `hall` holds `echo`, `echo.news` is plugged to `<identity of hall>/post`, `post` admits `echo` and is plugged to `<identity of out>/take`, which admits `hall`, and the program half sends `a` on `news`
- **THEN** `out` receives `a` with two hops: from `<identity of echo>/news` to `<identity of hall>/post`, then from `<identity of hall>/post` to `<identity of out>/take`

### Requirement: A guest written in another language answers like any cell

A component built from a language other than Rust by that language's own toolchain SHALL be run, confined and stopped by the same room as any other. A component written in C and built with the WASI SDK SHALL be kept as a test fixture of under 2 MB, beside its source and the script that rebuilds it.

#### Scenario: A guest written in C

- **WHEN** the C fixture, whose `take` sends each body on `news` and whose `file` opens a file with the C library, is the program half of `echo`, `src` sends `a` to `take`, and then sends `b` to `file`
- **THEN** `dst` receives `a`, and the second stream's finish gives the reason `room`, with the cell stopped and the report naming an import of `wasi:filesystem`

### Requirement: The same room in one process and across a link

A cell in a room SHALL behave the same on the link's memory body and on its network body: the same messages taken and sent, the same refusals, stops and reports.

#### Scenario: The exit test

- **WHEN** `hall` holds `echo`, whose program half is the echo component, `hall.door` admits `out` and is plugged to `<identity of echo>/take`, `echo.take` admits `hall`, `echo.news` is plugged to `<identity of hall>/post`, `post` admits `echo` and is plugged to `<identity of out>/back`, `back` admits `hall`, and on the memory body and on the network body on loopback `out` sends `a` through `door`, then sends `b` through a second socket to `echo.file`
- **THEN** in both runs the room said is `component`, `out` receives `a` at `back` with the two hops through `post`, and the second crossing stops `echo`, with the report naming the filesystem import

### Requirement: The room builds natively, for the browser and as a component

The crate SHALL build for the host, for `wasm32-unknown-unknown` and for `wasm32-wasip2` with no feature set, and its default build SHALL bring in neither the engine nor the link's network body. The engine SHALL come only with the feature `wasmtime`, on the host. Where the engine is not built, every requirement SHALL hold with the room `none` or `unconfined`.

#### Scenario: The browser target

- **WHEN** the crate is checked for `wasm32-unknown-unknown`
- **THEN** the check succeeds

#### Scenario: The component target

- **WHEN** the crate is checked for `wasm32-wasip2`
- **THEN** the check succeeds

#### Scenario: No engine or network library is brought in

- **WHEN** the dependencies the crate builds for a caller with default features are listed
- **THEN** neither `wasmtime` nor `iroh` is among them, and `tokio`, if it is there, has its `sync` part only

### Requirement: Every error says what to do next

Every error this layer returns SHALL say what was wrong and what the caller is to do, in one line. An error about a program SHALL name the digest; an error about a port SHALL name it and list the ports of the kind wanted with their short names.

#### Scenario: An error about the program's bytes

- **WHEN** a start is refused because the bytes are not the program named
- **THEN** the error is one line that gives both digests and says to hand in the bytes the description names or to name the program again
