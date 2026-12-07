# plug Specification

## Purpose

The plug fills a cell's slot by a write to its page: `plug: <identity>/<port>` on the slot's entry names the cell and port that fill it, and another write re-points or empties it, so whoever may write the page may rewire it. Opening a slot that is empty, or whose plug fails, gives the slot's default with the reason and never an error. Wiring outputs, walls and confinement are later layers.

## Requirements

### Requirement: A plug is an identity and a port

A plug SHALL name one port of one cell: the cell's identity, as 64 lowercase hexadecimal characters, then `/`, then the port's name by the port layer's rule for a name. That text SHALL be the plug's one written form.

#### Scenario: A plug is made

- **WHEN** a plug is made from the identity `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c` and the port `tick`
- **THEN** it is made, it gives back that identity and that port, and its written form is `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/tick`

#### Scenario: A plug read from its written form

- **WHEN** the text `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/tick` is read as a plug
- **THEN** the plug is equal to the plug made from that identity and the port `tick`

#### Scenario: Text that is not a plug

- **WHEN** a plug is read from an empty text, from an identity of 63 characters, from an identity with a capital letter, from an identity and a port with no `/` between them, or from an identity, `/` and the port `Tick`
- **THEN** no plug is given, and the error says which part was wrong and that a plug is an identity of 64 lowercase hexadecimal characters, `/`, and a port's name

### Requirement: What a port that faces out is plugged to is written on its entry

What a port that faces out, an `out`, `slot` or `wall` port, is plugged to SHALL be written on that port's entry in the `ports` field, as the key `plug` with the plug's written form as its value, by the description's rule for a value. Such an entry with no `plug` SHALL be empty. Only such an entry SHALL hold `plug`, at most once. A plug on a slot names what fills it; on an output, where it is wired; on a wall port, where a crossing goes on.

#### Scenario: A plugged slot in the description

- **WHEN** a cell named `ada` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and the board `greet` (`in`, `text/plain`), `clock` (`slot`, `conky/instant/1`), and `clock` is then plugged to the port `tick` of the cell `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c`
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada`, `ports:`, `- name: greet`, `  kind: in`, `  type: text/plain`, `- name: clock`, `  kind: slot`, `  type: conky/instant/1`, `  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/tick'`, `---`

#### Scenario: A plugged output in the description

- **WHEN** a cell named `ada` is made with the same secret and the board `news` (`out`, `text/plain`), and `news` is then plugged to the port `take` of the cell `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c`
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada`, `ports:`, `- name: news`, `  kind: out`, `  type: text/plain`, `  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'`, `---`

#### Scenario: A plugged wall port in the description

- **WHEN** a cell named `ada` is made with the same secret and the board `door` (`wall`, `text/plain`), and `door` is then plugged to the port `take` of the cell `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c`
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada`, `ports:`, `- name: door`, `  kind: wall`, `  type: text/plain`, `  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'`, `---`

#### Scenario: The board does not see the plug

- **WHEN** the board is read from any of those descriptions by the port layer
- **THEN** it is equal to the board the cell was made with, and no error is returned

#### Scenario: A plug written where it does not belong

- **WHEN** the plugs are read from a description whose `ports` field holds a `plug` key on an `in` entry, an `out`, slot or `wall` entry with `plug` twice, or a `plug` whose value is not a plug
- **THEN** no plugs are given, and the error names the port, says which of these was wrong, and says that only an output, a slot or a wall port holds a plug, once, as an identity, `/` and a port's name

### Requirement: A default is written on the entry of a port that faces out

The entry of an `out`, `slot` or `wall` port MAY hold the key `default`, at most once, whose one value at this layer SHALL be `none`: nothing answers. Such an entry with no `default` key SHALL have the default `none`. An `in` entry SHALL NOT hold `default`.

#### Scenario: A slot with no default written

- **WHEN** the plugs are read from a description made by the port layer, whose slot `clock` has only `name`, `kind` and `type`
- **THEN** `clock` is empty with the default `none`, and no error is returned

#### Scenario: A default that is not one

