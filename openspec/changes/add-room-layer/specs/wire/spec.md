## ADDED Requirements

### Requirement: A receiving end may refuse its stream for a room

What answers at an input SHALL be able to refuse the stream it took as a wire with the reason `room`, before any message or after any whole one, as with any other reason. The reason `room` SHALL say that the program half of the receiving cell refused a message or was stopped. The opener's finish SHALL give the reason and say to read the receiving cell's report.

#### Scenario: Refused by a room

- **WHEN** `dst`'s answerer receives one message and then refuses the stream with the reason `room`, and `src` sends `a` and finishes
- **THEN** the line `refused: room` is written, nothing more is read, and `src`'s finish is an error that gives the reason `room` and says the program half of `dst` refused the message or was stopped, and to read the report of the cell that started `dst`
