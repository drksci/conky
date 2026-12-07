# port Specification

## Purpose

The port is how a cell attaches and exposes itself: a named input, output or slot with a type, declared in the `ports` field of the cell's page. A cell's board is its ports in a standard order. A stream that names one of a cell's inputs is handed to that input's answerer or refused with the board, and a cell opens outward only from its own outputs. Filling slots, wiring and walls are later layers.

## Requirements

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

### Requirement: A type is a label

Two types SHALL be the same type only when their labels are equal, character for character. This layer SHALL NOT read or check the bytes a stream carries against a type.

#### Scenario: Labels that differ

- **WHEN** an opener names the type `Text/Plain` for a port whose type is `text/plain`
- **THEN** the stream is refused with the reason `type`

#### Scenario: Bytes that are not the type

- **WHEN** an opener names `text/plain` for a port of that type and sends bytes that are not text
- **THEN** the answerer is handed those bytes unchanged, and this layer refuses nothing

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

### Requirement: The board is declared in the description

A cell's board SHALL be declared in its description, in the frontmatter field `ports`: a block sequence with one entry for each port, and in each entry the keys `name`, `kind` and `type`, each once, with each value written by the description's rule for a value. Making a cell with a board SHALL write the field in the standard order, with the three keys in that order, and SHALL keep the description within the cell's limit of 4096 bytes.

#### Scenario: A cell is made with a board