- **WHEN** the plugs are read from a description whose slot's entry holds `default: local`, whose output's entry holds `default` twice, whose wall port's entry holds `default: open`, or whose `in` entry holds `default: none`
- **THEN** no plugs are given, and the error names the port and says that the default of an output, a slot or a wall port is written once and is `none`

### Requirement: Every port that faces out is known as plugged or empty

The plugs of a description SHALL be read from it alone: for each `out`, `slot` and `wall` port of its board, outputs first, then slots, then wall ports, each kind in the standard order, the port, its kind, its short name, its plug or that it is empty, and its default. Reading SHALL need nothing but the description, so that whoever holds a cell or is given its description over a link knows where each such port leads.

#### Scenario: One slot plugged and one empty

- **WHEN** the plugs are read from a description whose board declares `greet` (`in`), `clock` (`slot`, plugged to `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/tick`) and `store` (`slot`, with no `plug` key)
- **THEN** they are `slot0 clock` plugged to that plug with the default `none`, and `slot1 store` empty with the default `none`, in that order

#### Scenario: Outputs before slots

- **WHEN** the plugs are read from a description whose board declares `clock` (`slot`, with no `plug` key), `news` (`out`, plugged to `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take`) and `greet` (`in`)
- **THEN** they are `out0 news` plugged to that plug, then `slot0 clock` empty, each with the default `none`, and `greet` is not among them

#### Scenario: Wall ports after slots

- **WHEN** the plugs are read from a description whose board declares `door` (`wall`, plugged to `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take`), `clock` (`slot`, with no `plug` key) and `news` (`out`, with no `plug` key)
- **THEN** they are `out0 news` empty, `slot0 clock` empty, then `wall0 door` plugged to that plug, each with the default `none`

#### Scenario: Known over a link

- **WHEN** an admitted asker asks a running cell to describe itself, on the memory body and on the network body, after the cell's slot `clock` and its output `news` were plugged
- **THEN** the plugs read from the description it receives give `clock` and `news` with their plugs

#### Scenario: A cell with no slots

- **WHEN** the plugs are read from the description of a cell made with no board, or with inputs only
- **THEN** there are none, and no error is returned

### Requirement: Plug, unplug and replug rewrite one line

Plugging an `out`, `slot` or `wall` port SHALL rewrite the cell's description so that the port's entry holds the `plug` key with the plug given: an existing `plug` line of that entry SHALL be replaced in place, and otherwise the line SHALL be added as the last line of the entry. Plugging a port that is plugged SHALL re-point it. Unplugging SHALL remove the port's `plug` line. Every other byte of the description SHALL stay as it was.

#### Scenario: Re-plugged

- **WHEN** the slot `clock`, plugged to the port `tick` of one cell, is plugged to the port `time` of another
- **THEN** the description holds one `plug` line on that entry, naming the second, in the place the first was, and no other byte changed

#### Scenario: An output re-plugged

- **WHEN** the output `news`, plugged to the port `take` of one cell, is plugged to the port `take` of another
- **THEN** the description holds one `plug` line on that entry, naming the second, in the place the first was, and no other byte changed

#### Scenario: A wall port re-plugged

- **WHEN** the wall port `door`, plugged to the port `take` of one cell, is plugged to the port `take` of another
- **THEN** the description holds one `plug` line on that entry, naming the second, in the place the first was, and no other byte changed

#### Scenario: Unplugged

- **WHEN** a slot that was empty is plugged and then unplugged
- **THEN** the text form of the description is exactly what it was before the plug

#### Scenario: Unplugging an empty slot

- **WHEN** a slot that holds no plug is unplugged
- **THEN** nothing is rewritten, and no error is returned

#### Scenario: A port that is not a slot

- **WHEN** `greet`, an `in` port, or `clok`, which the board does not declare, is plugged or unplugged
- **THEN** nothing is rewritten, and the error names the port given and lists the outputs, slots and wall ports the board declares

#### Scenario: A plug that does not fit

- **WHEN** a slot is plugged in a description that the plug line would bring past 4096 bytes
- **THEN** nothing is rewritten, the home is unchanged, and the error gives the limit and says to shorten the body or declare fewer ports

