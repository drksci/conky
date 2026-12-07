# cell Specification

## Purpose

The cell is the unit that sits on the link: one keyed, named thing with a life of its own. Its description travels and its secret stays in its home, it can be stopped and started again with the same identity, and it answers one question, describe yourself. Every entity in the runtime is a cell, and the layers above give it ports, plugs, walls and what it holds.

## Requirements

### Requirement: A cell has two halves

A cell SHALL have a description, which is what it is: its identity, its name, what the layers above declare of it, and what it says of itself. Everything else a cell has (its secret, the addresses it can be dialled at, whether it is running) SHALL be its local half and SHALL NOT appear in its description. The identity SHALL be the link identity of the cell's secret.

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

A description SHALL have one text form: a document in the form of a page, in UTF-8, of at most 4096 bytes in all. The document SHALL be a line `---`, the frontmatter, a line `---`, and then the body, with every line ended by a line feed. The first field of the frontmatter SHALL be `cell: 1`, and the fields `identity` and `name` SHALL each appear once, with the value on the field's own line. The body SHALL be Markdown text, MAY be empty, and when it is not empty SHALL end with a line feed.

#### Scenario: A description is written and read back

- **WHEN** a cell named `ada` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and nothing else
- **THEN** the text form of its description is exactly the five lines `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada` and `---`, each ended by a line feed
- **AND** reading that text gives a description equal to the cell's

#### Scenario: A description with a body

- **WHEN** a cell named `ada` is made with the body `I keep the door.`
- **THEN** the last line of its description, after the second `---`, is `I keep the door.` ended by a line feed, and reading the text gives back that body

#### Scenario: A field from a later layer

- **WHEN** a valid description with one more field line, `colour: green`, is read
- **THEN** the description is read with no error and gives its identity and its name

#### Scenario: Text that is not a description

- **WHEN** text is read that is longer than 4096 bytes, or whose first field is not `cell: 1`, or that lacks `identity` or `name`, or whose body does not end with a line feed
- **THEN** the result is an error that says which of these was wrong and what form a description has

#### Scenario: Text that is not a page

- **WHEN** text is read that does not start with the line `---`, or whose frontmatter has no closing line `---`
- **THEN** the error holds the reference's text for it, `page does not start with frontmatter` or `frontmatter is not closed`, and says what form a description has

### Requirement: A home keeps a cell on this machine

A home SHALL keep a cell's secret and its description between runs, and nothing else. One contract SHALL have two bodies: a memory home, which is a value the caller holds, and a folder home, which is a folder the caller names. There SHALL be no global home, and the cell SHALL NOT read a secret from the environment or from any place the caller did not name.

#### Scenario: Two homes side by side

- **WHEN** two cells are made in two memory homes and two more in two folders, in one process
- **THEN** each home opens to its own cell, and removing one home leaves the other three as they were

### Requirement: The folder home is two files

The folder home SHALL hold exactly two files: `secret`, the secret as 64 lowercase hexadecimal characters and a line feed, and `description.md`, the description in its text form. On Unix the file `secret` SHALL be created readable and writable by its owner only (mode `0600`). A rewrite SHALL replace `description.md` whole and SHALL leave the folder holding the same two files.

#### Scenario: Made in a folder

- **WHEN** a cell named `ada` is made in an empty folder on a Unix host with a fresh secret
- **THEN** the folder holds the files `secret` and `description.md` and nothing else, `secret` has mode `0600`, and `description.md` holds the cell's identity and the name `ada`

#### Scenario: Rewritten in a folder

- **WHEN** a cell made in a folder on a Unix host is rewritten
- **THEN** the folder holds the files `secret` and `description.md` and nothing else, `secret` is unchanged with mode `0600`, and `description.md` holds the rewritten description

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

- **WHEN** a folder that holds `secret` and no `description.md`, or `description.md` and no `secret`, is opened
- **THEN** the result is an error that names the file that is missing

#### Scenario: A description that is not the secret's

- **WHEN** a folder is opened whose `description.md` names an identity other than that of its `secret`
- **THEN** the result is an error that says the two do not belong together, and no cell is given

### Requirement: A cell is started and stopped as the same one

A cell SHALL be either stopped or running, and SHALL be stopped when it is made or opened. Starting SHALL open one endpoint of the link from the cell's secret, on the body the caller chooses. A running cell SHALL say the addresses it can be dialled at. Stopping SHALL close that endpoint. A cell SHALL have the same identity after any number of stops and starts, in the same process or another, and the same description unless the description was rewritten in between.

#### Scenario: Stopped and started again

- **WHEN** a running cell is asked to describe itself, is stopped, is started again, and is asked again at the addresses it then gives
- **THEN** the two descriptions are equal, and the identity the link proves is the same both times

#### Scenario: Rewritten while stopped

- **WHEN** a stopped cell is rewritten, started, and asked to describe itself
- **THEN** the asker receives the rewritten description, and the identity the link proves is the cell's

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

