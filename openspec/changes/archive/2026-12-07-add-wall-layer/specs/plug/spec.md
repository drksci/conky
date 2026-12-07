## MODIFIED Requirements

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

### Requirement: Every error says what to do next

Every error this layer returns SHALL say what was wrong and what the caller is to do about it, in one line. An error about plugging SHALL name the port and list the outputs, slots and wall ports the board declares, and an error about opening a slot SHALL name the port and list the slots. A default given in place of a plug SHALL say, in one line, the port, the plug tried and why it was not used.

#### Scenario: An error about a slot

- **WHEN** a cell plugs `clok`, which its board does not declare
- **THEN** the error is one line that names `clok`, lists the outputs, slots and wall ports of the board with their short names, and says to plug one of the ports listed

#### Scenario: A default said in one line

- **WHEN** a slot's plug is refused with the reason `unknown` and the default is given
- **THEN** the line for it names the slot, the plug, the reason `unknown`, and says to re-plug the slot to a port the other cell's board lists
