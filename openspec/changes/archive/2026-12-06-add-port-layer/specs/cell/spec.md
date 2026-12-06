## MODIFIED Requirements

### Requirement: A cell has two halves

A cell SHALL have a description, which is what it is: its identity, its name, what the layers above declare of it, and what it says of itself. Everything else a cell has (its secret, the addresses it can be dialled at, whether it is running) SHALL be its local half and SHALL NOT appear in its description. The identity SHALL be the link identity of the cell's secret.

#### Scenario: Where it runs is not in what it is

- **WHEN** a cell running on the network body gives its description
- **THEN** the description holds its identity and its name, holds none of its addresses, and is equal to the description the cell gave while stopped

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

### Requirement: The folder home is two files

The folder home SHALL hold exactly two files: `secret`, the secret as 64 lowercase hexadecimal characters and a line feed, and `description.md`, the description in its text form. On Unix the file `secret` SHALL be created readable and writable by its owner only (mode `0600`).

#### Scenario: Made in a folder

- **WHEN** a cell named `ada` is made in an empty folder on a Unix host with a fresh secret
- **THEN** the folder holds the files `secret` and `description.md` and nothing else, `secret` has mode `0600`, and `description.md` holds the cell's identity and the name `ada`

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

### Requirement: A cell answers only the admitted

A cell SHALL answer only the identities its caller admitted when it was started, by the link's own admission. With no admission given it SHALL answer nobody. Starting SHALL add to what the endpoint accepts the protocol label `conky/cell/1` and each label a layer above registered, and SHALL change nothing else of the admission the caller gave.

#### Scenario: An asker that is not admitted

- **WHEN** an asker whose identity the cell's caller did not admit dials the cell
- **THEN** no description is sent, and the asker's error says it was refused and that the cell's caller is to admit its identity

#### Scenario: Nobody is admitted by default

- **WHEN** a cell is started with no admission given and any asker dials it
- **THEN** the asker is refused

## ADDED Requirements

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
