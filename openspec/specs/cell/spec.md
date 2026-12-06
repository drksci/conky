# cell Specification

## Purpose

The cell is the unit that sits on the link: one keyed, named thing with a life of its own. Its description travels and its secret stays in its home, it can be stopped and started again with the same identity, and it answers one question, describe yourself. Every entity in the runtime is a cell, and the layers above give it ports, plugs, walls and what it holds.

## Requirements

### Requirement: A cell has two halves

A cell SHALL have a description, which is what it is: its identity and its name. Everything else a cell has (its secret, the addresses it can be dialled at, whether it is running) SHALL be its local half and SHALL NOT appear in its description. The identity SHALL be the link identity of the cell's secret.

#### Scenario: Where it runs is not in what it is

- **WHEN** a cell running on the network body gives its description
- **THEN** the description holds its identity and its name, holds none of its addresses, and is equal to the description the cell gave while stopped

### Requirement: A name is plain and fixed

A cell's name SHALL be 1 to 64 characters with no control character and no space at its start or end. It SHALL be given when the cell is made and SHALL NOT change at this layer. A name is a label: two cells MAY have the same name, and only the identity tells them apart.

#### Scenario: A name that is not one

- **WHEN** a cell is made with an empty name, a name of 65 characters, a name that holds a line feed, or a name that starts with a space
- **THEN** no cell is made, nothing is written to the home, and the error says what a name may be

#### Scenario: Two cells with one name

- **WHEN** two cells are made with the name `ada` and different secrets
- **THEN** both are made, and their descriptions differ in the identity only

### Requirement: A description has one text form

A description SHALL have one text form, in UTF-8, of at most 4096 bytes. Each line SHALL be a field name of lowercase letters and hyphens, a colon, one space, the value, and a line feed. The first line SHALL be `cell: 1`. The fields `identity` and `name` SHALL each appear exactly once. A reader SHALL skip a line whose field it does not know, so that a later layer can add one.

#### Scenario: A description is written and read back

