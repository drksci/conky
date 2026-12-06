## ADDED Requirements

### Requirement: A refusal carries the description as it is now

The description a cell writes after `refused: ` SHALL be its description as it is when the stream is refused, the same bytes an asker on `conky/cell/1` receives at that time, and not a copy taken when the cell was started. The board the cell enforces SHALL remain the board read when it was started.

#### Scenario: A refusal after a rewrite

- **WHEN** a running cell's description is rewritten, and an opener then names a port the cell does not have
- **THEN** the description written after `refused: unknown` is the rewritten one, the same bytes an asker on `conky/cell/1` then receives

## MODIFIED Requirements

### Requirement: Nothing leaves a cell except through a port

A running cell SHALL open a port of another cell only from one of its own ports that faces out, an `out` port or a `slot`, which the caller names, and the type it sends SHALL be the type its board declares for that port. Opening from a port that is neither SHALL be refused before any dial is made. The cell layer's one question remains the only other thing a cell sends. A bare endpoint of the link, which has no board, SHALL be able to open a port by naming the type itself.

#### Scenario: From an output to an input

- **WHEN** a running cell whose board declares `news` (`out`, `text/plain`) opens the port `greet` of another cell from `news`
- **THEN** the first line the other cell reads is `greet text/plain`, and the stream is answered

#### Scenario: From a slot to an input

- **WHEN** a running cell whose board declares `next` (`slot`, `text/plain`) opens the port `greet` of another cell from `next`
- **THEN** the first line the other cell reads is `greet text/plain`, and the stream is answered

#### Scenario: Opening from a port that is not an output

- **WHEN** a running cell opens another cell's port from `greet`, an `in` port of its own, or from `nws`, which its board does not declare
- **THEN** no connection is dialled, and the error names the port given and lists the outputs and slots the board declares

#### Scenario: An output of another type

- **WHEN** a running cell opens `greet` (`in`, `text/plain`) of another cell from its output `picture` (`out`, `image/png`)
- **THEN** the other cell refuses with the reason `type`, and the opener's error lists the other cell's board

#### Scenario: Opening from a stopped cell

- **WHEN** a stopped cell opens a port of another cell
- **THEN** the error says the cell is not running and is to be started first

#### Scenario: A bare endpoint opens a port

- **WHEN** an admitted endpoint of the link that is not a cell opens `greet` and names the type `text/plain`
- **THEN** the stream is answered as it is for a cell