- **WHEN** a cell named `ada` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and the board `greet` (`in`, `text/plain`), `news` (`out`, `text/plain`), `clock` (`slot`, `conky/instant/1`)
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada`, `ports:`, `- name: greet`, `  kind: in`, `  type: text/plain`, `- name: news`, `  kind: out`, `  type: text/plain`, `- name: clock`, `  kind: slot`, `  type: conky/instant/1`, `---`

#### Scenario: A type that needs quotes

- **WHEN** a cell is made with the port `handle` (`in`, `wasi:http/handler@0.2.0`)
- **THEN** its description holds the line `  type: 'wasi:http/handler@0.2.0'`, and the board read from it gives the type `wasi:http/handler@0.2.0`

#### Scenario: A ports field that is not a board

- **WHEN** a board is read from a description whose `ports` field is not a block sequence, or holds an entry that lacks `name`, `kind` or `type`, holds one of them twice, names a kind other than `in`, `out` and `slot`, or repeats a port's name
- **THEN** no board is given, and the error says which of these was wrong and what form the `ports` field has

#### Scenario: A board that does not fit

- **WHEN** a cell is made with a board whose description would be longer than 4096 bytes
- **THEN** no cell is made, nothing is written to the home, and the error gives the limit and says to declare fewer ports or shorter names

### Requirement: The board is read from the description

The board SHALL be fixed when the cell is made, and SHALL be read from the description every time the cell is opened or started: no board is set in code alone. A description with no `ports` field SHALL declare the empty board. A reader SHALL skip a key of an entry that it does not know, so that a later layer can add one.

#### Scenario: The board comes back from the home

- **WHEN** a cell made in a folder home with the board `greet` (`in`, `text/plain`), `news` (`out`, `text/plain`) is opened by a second process
- **THEN** the board read from the opened cell's description is equal to the board the cell was made with

#### Scenario: A description with no ports field

- **WHEN** the board is read from the description of a cell that was made with no board
- **THEN** the board is empty, and no error is returned

#### Scenario: A key from a later layer

- **WHEN** a description is read whose `ports` entry for `clock` holds one more line, `  default: none`
- **THEN** the board is the board without that key, and no error is returned

### Requirement: A cell lists its ports to another cell

An asker SHALL be able to learn the board of any cell it can reach and that admits it, from any endpoint of the link and from a running cell. The board SHALL be read from the description the cell gives on `conky/cell/1`, checked as the cell layer checks it, and no second listing SHALL exist. The asker SHALL be given the ports in the standard order with their short names.

#### Scenario: A cell lists its ports to another cell

- **WHEN** two cells run on the network body, each in its own process and each admitting the other, and one asks for the other's ports
- **THEN** it receives the other's board: every port's name, kind, type and short name, in the standard order

#### Scenario: The same listing on the memory body

- **WHEN** the same two cells run in one process on the memory body and one asks for the other's ports
- **THEN** it receives the same board

#### Scenario: A cell that declares no ports

- **WHEN** an asker asks for the ports of a cell made with no board
- **THEN** it receives the empty board, and no error

#### Scenario: A listing that is not a board

- **WHEN** an endpoint answers on `conky/cell/1` with a well-formed description whose `ports` field holds an entry with no `type`
- **THEN** the asker's error says what form the `ports` field has, and no board is given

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

### Requirement: A stream reaches an input by name and type

A port SHALL be opened as a stream on a connection for the label `conky/port/1`. The opener SHALL begin it with one line of at most 98 bytes: the port's name, one space, the type it sends, and a line feed, and MAY write on without waiting. When the board declares an `in` port of that name and type with an answerer, the cell SHALL answer with the line `ok`, and the stream SHALL then carry bytes both ways between the opener and the answerer, unchanged, until each side finishes.

#### Scenario: A stream is opened and answered

- **WHEN** an admitted opener opens a stream on `conky/port/1` to a cell whose board declares `greet` (`in`, `text/plain`) with an answerer that reads to the end and writes `hi`, writes the line `greet text/plain` and the bytes `hello`, and finishes
- **THEN** the opener reads the line `ok`, then `hi`, then the end of the stream, and the answerer read exactly `hello`

#### Scenario: An opener that does not wait

- **WHEN** an opener writes its first line and its bytes and finishes before it reads anything
- **THEN** the exchange ends as it does for an opener that waited for `ok`

#### Scenario: The same exchange over both bodies

- **WHEN** that exchange is run once on the memory body and once on the network body on the loopback address
- **THEN** both ends see the same bytes in the same order

#### Scenario: A megabyte through a port

- **WHEN** an opener sends 1,048,576 bytes of a fixed pattern after its first line and finishes
- **THEN** the answerer reads exactly those bytes and then the end of the stream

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

### Requirement: An opener is told which ports exist

The opener's error after a refusal SHALL give the reason, the port and the type it named, and the board read from the description in the refusal. An opener SHALL accept that board only when the description is well formed, is at most 4096 bytes and names the identity the link proved. An opener SHALL read no more than 32 bytes for the first line of an answer.

#### Scenario: The board comes back with the refusal

- **WHEN** an opener names `gret` at a cell whose board declares `greet` (`in`, `text/plain`) and `news` (`out`, `text/plain`)
- **THEN** the opener's error gives the reason `unknown`, the port `gret`, the type it named, and a board equal to the one the cell lists when asked

#### Scenario: A refusal that names another identity

- **WHEN** an endpoint answers on `conky/port/1` with `refused: unknown` and a well-formed description whose identity is not the endpoint's own
- **THEN** the opener's error says the port was refused and that the board given is not that of the cell reached, and gives no board

#### Scenario: An answer that is neither

- **WHEN** an endpoint answers on `conky/port/1` with 40 bytes that hold no line feed
- **THEN** the opener's error says that what answered does not speak `conky/port/1`, and the opener has read no more than 33 bytes of the answer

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

### Requirement: One opener does not hold up another

A running cell SHALL answer a stream to a port while another stream, on the same connection or on another, is open, stalled or unread, to the same port or to another.

#### Scenario: A stalled opener and a second one

- **WHEN** one admitted opener opens `greet` on the memory body and its link is stalled, and a second admitted opener then opens `greet`
- **THEN** the second opener is answered while the first is still stalled

#### Scenario: Two streams on one connection

- **WHEN** an endpoint opens two streams on one connection for `conky/port/1`, the first to `greet` and left unfinished, the second to `ask`
- **THEN** the second stream is answered while the first is still open

### Requirement: A failure on a port is said

When the link under a port's stream is lost, stalled or closed without the writer finishing, each end that reads SHALL get the link's error for it and SHALL NOT get the end of the stream. An error that came from the link or from the cell layer SHALL keep its meaning.

#### Scenario: Cut in the middle of a port's stream

- **WHEN** the link is cut on the memory body after an answerer has read half of what the opener wrote
- **THEN** the answerer's read gives the link's error for a lost link, and so does the opener's next read

#### Scenario: An endpoint that has no board

- **WHEN** an opener opens a port of a cell that was started by the cell layer alone and so does not accept `conky/port/1`
- **THEN** the error says that what answered has no ports and speaks `conky/cell/1` only

### Requirement: The port builds natively, for the browser and as a component

The crate SHALL build for the host, for `wasm32-unknown-unknown` and for `wasm32-wasip2`, with no feature to set, and every part of this capability SHALL be built for all three. It SHALL need nothing a target lacks: no file system, no clock, no randomness and no runtime. The crate SHALL NOT make a caller build the link's network body.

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

Every error this layer returns SHALL say what was wrong and what the caller is to do about it, in one line. An error about a port SHALL name the port, and an error that follows a refusal SHALL list the ports the caller could have opened.

#### Scenario: An error after a refusal

- **WHEN** an opener is refused with the reason `unknown`
- **THEN** the error is one line that names the port asked for, lists the board with short names, and says to open one of the inputs listed

### Requirement: A refusal carries the description as it is now

The description a cell writes after `refused: ` SHALL be its description as it is when the stream is refused, the same bytes an asker on `conky/cell/1` receives at that time, and not a copy taken when the cell was started. The board the cell enforces SHALL remain the board read when it was started.

#### Scenario: A refusal after a rewrite

- **WHEN** a running cell's description is rewritten, and an opener then names a port the cell does not have
- **THEN** the description written after `refused: unknown` is the rewritten one, the same bytes an asker on `conky/cell/1` then receives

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