### Requirement: A plug is kept in the cell's home

A plug, an unplug or a replug SHALL be a rewrite of the description through its cell, allowed while the cell is stopped or running, and SHALL be kept in the cell's home before it returns. It SHALL be kept in the memory home on every target and in the folder home on the host and on `wasm32-wasip2`.

#### Scenario: Plugged and opened again

- **WHEN** a cell made in a folder home with the slot `clock` is plugged to `3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/tick` and the home is then opened by a second process
- **THEN** the plugs of the cell opened give `clock` with that plug

### Requirement: A plug changes no port

A plug, an unplug or a replug SHALL leave the board, every other field and the body of the description as they were. The plug layer SHALL rewrite no key but `plug`, and SHALL leave every key it does not know as the port layer and the layers above write them.

#### Scenario: The board after a replug

- **WHEN** a cell's slot is plugged, re-plugged and unplugged
- **THEN** the board read from its description after each is equal to the board it was made with, and the body is unchanged

### Requirement: Rewrites are made one at a time

Two plugs, unplugs or replugs of one cell made at once SHALL each be made from the description the other left, so that neither is lost.

#### Scenario: Two slots plugged at once

- **WHEN** two tasks plug the slots `clock` and `store` of one cell at once
- **THEN** the description holds both plugs afterwards, in its home and in the cell

### Requirement: A slot is opened where its plug names

A running cell SHALL open one of its slots, named by the caller, with no destination in the call. The stream SHALL go to the cell and port the slot's plug names, read from the cell's description at the time of the open, at the addresses the caller's plug settings give for that identity, within the time those settings allow, dialled from the cell's own endpoint on `conky/port/1`, with the slot's declared type as the type sent. The result SHALL say the plug that answered.

#### Scenario: A plugged slot is opened

- **WHEN** a running cell `src` whose slot `next` (`text/plain`) is plugged to the port `take` of a running cell `dst` that admits `src` and answers `take` (`in`, `text/plain`), opens `next` and writes `a`
- **THEN** the first line `dst` reads is `take text/plain`, the answerer at `take` reads `a` with the opener's identity that of `src`, and the result names the plug `<identity of dst>/take`

#### Scenario: A port that is not a slot

- **WHEN** a running cell opens `greet`, an `in` port, or `nxt`, which its board does not declare, as a slot
- **THEN** no dial is made, and the error names the port given and lists the slots the board declares

#### Scenario: A stopped cell

- **WHEN** a stopped cell opens one of its slots
- **THEN** no dial is made, and the error says the cell is not running and is to be started first

### Requirement: A replug takes effect at the next open

A plug, unplug or replug made while a cell runs SHALL take effect at the cell's next open of that slot, with no restart. A stream opened before it SHALL go on to the end with the cell it reached.

#### Scenario: Re-pointed while running

- **WHEN** a running cell has opened its slot `next` to `dst` and left the stream open, `next` is then re-plugged to `other`, and the cell opens `next` again
- **THEN** the second stream reaches `other`, and the first still carries bytes to `dst` until it is finished

### Requirement: An empty slot gives its default

Opening a slot that holds no plug SHALL make no dial and SHALL return no error: the result SHALL be the slot's default, `none`, which is that nothing answers, with the reason that the slot is empty and the slot's name.

#### Scenario: An empty slot is opened

- **WHEN** a running cell opens its slot `store`, which holds no plug
- **THEN** no dial is made, and the result is the default `none` with the reason that `store` is empty

### Requirement: A plug that cannot be opened falls to the default

When the plug of a slot cannot be opened, because the plugged cell cannot be reached, does not admit the cell, refuses the stream for any reason, or does not answer before the caller's deadline, the open SHALL return the slot's default with the plug that was tried and the error it gave, and SHALL NOT return an error. The order tried SHALL be the plug, then the default, which needs nothing.

#### Scenario: A plugged cell that is not running

- **WHEN** a running cell opens its slot `next`, plugged to a cell that is stopped
- **THEN** the result is the default `none`, with the plug and the link's error for a dial where nothing listens

#### Scenario: A plugged port of another type

