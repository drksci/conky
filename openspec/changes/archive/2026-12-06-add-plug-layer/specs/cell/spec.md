## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: The folder home is two files

The folder home SHALL hold exactly two files: `secret`, the secret as 64 lowercase hexadecimal characters and a line feed, and `description.md`, the description in its text form. On Unix the file `secret` SHALL be created readable and writable by its owner only (mode `0600`). A rewrite SHALL replace `description.md` whole and SHALL leave the folder holding the same two files.

#### Scenario: Made in a folder

- **WHEN** a cell named `ada` is made in an empty folder on a Unix host with a fresh secret
- **THEN** the folder holds the files `secret` and `description.md` and nothing else, `secret` has mode `0600`, and `description.md` holds the cell's identity and the name `ada`

#### Scenario: Rewritten in a folder

- **WHEN** a cell made in a folder on a Unix host is rewritten
- **THEN** the folder holds the files `secret` and `description.md` and nothing else, `secret` is unchanged with mode `0600`, and `description.md` holds the rewritten description