A cell SHALL answer only the identities its description admits, judged at each connection from the description as it is then: those its `admit` field lists and those the layers above read from it. A start whose link settings admit an identity or carry a decision SHALL be refused. With nothing admitted on the page a cell SHALL answer nobody. Starting SHALL add the label `conky/cell/1` and each registered label.

#### Scenario: An asker that is not admitted

- **WHEN** an asker whose identity the cell's description does not admit dials the cell
- **THEN** no description is sent, and the asker's error says it was refused and that its identity is to be written in the cell's `admit`

#### Scenario: Nobody is admitted by default

- **WHEN** a cell whose description admits nobody is started and any asker dials it
- **THEN** the asker is refused

#### Scenario: Admission set in code

- **WHEN** a cell is started with link settings that admit an identity, or with a decision
- **THEN** the start is refused, the cell is stopped, and the error says that who a cell admits is written in its description's `admit`

#### Scenario: Admitted by a rewrite while running

- **WHEN** a running cell whose description admits nobody is rewritten so that its `admit` field lists an asker, and the asker then asks it to describe itself
- **THEN** the description is given, with no restart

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

### Requirement: The frontmatter is a block mapping of fields

The frontmatter of a description SHALL be a YAML block mapping. Each of its lines SHALL be a field line or a line under a field. A field line SHALL be a field name of lowercase letters, digits, hyphens and underscores that starts with a letter, a colon, and then one space and a value or nothing. A line under a field SHALL start with a space or a hyphen and belongs to the field line above it. No field SHALL appear twice, and `cell`, `identity` and `name` SHALL have no line under them.

#### Scenario: A frontmatter line that is not one

- **WHEN** a description is read whose frontmatter holds an empty line, a line that starts with a tab or with `#`, a field name with a capital letter, the field `name` twice, or a line under `name`
- **THEN** the result is an error that says which of these was wrong and what form the frontmatter has

### Requirement: A value is written plain or in single quotes

A value SHALL be written plain when it starts with a letter, holds only letters, digits, spaces and the characters `_`, `-`, `.`, `/` and `+`, and is not `true`, `false` or `null` in any letter case. Any other value SHALL be written between single quotes, with each single quote in it doubled. A reader SHALL accept a value in either writing, and SHALL refuse a plain value that this rule would have quoted.

#### Scenario: A value that needs quotes

- **WHEN** cells are made with the names `it's: me`, `true` and `7 of 9`
- **THEN** their descriptions hold the lines `name: 'it''s: me'`, `name: 'true'` and `name: '7 of 9'`, and each description reads back to the name the cell was made with

#### Scenario: An identity that starts with a digit

- **WHEN** a cell is made whose identity starts with a digit
- **THEN** the identity is written between single quotes, and the description reads back to that identity

#### Scenario: A plain value that should have been quoted

- **WHEN** a description is read that holds the line `name: true`, `name: 7 of 9` or `name: a: b`
- **THEN** the result is an error that says the value is to be written between single quotes

### Requirement: A field from a layer above is kept

A field of the frontmatter that the cell does not know SHALL be kept as it was written, with every line under it, so that a layer above can declare something there. Reading a description and writing it again SHALL give the same bytes, and two descriptions SHALL be equal only when their text forms are.

#### Scenario: The same bytes come back

- **WHEN** a valid description is read that holds, after `name`, the field line `colour: green` and the field line `ports:` with the three lines `- name: greet`, `  kind: in` and `  type: text/plain` under it, and is written again
- **THEN** the text written is exactly the bytes that were read

#### Scenario: Two descriptions that differ in a kept field

- **WHEN** two descriptions with one identity and one name are read, one with the field `colour: green` and one with `colour: blue`
- **THEN** the two descriptions are not equal

### Requirement: A cell is made with what the layers above declare

Making a cell MAY take a body and further fields for the description, each as a field line and the lines under it, as a layer above writes them. Making SHALL refuse a further field named `cell`, `identity` or `name`, a further field given twice, lines that are not a field of the frontmatter's form, and a description that would be longer than 4096 bytes.

#### Scenario: Made with a further field and a body

- **WHEN** a cell is made with the further field `colour: green` and the body `I keep the door.`, and its home is opened
- **THEN** the description of the cell opened holds that field and that body, and is equal to the description of the cell made

#### Scenario: A further field that is not one

- **WHEN** a cell is made with a further field named `name`, with the same further field twice, with further lines that start with a tab, or with a body that brings the description to 4097 bytes
- **THEN** no cell is made, nothing is written to the home, and the error says which of these was wrong and what a further field may be

### Requirement: A stop during a start is honoured

A stop that arrives while a start is under way SHALL NOT be dropped. The start SHALL be refused, the endpoint it opened SHALL be closed, and the cell SHALL be stopped.

#### Scenario: Stopped while starting

- **WHEN** a cell is started with an opening that waits, the cell is stopped while the opening waits, and the opening then gives its endpoint
- **THEN** the start returns an error that says the cell was stopped while it was starting and is to be started again if it is wanted, the cell is stopped, and a dial to the addresses of that endpoint fails as it does where nothing listens