- **WHEN** a running cell opens its slot `next` (`text/plain`), plugged to the port `look` (`in`, `image/png`) of a running cell that admits it
- **THEN** the result is the default `none`, with the plug and the port layer's refusal for the reason `type` and the other cell's board

#### Scenario: A plugged cell that does not answer in time

- **WHEN** a running cell opens its slot `next`, plugged to a cell whose life is not driven, with a deadline that finishes first
- **THEN** the result is the default `none`, with the plug and the link's error for time running out

### Requirement: Where a plugged cell runs is not written

A plug SHALL name an identity and a port and nothing of where the cell runs. The addresses for an identity SHALL be given by the caller's plug settings at each open. The default settings SHALL give no address for any identity, so that with defaults a plugged slot falls to its default and says that no address was given.

#### Scenario: No address in the description

- **WHEN** a slot is plugged to a cell that is running on the network body
- **THEN** the description holds none of that cell's addresses

#### Scenario: The default settings

- **WHEN** a running cell opens a plugged slot with the default plug settings
- **THEN** the result is the default `none`, with the plug and the link's error for a dial given no address

### Requirement: Something is put between two cells by re-pointing

A cell SHALL be put between a source and a consumer by two plugs, and taken out again by one replug and one unplug, with no change to the code of either end, to the consumer's description, or to anything of the source but its slot's `plug` line.

#### Scenario: The middleman

- **WHEN** on the memory body a source `src` with the slot `next` (`text/plain`), a consumer `dst` with the input `take` (`in`, `text/plain`) and a middle `mid` with the input `take` and the slot `next`, each admitting the other two from its start, are running; `src.next` is plugged to `dst/take` and `src` opens `next` and writes `a`; then `mid.next` is plugged to `dst/take` and `src.next` is re-plugged to `mid/take`, and `src` opens `next` and writes `b`, which the answerer at `mid` passes on through its own slot `next`; then `src.next` is re-plugged to `dst/take` and `mid.next` is unplugged, and `src` opens `next` and writes `c`
- **THEN** `dst` reads `a` opened by `src`, `b` opened by `mid`, and `c` opened by `src`; the description of `dst` is the same bytes throughout; and the description of `src` differs from the one it had at the start only in the `plug` line of `next`, and at the end is the same bytes as after the first plug

#### Scenario: The middleman across the link

- **WHEN** the same steps are run on the network body on the loopback address
- **THEN** `dst` reads the same bytes from the same openers

### Requirement: The plug builds natively, for the browser and as a component

The crate SHALL build for the host, for `wasm32-unknown-unknown` and for `wasm32-wasip2`, with no feature to set, and every part of this capability SHALL be built for all three. It SHALL need nothing a target lacks: no file system of its own, no clock, no randomness and no runtime. The crate SHALL NOT make a caller build the link's network body.

#### Scenario: The browser target

- **WHEN** the crate is checked for `wasm32-unknown-unknown`
- **THEN** the check succeeds

#### Scenario: The component target

- **WHEN** the crate is checked for `wasm32-wasip2`
- **THEN** the check succeeds

#### Scenario: No network library is brought in

- **WHEN** the dependencies the crate builds for a caller are listed
- **THEN** `iroh` is not among them, and `tokio`, if it is there, has its `sync` part only

### Requirement: Every error says what to do next

Every error this layer returns SHALL say what was wrong and what the caller is to do about it, in one line. An error about plugging SHALL name the port and list the outputs, slots and wall ports the board declares, and an error about opening a slot SHALL name the port and list the slots. A default given in place of a plug SHALL say, in one line, the port, the plug tried and why it was not used.

#### Scenario: An error about a slot

- **WHEN** a cell plugs `clok`, which its board does not declare
- **THEN** the error is one line that names `clok`, lists the outputs, slots and wall ports of the board with their short names, and says to plug one of the ports listed

#### Scenario: A default said in one line

- **WHEN** a slot's plug is refused with the reason `unknown` and the default is given
- **THEN** the line for it names the slot, the plug, the reason `unknown`, and says to re-plug the slot to a port the other cell's board lists
