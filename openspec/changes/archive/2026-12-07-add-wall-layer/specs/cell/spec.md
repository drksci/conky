## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: A description admits by a plain list

A description MAY hold the field `admit`, once: identities separated by one space, written by the description's rule for a value, none twice. It lists who may reach the cell at the link and ask it to describe itself. A description with no `admit` field SHALL admit nobody by it. A value that is not such a list SHALL be refused when the description is read, with a reason that says the form.

#### Scenario: An admit field in a description

- **WHEN** a cell named `ada` is made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60` and the further field `admit` with the value `fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`
- **THEN** the text form of its description is exactly these lines, each ended by a line feed: `---`, `cell: 1`, `identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`, `name: ada`, `admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025`, `---`

#### Scenario: An admit field that is not one

- **WHEN** a description is read whose `admit` holds text that is not an identity, two spaces between identities, or one identity twice
- **THEN** it is refused, and the reason says that `admit` is identities separated by one space, none twice