### Requirement: A cell answers further labels for the layer above

Starting SHALL take, from a layer above, any number of further protocol labels, each with an answerer: work that is handed every admitted connection made for that label. The cell SHALL drive each answerer within its life, SHALL count the connection among those it holds, and SHALL end it when the cell is stopped. Starting SHALL refuse the label `conky/cell/1` and a label registered twice. A connection for a label that nobody registered SHALL NOT be made.

#### Scenario: A registered label is answered

- **WHEN** a cell is started with the label `conky/test/0` and an answerer that writes back what it reads, its life is driven, and an admitted endpoint dials it for `conky/test/0` and writes `ping`
- **THEN** the endpoint reads `ping` back, and an asker on `conky/cell/1` still receives the cell's description

#### Scenario: A label nobody registered

- **WHEN** an admitted endpoint dials that cell for the label `conky/other/0`
- **THEN** no connection is made, and the dialler's error names the label that was refused

#### Scenario: A label that cannot be registered

- **WHEN** a cell is started with an answerer for `conky/cell/1`, or with two answerers for `conky/test/0`
- **THEN** the start is refused, the cell is stopped, and the error names the label and says a label is registered once and `conky/cell/1` is the cell's own

#### Scenario: Stopping ends what a label holds

- **WHEN** an endpoint holds an open connection for `conky/test/0` and the cell is stopped
- **THEN** the endpoint sees the connection end, and the cell's life ends without an error

### Requirement: A cell lends its endpoint to the layer above

A running cell SHALL dial, for a layer above, the endpoint of an identity at the addresses given, for a protocol label, within the time allowed, from its own endpoint. The connection SHALL prove the cell's identity to the other end. A stopped cell SHALL refuse.

#### Scenario: Dialled from a running cell

- **WHEN** a running cell dials an endpoint that admits it, for the label `conky/test/0`
- **THEN** the connection is made, and the other end reports the cell's identity as the one that dialled

#### Scenario: Dialled from a stopped cell

- **WHEN** a stopped cell is asked to dial
- **THEN** no dial is made, and the error says the cell is not running and is to be started first

### Requirement: A description is rewritten through its cell

A cell SHALL take a rewrite of its description, whether it is stopped or running: a change from its current description to a new one, given by a layer above. Rewrites of one cell SHALL be made one at a time, each from the description the one before left. The new description SHALL keep the field `cell: 1`, the identity and the name, SHALL have the form of a description, and SHALL be at most 4096 bytes. A refused rewrite SHALL leave the home and the cell as they were.

#### Scenario: A rewrite that is refused

- **WHEN** a cell is rewritten to a description with another identity, another name, a first field other than `cell: 1`, a frontmatter line that is not one, or 4097 bytes
- **THEN** the rewrite is refused, the home and the cell still hold the description they held, and the error says which of these was wrong and that a rewrite keeps the cell's identity and name

#### Scenario: Two rewrites at once

- **WHEN** two tasks rewrite one cell at once, one adding the field `colour: green` and the other the field `size: small`
- **THEN** the description afterwards holds both fields, in the home and in the cell

### Requirement: A rewrite is kept whole and given after

The home SHALL keep the new description before a rewrite returns, and SHALL replace the old one whole, so that whoever reads the home finds the old description or the new one and never part of either. From then on the cell SHALL give the new description to every asker and to every layer above.

#### Scenario: Rewritten and opened again

- **WHEN** a cell made in a folder home with the further field `colour: green` is rewritten to hold `colour: blue`, and the home is then opened by a second process
- **THEN** the description of the cell opened holds `colour: blue`, its identity and its name are those of the cell made, and the folder holds the files `secret` and `description.md` and nothing else

#### Scenario: A running cell gives the rewritten description

- **WHEN** a running cell on the memory body is rewritten, and an admitted asker then asks it to describe itself
- **THEN** the asker receives the rewritten description, with no stop and no start between

#### Scenario: A home that cannot be written

- **WHEN** a cell in a folder home that the process may no longer write to is rewritten
- **THEN** the error names the file that could not be written and says to make the folder writable or to use the memory home, and the cell still gives the description it gave before

### Requirement: A description admits by a plain list

A description MAY hold the field `admit`, once: identities separated by one space, written by the description's rule for a value, none twice. It lists who may reach the cell at the link and ask it to describe itself. A description with no `admit` field SHALL admit nobody by it. A value that is not such a list SHALL be refused when the description is read, with a reason that says the form.

#### Scenario: An admit field in a description

- **WHEN** a cell named `ada` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and the further field `admit` with the value `fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada`, `admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`, `---`

#### Scenario: An admit field that is not one

- **WHEN** a description is read whose `admit` holds text that is not an identity, two spaces between identities, or one identity twice
- **THEN** it is refused, and the reason says that `admit` is identities separated by one space, none twice
