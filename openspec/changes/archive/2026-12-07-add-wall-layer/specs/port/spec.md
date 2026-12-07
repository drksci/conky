## MODIFIED Requirements

### Requirement: A port is a name, a kind and a type

A port SHALL have a name, a kind and a type. The name SHALL be 1 to 32 characters of lowercase letters, digits and hyphens, starting with a letter. The kind SHALL be one of `in` (the cell takes something in there), `out` (the cell gives something out there), `slot` (something else must fill it) and `wall` (a socket in the cell's wall, taking in on one face and giving out on the other). The type SHALL be a label of 1 to 64 printable ASCII characters with no space.

#### Scenario: A port is made

- **WHEN** a port is made with the name `greet`, the kind `in` and the type `text/plain`
- **THEN** it is made, and it gives back that name, that kind and that type

#### Scenario: A wall port is made

- **WHEN** a port is made with the name `door`, the kind `wall` and the type `text/plain`
- **THEN** it is made, it gives back that name, that kind and that type, and its kind is written `wall`

#### Scenario: A port that is not one

- **WHEN** a port is made with an empty name, the name `Greet`, the name `9lives`, a name of 33 characters, the kind `inout`, an empty type, a type of 65 characters, or the type `text plain`
- **THEN** no port is made, and the error says which part was wrong and what a name, a kind or a type may be

### Requirement: A board is a cell's ports in one order

A board SHALL be the complete list of a cell's ports. No two ports of a board SHALL have the same name. A board SHALL give its ports in the standard order: every `in` port, then every `out` port, then every `slot` port, then every `wall` port, each kind in the order its ports were declared. Each port SHALL have a short name: the prefix of its kind (`in`, `out`, `slot` or `wall`) and its index among the board's ports of that kind, from 0. A board MAY be empty.

#### Scenario: The standard order and the short names

- **WHEN** a board is made from the ports `news` (`out`), `greet` (`in`), `clock` (`slot`) and `ask` (`in`), declared in that order
- **THEN** the board gives `greet`, `ask`, `news`, `clock` in that order, with the short names `in0`, `in1`, `out0` and `slot0`

#### Scenario: Wall ports come last

- **WHEN** a board is made from the ports `door` (`wall`), `news` (`out`), `post` (`wall`) and `greet` (`in`), declared in that order
- **THEN** the board gives `greet`, `news`, `door`, `post` in that order, with the short names `in0`, `out0`, `wall0` and `wall1`

#### Scenario: Two ports with one name

- **WHEN** a board is made from two ports that are both named `greet`
- **THEN** no board is made, and the error names `greet` and says that a port's name is used once on a board

### Requirement: What answers at an input is given when the cell is started

Starting a cell with its board SHALL take, for each `in` or `wall` port the caller chooses, an answerer: work handed each stream opened to that port, with the port's name and the opener's proven identity. An answerer SHALL be accepted only for a declared `in` or `wall` port. Such a port with no answerer SHALL be listed and SHALL refuse every stream. Answerers SHALL be driven within the cell's life, and this layer SHALL NOT start a thread, a runtime or a program.

#### Scenario: An answerer for a declared input

- **WHEN** a cell whose board declares `greet` (`in`, `text/plain`) is started with an answerer for `greet`, its life is driven, and an admitted cell opens `greet`
- **THEN** the answerer is handed the stream, the name `greet` and the identity the link proved for the opener

#### Scenario: An answerer for a port the board does not declare

- **WHEN** a cell whose board declares only `greet` (`in`) and `news` (`out`) is started with an answerer for `gret`, or with an answerer for `news`
- **THEN** the start is refused, the cell is stopped, and the error names the port given and lists the inputs the board declares

#### Scenario: An input with no answerer

- **WHEN** a cell whose board declares `greet` (`in`, `text/plain`) is started with no answerer, and an admitted cell opens `greet` with the type `text/plain`
- **THEN** the cell is running and lists `greet`, and the stream is refused with the reason `unanswered`

#### Scenario: A wall port is answered as an input is

- **WHEN** a cell whose board declares `door` (`wall`, `text/plain`) is started with an answerer for `door`, and an admitted cell opens `door` naming `text/plain` and writes `a`
- **THEN** the cell answers `ok`, and the answerer is handed the stream, the name `door` and the opener's proven identity, and reads `a`

#### Scenario: A wall port with no answerer

- **WHEN** a cell whose board declares `door` (`wall`, `text/plain`) is started with no answerer, and an admitted cell opens `door` naming `text/plain`
- **THEN** the stream is refused with the reason `unanswered`

### Requirement: Nothing leaves a cell except through a port

A running cell SHALL open a port of another cell only from one of its own ports that faces out, an `out` port, a `slot` or a `wall` port, which the caller names, and the type it sends SHALL be the type its board declares for that port. Opening from a port that is none of these SHALL be refused before any dial is made. The cell layer's one question remains the only other thing a cell sends. A bare endpoint of the link, which has no board, SHALL be able to open a port by naming the type itself.

#### Scenario: From an output to an input

- **WHEN** a running cell whose board declares `news` (`out`, `text/plain`) opens the port `greet` of another cell from `news`
- **THEN** the first line the other cell reads is `greet text/plain`, and the stream is answered

#### Scenario: From a slot to an input

- **WHEN** a running cell whose board declares `next` (`slot`, `text/plain`) opens the port `greet` of another cell from `next`
- **THEN** the first line the other cell reads is `greet text/plain`, and the stream is answered

#### Scenario: From a wall port to an input

- **WHEN** a running cell whose board declares `door` (`wall`, `text/plain`) opens the port `greet` of another cell from `door`
- **THEN** the first line the other cell reads is `greet text/plain`, and the stream is answered

#### Scenario: Opening from a port that is not an output

- **WHEN** a running cell opens another cell's port from `greet`, an `in` port of its own, or from `nws`, which its board does not declare
- **THEN** no connection is dialled, and the error names the port given and lists the outputs, slots and wall ports the board declares

#### Scenario: An output of another type

- **WHEN** a running cell opens `greet` (`in`, `text/plain`) of another cell from its output `picture` (`out`, `image/png`)
- **THEN** the other cell refuses with the reason `type`, and the opener's error lists the other cell's board

#### Scenario: Opening from a stopped cell

- **WHEN** a stopped cell opens a port of another cell
- **THEN** the error says the cell is not running and is to be started first

#### Scenario: A bare endpoint opens a port

- **WHEN** an admitted endpoint of the link that is not a cell opens `greet` and names the type `text/plain`
- **THEN** the stream is answered as it is for a cell

### Requirement: A refusal says which ports exist

A stream that does not reach an input or wall port SHALL be refused: the cell SHALL write `refused: ` with a reason, then the text form of its description, and finish the stream. The reason SHALL be the first that holds: `malformed`, the first line is not a name, a space and a type within 98 bytes; `unknown`, no such port; `kind`, an `out` port or a `slot`; `admit`, the port's entry does not admit the opener; `type`, not the port's type; `unanswered`, no answerer.

#### Scenario: A port the cell does not have

- **WHEN** an opener's first line is `gret text/plain` and the cell's board declares `greet` (`in`, `text/plain`) and `news` (`out`, `text/plain`)
- **THEN** the cell writes the line `refused: unknown` and its description, and the opener's error says the cell has no port `gret` and lists `in0 greet in text/plain` and `out0 news out text/plain`

#### Scenario: The wrong type

- **WHEN** an opener's first line is `greet image/png` and the board declares `greet` (`in`, `text/plain`)
- **THEN** the cell writes the line `refused: type`, and the opener's error says `greet` takes `text/plain`, not `image/png`, and lists the board

#### Scenario: A port that takes nothing in

- **WHEN** an opener's first line names `news`, an `out` port, or `clock`, a `slot`, each with its declared type
- **THEN** the cell writes the line `refused: kind`, and the opener's error says the port's kind and lists the inputs of the board

#### Scenario: A first line that is not one

- **WHEN** a stream on `conky/port/1` begins with 99 bytes that hold no line feed, with a line that has no space, or with a line whose name holds a capital letter
- **THEN** the cell writes the line `refused: malformed` and its description, and reads no more of the stream

#### Scenario: An opener the port does not admit

- **WHEN** a cell whose board declares `greet` (`in`, `text/plain`, admitting `A`) and `ask` (`in`, `text/plain`, admitting `B`) is opened at `greet` by `B`, naming `text/plain`
- **THEN** the cell writes the line `refused: admit` and its description, no answerer is handed a stream, and `B`'s error says `greet` admits only `A` and that `B` is to be written in its `admit`

### Requirement: Nothing enters a cell except through a port

A cell started with its board SHALL accept connections for the labels `conky/cell/1` and `conky/port/1` and no other. On `conky/port/1` no byte of a stream SHALL be handed to any answerer until its first line has been answered `ok`, and an answerer SHALL be handed only streams opened to its own port. The cell's link admission SHALL be the union of the `admit` lists of its `in` and `wall` entries and what the cell layer reads, so a caller on no list reaches no port.

#### Scenario: A label that is not a port

- **WHEN** an admitted endpoint dials a cell started with its board for the label `conky/other/0`
- **THEN** no connection is made, and the dialler's error names the label that was refused

#### Scenario: Bytes behind a refused first line

- **WHEN** an opener writes the line `gret text/plain` and 1000 more bytes to a cell with answerers for `greet` and `ask`
- **THEN** neither answerer is handed a stream or a byte

#### Scenario: Each answerer gets its own streams

- **WHEN** one opener opens `greet` and writes `a`, and another opens `ask` and writes `b`
- **THEN** the answerer for `greet` reads `a` and nothing else, and the answerer for `ask` reads `b` and nothing else

#### Scenario: An opener that is not admitted

- **WHEN** an endpoint whose identity no `admit` list of the cell's description holds opens `greet`
- **THEN** no answerer is handed a stream, and the opener's error says it was refused and that its identity is to be written in the `admit` of the port it opens

## ADDED Requirements

### Requirement: Who may open an input or a wall port is a plain list on its entry

Who may open an `in` or `wall` port SHALL be written on its entry in the `ports` field as the key `admit`, once: identities separated by one space, by the description's rule for a value, none twice. An entry with no `admit` SHALL admit nobody. Only an `in` or `wall` entry SHALL hold `admit`. It SHALL be read from the description as it is at each stream, so a change takes effect at the next stream with no restart.

#### Scenario: An input in the description with its list

- **WHEN** a cell named `ada` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and the board `greet` (`in`, `text/plain`), and `greet` is set to admit `fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada`, `ports:`, `- name: greet`, `  kind: in`, `  type: text/plain`, `  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`, `---`

#### Scenario: An input with no list

- **WHEN** a cell whose input `greet` has no `admit` key is opened at `greet` by an endpoint admitted on another entry
- **THEN** the stream is refused with the reason `admit`

#### Scenario: An admit that is not one

- **WHEN** the board is read from a description with `admit` on an `out` or slot entry, `admit` twice on one entry, a value holding text that is not an identity, two spaces between identities, or one identity twice
- **THEN** no board is given, and the error names the port, says which was wrong, and says that `admit` stands on an input or a wall port once, as identities separated by one space

#### Scenario: Admitted while running

- **WHEN** a running cell's input `greet` admits nobody, an opener is refused there, `greet` is then set to admit the opener, and the opener opens `greet` again
- **THEN** the second stream is answered, with no restart

### Requirement: Admitting rewrites one line

Setting who an `in` or `wall` port admits SHALL rewrite the cell's description through the cell: an existing `admit` line of the entry replaced in place, otherwise added as the entry's last line, and removed for an empty list. Every other byte SHALL stay, the rewrite SHALL be kept in the cell's home before it returns, and a port that is not an input or wall port SHALL be refused with the list of those the board declares.

#### Scenario: Admitted and turned away

- **WHEN** an input with no `admit` key is set to admit two identities, then one, then none
- **THEN** the entry holds one `admit` line with both, then one with the one in the same place, and finally the text form is what it was before

#### Scenario: Admitting a port that takes nothing in

- **WHEN** a cell sets `admit` on `news`, an `out` port, or on `nws`, which its board does not declare
- **THEN** nothing is rewritten, and the error names the port and lists the inputs and wall ports with their short names

### Requirement: A refused stream is handed to the starter

Whoever starts a cell with its board MAY give a report: a function handed each stream the cell refuses on `conky/port/1`, with the port named, the opener's proven identity and the reason, as it is refused. With no report a refusal SHALL be said to the opener only.

#### Scenario: A refusal reported

- **WHEN** a cell started with a report refuses `B` at `greet` with the reason `admit`
- **THEN** the report is handed one refusal naming `greet`, the identity of `B` and the reason `admit`
