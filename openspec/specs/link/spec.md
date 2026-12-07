# link Specification

## Purpose

The link is the lowest layer of the runtime: bytes between two endpoints, each named by a key and each proven to the other. It gives the layers above a way to reach across a process, a machine or a network without knowing which, and it has no knowledge of cells, records or pages.

## Requirements

### Requirement: An endpoint is named by its key

An endpoint SHALL be made from a 32-byte ed25519 secret supplied by the caller, and its identity SHALL be the matching public key. The identity SHALL have one text form, 64 lowercase hexadecimal characters, that reads back to the same identity. The link SHALL NOT read a key from a file, the environment or any setting of the machine.

#### Scenario: The same secret gives the same identity

- **WHEN** two endpoints are made from the same 32 bytes, in two processes
- **THEN** their identities are equal, and the text form of one reads back to the identity of the other

#### Scenario: An identity that is not one

- **WHEN** text that is not 64 lowercase hexadecimal characters, or that is not a valid public key, is read as an identity
- **THEN** the result is an error that says what form an identity has

#### Scenario: A fresh key on a native target

- **WHEN** a caller on a native target asks for a new secret
- **THEN** 32 bytes from the operating system's randomness are returned, and two requests give different bytes

### Requirement: The secret key never appears in output

The link SHALL NOT include a secret key in any error, in any debug or display form of an endpoint, or in any bytes it sends.

#### Scenario: An endpoint is printed

- **WHEN** an endpoint is formatted for display and for debugging
- **THEN** the output holds its identity and no byte sequence of its secret

### Requirement: Endpoints are independent values

A process SHALL be able to hold any number of endpoints at once. No endpoint SHALL share state with another except through a connection between them.

#### Scenario: Closing one leaves the others

- **WHEN** three endpoints are open in one process, each connected to both of the others, and one is closed
- **THEN** the other two see the connection to it end, and the connection between them still carries bytes, before and after the close

### Requirement: One contract has a memory body and a network body

The link SHALL offer a memory body, which connects endpoints inside one process and needs no network, no file system and no clock, and a network body, which connects endpoints across processes and machines. Every requirement of this capability SHALL hold for both, and one suite of tests SHALL be run against both.

#### Scenario: The same exchange over both bodies

- **WHEN** the same test dials, exchanges bytes and closes, once over the memory body and once over the network body on the loopback address
- **THEN** the caller sees the same results in the same order

### Requirement: An endpoint says where it can be reached

An endpoint SHALL give its addresses: what another endpoint needs, besides the identity, in order to dial it. The addresses SHALL be plain values a caller can pass to another process.

#### Scenario: Addresses are handed to a second process

- **WHEN** an endpoint's identity and addresses are passed to a second process as text
- **THEN** an endpoint there dials it with those values and is connected

### Requirement: A connection proves each end to the other

Dialling SHALL name the identity of the endpoint wanted. A connection SHALL be made only with an endpoint that holds the secret key of that identity, and the endpoint that accepts SHALL be given the proven identity of the one that dialled before any byte of a stream is delivered.

#### Scenario: Each end knows the other

- **WHEN** endpoint A dials endpoint B by B's identity and B accepts
- **THEN** A's connection reports B's identity and B's connection reports A's identity

#### Scenario: The wrong endpoint answers

- **WHEN** A dials B's identity at the address of endpoint C, which holds a different key
- **THEN** no connection is made, no stream is opened, and A's error is the wrong-endpoint error, which says that the endpoint at that address is not the one named and is not the error for nothing answering

### Requirement: Reachable does not mean admitted

An endpoint SHALL accept a connection only from an identity on the list of identities its caller gave it, or for which its caller's decision, asked with the identity, was yes. With no list and no decision an endpoint SHALL admit nobody. A refused caller SHALL be told it was refused and SHALL receive nothing else.

#### Scenario: A listed caller is admitted

- **WHEN** B admits A's identity and A dials B
- **THEN** the connection is made

#### Scenario: An unlisted caller is refused

- **WHEN** D, whose identity B does not admit, dials B
- **THEN** no connection is made, B's caller sees no stream from D, and D's error says that B refused it

#### Scenario: Nobody is admitted by default

- **WHEN** an endpoint is made with no list and no decision, and another endpoint dials it
- **THEN** the dial is refused

### Requirement: A connection is for a named protocol

A dial SHALL name a protocol as a short text label. An endpoint SHALL accept a connection only for a label it was told to accept.

#### Scenario: A protocol the endpoint does not speak

- **WHEN** A dials B for the label `conky/other/0` and B accepts only `conky/test/0`
- **THEN** no connection is made and A's error names the label that was refused

### Requirement: A stream carries bytes in order and unchanged

Either end of a connection SHALL be able to open a stream that carries bytes both ways. Bytes written at one end SHALL be read at the other in the same order and unchanged. Finishing the writing side SHALL be seen at the other end as the end of the bytes, after every byte written. A connection SHALL carry several streams at once without mixing them.

#### Scenario: A megabyte arrives unchanged

- **WHEN** one end writes 1,048,576 bytes of a fixed pattern to a stream and finishes it
- **THEN** the other end reads exactly those bytes and then the end of the stream

