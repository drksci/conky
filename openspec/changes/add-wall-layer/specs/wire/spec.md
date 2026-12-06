## ADDED Requirements

### Requirement: A wall port is an output where a wire leaves and an input where it arrives

A wire SHALL also run from a `wall` port, and to a `wall` port. A running cell SHALL open a wire on one of its wall ports as on an output, to where the wall port's `plug` names, with the wall port's default when it cannot. Wherever this capability says output, a wall port a wire leaves by SHALL count as one, and wherever it says input, a wall port a wire reaches SHALL count as one, in hops, in the last hop's check and in errors.

#### Scenario: A wire from a wall port

- **WHEN** a running cell `hall` whose wall port `door` (`text/plain`) is plugged to `<identity of dst>/take`, which admits `hall`, opens a wire on `door` and sends `a`
- **THEN** `dst` receives `a` with one hop, from `<identity of hall>/door` to `<identity of dst>/take`

#### Scenario: A wire to a wall port

- **WHEN** `src`, whose output `news` is plugged to `<identity of hall>/door`, sends `a`, `door` admits `src`, and `hall`'s answerer at `door` takes the stream as a wire
- **THEN** the answerer receives `a` with one hop, from `<identity of src>/news` to `<identity of hall>/door`

#### Scenario: An empty wall port

- **WHEN** a running cell opens a wire on its wall port `door`, which holds no plug
- **THEN** no dial is made, and the result is the default `none` with the reason that `door` is empty

### Requirement: A receiving end may refuse its stream

What answers at an input or a wall port SHALL be able to refuse the stream it took as a wire, before any message or after any whole one, with a reason: the receiving end SHALL write `refused: <reason>`, finish its writing side and read no more. The reason `wall` SHALL say that a wall would not let the crossing through or could not pass it on. The opener's next finish SHALL give the reason.

#### Scenario: Refused at a wall

- **WHEN** `src` opens a wire to `dst/take`, `dst`'s answerer refuses the stream with the reason `wall` before reading, and `src` sends `a` and finishes
- **THEN** the finish is an error that gives the reason `wall` and says to ask the holder to admit the sender at that socket or to check what lies beyond it

#### Scenario: Refused after a message

- **WHEN** `dst`'s answerer receives one message and then refuses the stream with the reason `hops`
- **THEN** the line `refused: hops` is written, nothing more is read, and `src`'s finish gives the reason `hops`