- **WHEN** a cell named `ada` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60`
- **THEN** the text form of its description is exactly the three lines `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a` and `name: ada`, each ended by a line feed
- **AND** reading that text gives a description equal to the cell's

#### Scenario: A field from a later layer

- **WHEN** a valid description with one more line, `colour: green`, is read
- **THEN** the result is the description without that field, and no error

#### Scenario: Text that is not a description

- **WHEN** text is read that is longer than 4096 bytes, or whose first line is not `cell: 1`, or that lacks `identity` or `name`, or holds either twice
- **THEN** the result is an error that says which of these was wrong and what form a description has

### Requirement: A home keeps a cell on this machine

A home SHALL keep a cell's secret and its description between runs, and nothing else. One contract SHALL have two bodies: a memory home, which is a value the caller holds, and a folder home, which is a folder the caller names. There SHALL be no global home, and the cell SHALL NOT read a secret from the environment or from any place the caller did not name.

#### Scenario: Two homes side by side

- **WHEN** two cells are made in two memory homes and two more in two folders, in one process
- **THEN** each home opens to its own cell, and removing one home leaves the other three as they were

### Requirement: The folder home is two files

The folder home SHALL hold exactly two files: `secret`, the secret as 64 lowercase hexadecimal characters and a line feed, and `description`, the description in its text form. On Unix the file `secret` SHALL be created readable and writable by its owner only (mode `0600`).

#### Scenario: Made in a folder

- **WHEN** a cell named `ada` is made in an empty folder on a Unix host with a fresh secret
- **THEN** the folder holds the files `secret` and `description` and nothing else, `secret` has mode `0600`, and `description` holds the cell's identity and the name `ada`

### Requirement: A cell is made once and opened after

Making a cell SHALL take the home, the name and a secret supplied by the caller; on a native target the caller MAY ask for a fresh secret instead. Making SHALL refuse a home that already holds anything of a cell. Opening SHALL give the cell a home holds, and SHALL refuse a home that holds no cell, part of one, or a description whose identity is not that of the secret beside it.

#### Scenario: Opened from its home

- **WHEN** a cell is made in a home and the home is then opened, in a folder by a second process and in memory by the same one
- **THEN** the cell opened has the identity and the name of the cell made

#### Scenario: A home that already holds a cell

- **WHEN** a cell is made in a home that already holds one
- **THEN** the making is refused, the home is unchanged, and the error says to open the cell that is there or to name another home

#### Scenario: A home that holds no cell

- **WHEN** an empty home is opened
- **THEN** the result is an error that says no cell is there and that one is to be made first

#### Scenario: A home that holds part of a cell

- **WHEN** a folder that holds `secret` and no `description`, or `description` and no `secret`, is opened
- **THEN** the result is an error that names the file that is missing

#### Scenario: A description that is not the secret's

- **WHEN** a folder is opened whose `description` names an identity other than that of its `secret`
- **THEN** the result is an error that says the two do not belong together, and no cell is given

### Requirement: A cell is started and stopped as the same one

A cell SHALL be either stopped or running, and SHALL be stopped when it is made or opened. Starting SHALL open one endpoint of the link from the cell's secret, on the body the caller chooses. A running cell SHALL say the addresses it can be dialled at. Stopping SHALL close that endpoint. A cell SHALL have the same identity and the same description after any number of stops and starts, in the same process or another.

#### Scenario: Stopped and started again

- **WHEN** a running cell is asked to describe itself, is stopped, is started again, and is asked again at the addresses it then gives
- **THEN** the two descriptions are equal, and the identity the link proves is the same both times

#### Scenario: Started again in another process

- **WHEN** a cell made in a folder by one process is opened and started by another
- **THEN** an asker that admitted and dialled the first identity reaches it and reads the same description

#### Scenario: A stopped cell answers nobody

- **WHEN** a cell is stopped and an asker dials its old addresses
- **THEN** the dial fails as it does at the link where nothing listens

#### Scenario: Started twice

- **WHEN** a running cell is started
- **THEN** the start is refused with an error that says the cell is running and is to be stopped first, and the running cell still answers

#### Scenario: Stopped twice

- **WHEN** a stopped cell is stopped
- **THEN** nothing happens and no error is returned

### Requirement: The caller drives a cell's life

The cell SHALL NOT start a thread, a runtime or a program. Starting SHALL hand the caller the cell's life as work to drive, as a task or as the whole of a process, and that work SHALL end when the cell is stopped.

#### Scenario: A life that is driven

- **WHEN** a cell is started, its life is driven as a task, an asker is answered, and the cell is stopped
- **THEN** the task ends without an error

#### Scenario: A life that nobody drives

- **WHEN** a cell is started and its life is not driven
- **THEN** an admitted asker that asks with a time allowed gets the link's error for time running out, and no description

### Requirement: A cell describes itself

A running cell SHALL answer the question "describe yourself", which is a stream opened on a connection for the protocol label `conky/cell/1`. The asker opens the stream and finishes it without writing. The cell SHALL write the text form of its description to that stream and finish it, and SHALL read nothing from it. Asking SHALL be possible from any endpoint of the link and from a running cell.

#### Scenario: Two cells in two processes

- **WHEN** two cells, each running in its own process on the network body and each admitting the other's identity, each ask the other to describe itself
- **THEN** each receives a description that holds the other's identity and the other's name

#### Scenario: The same exchange on the memory body

- **WHEN** two cells running in one process on the memory body, each admitting the other, each ask the other to describe itself
- **THEN** each receives the description the other's home holds

#### Scenario: An endpoint that is not a cell

- **WHEN** an asker dials an endpoint of the link that does not accept `conky/cell/1`
- **THEN** the error says that what answered is not a cell that speaks `conky/cell/1`

### Requirement: A cell answers only the admitted

A cell SHALL answer only the identities its caller admitted when it was started, by the link's own admission. With no admission given it SHALL answer nobody. Starting SHALL add the protocol label `conky/cell/1` to what the endpoint accepts and SHALL change nothing else of the admission the caller gave.

#### Scenario: An asker that is not admitted

- **WHEN** an asker whose identity the cell's caller did not admit dials the cell
- **THEN** no description is sent, and the asker's error says it was refused and that the cell's caller is to admit its identity

#### Scenario: Nobody is admitted by default

- **WHEN** a cell is started with no admission given and any asker dials it
- **THEN** the asker is refused

### Requirement: An asker checks what it is told

An asker SHALL accept a description only when it is well formed, is at most 4096 bytes, and names the identity the link proved for the connection. Otherwise the asker SHALL return an error and no description, and SHALL read no more than 4096 bytes before it does.

#### Scenario: A description that names another identity

- **WHEN** an endpoint answers on `conky/cell/1` with a well-formed description whose identity is not the endpoint's own
- **THEN** the asker's error says the description is not that of the cell reached, and names both identities

#### Scenario: An answer that is too long

- **WHEN** an endpoint answers on `conky/cell/1` with 5000 bytes
- **THEN** the asker returns an error that gives the limit, and has read no more than 4097 bytes (one past the limit, which is how a longer answer is told from a full one)

#### Scenario: An answer that is cut short

- **WHEN** the link is cut before the cell finishes its answer
- **THEN** the asker returns the link's error for a lost link, and no description

### Requirement: One asker does not hold up another

A running cell SHALL answer an asker while another asker's connection is open, stalled or unread.

#### Scenario: A stalled asker and a second one

- **WHEN** one admitted asker connects on the memory body and its link is stalled, and a second admitted asker then asks
- **THEN** the second asker receives the description while the first is still stalled

### Requirement: A secret stays in its home

The cell SHALL give its secret to the link endpoint it opens and to its home, and to nothing else. The secret SHALL NOT appear in a description, in any error, in any debug or display form of a cell or a home, or in any byte the cell sends over a link.

#### Scenario: A key is never sent over a link

- **WHEN** two cells exchange descriptions and every byte each wrote to the link is recorded
- **THEN** the recorded bytes hold neither cell's secret, as 32 bytes or as hexadecimal text

#### Scenario: A cell and its home are printed

- **WHEN** a cell and its home are formatted for display and for debugging, stopped and running
- **THEN** the output holds the identity and the name and no form of the secret

### Requirement: The cell builds natively, for the browser and as a component

The crate SHALL build for the host, for `wasm32-unknown-unknown` and for `wasm32-wasip2`, with no feature to set. The cell and the memory home SHALL need nothing a target lacks: no file system, no clock, no randomness and no runtime. The folder home SHALL be built for the host and for `wasm32-wasip2` and SHALL NOT be built for `wasm32-unknown-unknown`, where the memory home stands in. The crate SHALL NOT make a caller build the link's network body.

#### Scenario: The browser target

- **WHEN** the crate is checked for `wasm32-unknown-unknown`
- **THEN** the check succeeds

#### Scenario: The component target

- **WHEN** the crate is checked for `wasm32-wasip2`
- **THEN** the check succeeds

#### Scenario: No network library is brought in

- **WHEN** the dependencies the crate builds for a caller are listed
- **THEN** `iroh` is not among them, and `tokio` is there with its `sync` part only

### Requirement: Every error says what to do next

Every error the cell returns SHALL say what was wrong and what the caller is to do about it, in one line. An error that came from the link SHALL keep the link's meaning, and an error from the file system SHALL name the file and SHALL NOT be passed on by itself.

#### Scenario: A folder that cannot be written

- **WHEN** a cell is made in a folder the process may not write to
- **THEN** the error names the folder, says it could not be written, and says to name a folder that can be or to use the memory home