#### Scenario: Both directions

- **WHEN** the end that accepted a stream writes back on it
- **THEN** the end that opened it reads those bytes

#### Scenario: Two streams at once

- **WHEN** two streams on one connection are written to in alternation
- **THEN** each is read at the other end with only its own bytes, in order

### Requirement: A stream splits into halves that work at once

A stream SHALL split into an owned reading half and an owned writing half. Each half SHALL be usable from its own task while the other is in use, and finishing the writing half SHALL finish the stream's writing side as finishing the whole stream does.

#### Scenario: A stream splits into halves

- **WHEN** both ends of one stream are split, and each end's writing half sends one megabyte in one task while its reading half reads in another
- **THEN** each end reads exactly the bytes the other wrote, in order, and then the end of the stream

### Requirement: Work on the link can be spawned

Every future the contract returns SHALL be `Send`, and the endpoint, connection, stream and its halves SHALL be `Send` and `'static`, so that code generic over a body can run its work as tasks on a multi-thread runtime.

#### Scenario: The futures can be spawned

- **WHEN** generic code dials, accepts, opens and accepts streams, writes, reads and closes, each in a spawned task on a multi-thread runtime
- **THEN** it compiles for both bodies and the bytes arrive

### Requirement: A failure is said and never looks like an end

When a connection or a stream ends for any reason other than the writer finishing it, the reader SHALL get an error and SHALL NOT get the end of the stream. A dial that cannot be completed within the time the caller allows SHALL fail with an error. The memory body SHALL let a test make a link drop bytes, stall or be cut at a chosen point.

#### Scenario: Cut in the middle

- **WHEN** a link is cut after half of a stream's bytes have been written
- **THEN** the reader gets an error that says the link was lost, and does not get the end of the stream

#### Scenario: The other end closes without finishing

- **WHEN** one endpoint is closed while the other is reading a stream that was not finished
- **THEN** the reader gets an error that says the other end closed

#### Scenario: Nobody there

- **WHEN** an endpoint dials an address where nothing listens, allowing one second
- **THEN** the dial fails within about one second with an error that says nothing answered there and that the address is to be checked

#### Scenario: A stalled link

- **WHEN** a link is made to stall and a read is given half a second
- **THEN** the read fails with an error that says no bytes arrived in the time allowed

### Requirement: With defaults nothing leaves the machine

An endpoint of the network body made with default settings SHALL listen on the loopback address only and SHALL use no relay, no address lookup service and no port mapping. Listening on another address, and using a relay, SHALL each need a setting the caller gives.

#### Scenario: Default settings

- **WHEN** an endpoint of the network body is made with default settings
- **THEN** every address it reports is a loopback address, and it has no relay and no address lookup configured

#### Scenario: A caller opens it up

- **WHEN** an endpoint is made with a setting that names an address to listen on
- **THEN** it reports that address

### Requirement: Closing is clean

Closing an endpoint SHALL end its connections, SHALL be seen at each other end, and SHALL leave nothing listening. Using a closed endpoint SHALL be an error that says it is closed.

#### Scenario: Closed and dialled again

- **WHEN** an endpoint is closed and another endpoint then dials its old address
- **THEN** the dial fails as it does where nothing listens

### Requirement: The link builds natively, for the browser and as a component

The crate SHALL build for the host with both bodies, for `wasm32-unknown-unknown` with both bodies, and for `wasm32-wasip2` with the memory body. The memory body SHALL need nothing a target lacks.

#### Scenario: The browser target

- **WHEN** the crate is checked for `wasm32-unknown-unknown` with its default features
- **THEN** the check succeeds

#### Scenario: The component target

- **WHEN** the crate is checked for `wasm32-wasip2` with the network body left out
- **THEN** the check succeeds

### Requirement: Every error says what to do next

Every error the link returns SHALL say what was wrong and what the caller is to do about it, in one line, and SHALL NOT pass on the text of an error from a dependency by itself.

#### Scenario: A dial with no address

- **WHEN** an endpoint of the network body dials an identity with no address given
- **THEN** the error says that this layer does not find peers and that an address is to be given with the identity

### Requirement: An endpoint dials only whom its caller lets it

An endpoint's caller MAY give it a list of the identities it may dial. With such a list, a dial to an identity not on it SHALL be refused before anything is sent or any address is tried, with an error that names the identity and says the endpoint was opened to dial only the identities its caller listed. With no list an endpoint SHALL dial any identity, as before. Both bodies SHALL decide alike.

#### Scenario: A listed identity is dialled

- **WHEN** A is opened with a dial list that holds B's identity, and B admits A
- **THEN** A's dial of B is connected, on the memory body and on the network body on the loopback address

#### Scenario: An unlisted identity is not dialled

- **WHEN** A is opened with a dial list that holds only B's identity, and A dials C, which admits A
- **THEN** no connection is made, C's caller sees nothing from A, and A's error names C's identity and says A may dial only the identities its caller listed, on both bodies

#### Scenario: Any identity by default

- **WHEN** A is opened with no dial list and dials C, which admits A
- **THEN** the connection is made
