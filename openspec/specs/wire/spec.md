# wire Specification

## Purpose

Layer 4 of the Rust core: a wire from a running cell's output to another cell's input, bound by the `plug` line on the output's entry, carrying framed messages that each name the hops they took, the same in one process and across a link.

## Requirements

### Requirement: A wire is what two descriptions say

A wire SHALL run from an `out` port of one cell to an `in` port of another, and SHALL be what the two cells' descriptions say: the output's `plug` key on the source's description, written by the plug layer, and the input on the board of the cell it names. The wire layer SHALL read those two documents and SHALL write no document of its own and no line of either.

#### Scenario: A wire writes nothing

- **WHEN** a running cell `src` whose output `news` (`out`, `text/plain`) is plugged to the input `take` (`in`, `text/plain`) of a running cell `dst` opens a wire on `news`, sends three messages and finishes
- **THEN** the description of `src` and the description of `dst` are each the same bytes as before the wire was opened, in the cell and in its home

### Requirement: A wire is opened from an output

A running cell SHALL open a wire on one of its `out` ports, named by the caller, with no destination in the call. The wire SHALL be one stream on one connection for `conky/port/1`, dialled from the cell's own endpoint to where the output's plug names, read from the description at the open, at the addresses and within the time the caller's plug settings give. Its first line SHALL be the port layer's, unchanged, with the output's type. The result SHALL say the plug that answered.

#### Scenario: A wire is opened

- **WHEN** `src`, whose output `news` (`text/plain`) is plugged to `<identity of dst>/take`, opens a wire on `news`, and `dst` admits `src` and answers `take` (`in`, `text/plain`) as a wire
- **THEN** the first line `dst` reads is `take text/plain`, the wire is open, and the result names the plug `<identity of dst>/take`

#### Scenario: A port that is not an output

- **WHEN** a running cell opens a wire on `greet`, an `in` port, on `clock`, a `slot`, or on `nws`, which its board does not declare
- **THEN** no dial is made, and the error names the port given and lists the outputs the board declares

#### Scenario: A stopped cell

- **WHEN** a stopped cell opens a wire on one of its outputs
- **THEN** no dial is made, and the error says the cell is not running and is to be started first

### Requirement: An output that cannot be wired gives its default

Opening a wire on an output that holds no plug SHALL make no dial and SHALL give the output's default, `none`, with the reason that the output is empty. A plug that cannot be opened (not reached, not admitted, refused, or no answer before the caller's deadline) SHALL give the default with the plug tried and its error. Neither SHALL be an error. The order tried SHALL be the plug, then the default, which needs nothing.

#### Scenario: An empty output

- **WHEN** a running cell opens a wire on its output `news`, which holds no plug
- **THEN** no dial is made, and the result is the default `none` with the reason that `news` is empty

#### Scenario: A plugged port of another type

- **WHEN** a running cell opens a wire on `news` (`text/plain`), plugged to the port `look` (`in`, `image/png`) of a running cell that admits it
- **THEN** the result is the default `none`, with the plug and the port layer's refusal for the reason `type` and the other cell's board

#### Scenario: The default settings

- **WHEN** a running cell opens a wire on a plugged output with the default plug settings
- **THEN** the result is the default `none`, with the plug and the link's error for a dial given no address

### Requirement: An input takes a stream as a wire

What answers at an `in` port SHALL be able to take a stream it is handed as the receiving end of a wire, given the identity of its own cell, and SHALL then receive messages from it. A stream not taken as a wire SHALL stay bytes, as the port layer hands it.

#### Scenario: Received at an input

- **WHEN** `dst`'s answerer at `take` takes each stream it is handed as a wire, and `src` sends `a` on a wire on `news`
- **THEN** the answerer receives one message whose body is `a`

### Requirement: A message is a body and its hops

A message SHALL be a body of 0 to 1,048,576 bytes and a list of hops. A message made by a caller SHALL have no hops; hops SHALL be added only by the wire that carries it, and a message received SHALL keep the hops it arrived with. A hop SHALL be two plugs: the port that faces out the message left by, and the input it reached. The body SHALL be carried unchanged and SHALL NOT be read or checked against the port's type.

#### Scenario: A message is made

- **WHEN** a message is made with the body `hello`
- **THEN** its body is `hello` and it has no hops

#### Scenario: A body that is too long

- **WHEN** a message of 1,048,577 bytes is sent on an open wire
- **THEN** nothing is written to the stream, the wire stays open, and the error gives the limit and says to send the body in parts or to open a slot, whose stream is bytes

### Requirement: A message is framed on the stream

After the cell's `ok`, the opener SHALL write messages one after another, each as: the head line `message <hops> <length>`, with the number of hops and the body's length in bytes in decimal, no sign and no leading zero; one line per hop, first hop first, its two plugs in written form with one space between; then exactly the body. Every line SHALL end with a line feed, a head line SHALL be at most 32 bytes and a hop line at most 196.

#### Scenario: A message on the stream

- **WHEN** a running cell made with the secret `9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60`, whose output `news` (`text/plain`) is plugged to the input `take` of a running cell made with the secret `4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb`, opens a wire on `news` and sends the body `hello`
- **THEN** the bytes the answerer at `take` reads after the first line are exactly: `message 1 5`, a line feed, `d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a/news 3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take`, a line feed, and `hello`

#### Scenario: An empty body

- **WHEN** the same wire sends a message with an empty body
- **THEN** the frame is the head line `message 1 0`, the hop line, and no body bytes

### Requirement: Each crossing adds one hop

Sending a message on a wire SHALL add one hop to the end of its hops: the sending cell's identity and output, then the wire's plug. Sending a message received from another wire SHALL keep its earlier hops and add one. The receiving end SHALL give each message with every hop it arrived with, in order.

#### Scenario: One hop

- **WHEN** `src` sends `a` on its wire from `news` to `dst/take`
- **THEN** `dst` receives `a` with one hop, from `<identity of src>/news` to `<identity of dst>/take`

#### Scenario: Hops through a middle cell

- **WHEN** on the memory body `src.news` is plugged to `mid/take` and `mid.news` to `dst/take`, `mid`'s answerer at `take` sends each message it receives on a wire on its own `news`, and `src` sends `a`
- **THEN** `dst` receives `a` with two hops, first from `<identity of src>/news` to `<identity of mid>/take`, then from `<identity of mid>/news` to `<identity of dst>/take`

### Requirement: The last hop is checked

The receiving end SHALL accept a message only when it has at least one hop and its last hop runs from a plug whose identity is the one the link proved for the opener to the plug of the receiving cell's own identity and the input the stream was opened to. Earlier hops SHALL be given as the sender wrote them, and this layer SHALL NOT check them.

#### Scenario: A last hop from someone else

- **WHEN** an admitted bare endpoint opens `take` of `dst` naming `text/plain` and writes a frame whose one hop runs from a plug of another identity to `<identity of dst>/take`
- **THEN** the receiving end gives no message, its error says the last hop does not run from the opener to `take`, and it writes the line `refused: route`

#### Scenario: A last hop to another port

- **WHEN** an admitted bare endpoint writes to `take` a frame whose one hop runs from its own identity to `<identity of dst>/other`
- **THEN** the receiving end gives no message and writes the line `refused: route`

#### Scenario: A message with no hops

- **WHEN** an admitted bare endpoint writes to `take` the head line `message 0 1` and one byte
- **THEN** the receiving end gives no message and writes the line `refused: route`

### Requirement: A message crosses at most sixteen hops

A message SHALL have at most 16 hops. Sending a message that already has 16 SHALL write nothing to the stream and SHALL be an error that says the message has crossed 16 hops and that its wires may form a loop. The receiving end SHALL refuse a frame that declares more than 16.

#### Scenario: A loop is stopped

- **WHEN** on the memory body the output `news` of a cell `ping` is plugged to the input `take` of a cell `pong` and `pong.news` to `ping/take`, each cell's answerer at `take` sends every message it receives on a wire on its own `news`, and `ping` sends `a`
- **THEN** `a` is received 16 times in all, the 16th time with 16 hops, and the next send is refused with the error for 16 hops, naming the output it was sent on

### Requirement: A frame that is not one is refused

The receiving end SHALL refuse what is not a frame: write the line `refused: ` with a reason, finish its writing side, read no more, and give an error with the reason. The reason SHALL be the first that holds: `malformed`, a line is out of form or too long, or the stream ends inside a message; `hops`, over 16 hops declared; `size`, a body over 1,048,576 bytes declared (both judged on the head line, before any hop line); `route`, no hop, or a last hop not from the opener to this input.

#### Scenario: A head that is not one

- **WHEN** an admitted bare endpoint writes to `take` the head line `message 01 5`, the head line `msg 1 5`, 33 bytes with no line feed, or a hop line that is not two plugs
- **THEN** the receiving end gives no message and writes the line `refused: malformed`

#### Scenario: Too many hops declared

- **WHEN** an admitted bare endpoint writes to `take` the head line `message 17 1`
- **THEN** the receiving end gives no message and writes the line `refused: hops`

#### Scenario: Too large a body declared

- **WHEN** an admitted bare endpoint writes to `take` the head line `message 1 1048577`
- **THEN** the receiving end gives no message and writes the line `refused: size`

#### Scenario: The stream ends inside a message

- **WHEN** an admitted bare endpoint writes to `take` a head line for a body of 5 bytes, its hop line and `hel`, and finishes
- **THEN** the receiving end gives no end of the stream, its error says the stream ended inside a message, and it writes the line `refused: malformed`

### Requirement: Messages arrive in order and unchanged

The receiving end SHALL give the messages of a wire in the order they were sent, each with its body unchanged, and SHALL give the end only when the opener finished the stream after a whole message.

#### Scenario: Three messages in order

- **WHEN** `src` sends `a`, an empty body and `c` on one wire and finishes
- **THEN** `dst` receives `a`, the empty body and `c` in that order, each with one hop, and then the end

#### Scenario: A megabyte message

- **WHEN** `src` sends one message whose body is 1,048,576 bytes of a fixed pattern
- **THEN** `dst` receives exactly those bytes as one message

### Requirement: Finishing says every message was read

Finishing a wire SHALL finish the opener's writing side and wait, until the caller's deadline, for an answer of at most 32 bytes. The receiving end SHALL write the line `done` and finish once it has given the end. The finish SHALL succeed only on `done`, SHALL give the reason on `refused: ` with a reason, SHALL otherwise be an error, and SHALL close the connection when it returns.

#### Scenario: Finished and read

- **WHEN** `src` sends three messages and finishes, and `dst`'s answerer receives until the end
- **THEN** `src`'s finish succeeds after `dst` has been given the end

#### Scenario: Finished and refused

- **WHEN** `src` sends `a` on a wire to `dst/take` and finishes, and `dst`'s answerer at `take`, not taking the stream as a wire, reads to the end and writes the line `refused: route`
- **THEN** the finish is an error that gives the reason `route`

#### Scenario: Finished and not answered

- **WHEN** `dst`'s answerer stops receiving after the first message and holds the stream, and `src` finishes with a deadline of half a second
- **THEN** the finish is the link's error for time running out

### Requirement: A cut wire says so at both ends

When the link under a wire is lost, stalled or closed without the opener finishing, the receiving end SHALL give the link's error and SHALL NOT give the end, and the opener's next send or its finish SHALL give the link's error. An error that came from the link, the cell layer, the port layer or the plug layer SHALL keep its meaning.

#### Scenario: Cut after one message

- **WHEN** on the memory body `src` sends `a` on a wire, `dst` receives it, and the link is then cut
- **THEN** `dst`'s next receive gives the link's error for a lost link, and `src`'s finish gives the link's error for a lost link

#### Scenario: The opener closes without finishing

- **WHEN** `src` sends `a` and closes the wire's connection without finishing
- **THEN** `dst` receives `a`, and its next receive gives an error and not the end

### Requirement: A replug takes effect at the next open of a wire

A plug, unplug or replug of an output made while a wire on it is open SHALL leave that wire carrying messages to the cell it reached until it is finished, and SHALL take effect at the next open of a wire on that output, with no restart.

#### Scenario: Re-pointed while a wire is open

- **WHEN** `src` has a wire open on `news` to `dst`, `news` is re-plugged to `other/take`, `src` sends `a` on the open wire, finishes it, opens `news` again and sends `b`
- **THEN** `dst` receives `a`, and `other` receives `b` with the hop from `<identity of src>/news` to `<identity of other>/take`

### Requirement: The same wire in one process and across a link

The wire SHALL behave the same on the link's memory body, between cells in one process, and on its network body, between cells across a link: the same messages, hops, answers and errors.

#### Scenario: The exit test

- **WHEN** `src` and `dst`, each admitting the other, run once on the memory body in one process and once on the network body on the loopback address, and in each `src` opens a wire on `news`, sends `a`, an empty body and 1,048,576 bytes of a fixed pattern, and finishes
- **THEN** in both runs `dst` receives the same three bodies in order, each with the one hop from `<identity of src>/news` to `<identity of dst>/take`, then the end, and `src`'s finish succeeds

### Requirement: The wire builds natively, for the browser and as a component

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

Every error this layer returns SHALL say what was wrong and what the caller is to do about it, in one line. An error about a port SHALL name the port and list the outputs the board declares. A default given in place of a wire SHALL say, in one line, the output, the plug tried and why it was not used.

#### Scenario: An error about an output

- **WHEN** a cell opens a wire on `nws`, which its board does not declare
- **THEN** the error is one line that names `nws`, lists the outputs of the board with their short names, and says to open a wire on one of the outputs listed

#### Scenario: A refusal said in one line

- **WHEN** a receiving end refuses a frame with the reason `size`
- **THEN** its error is one line that gives the reason `size`, the limit of 1,048,576 bytes, and says to send the body in parts or open a slot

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

### Requirement: A receiving end may hold back done

A receiving end SHALL be able to hold back `done` at the end of a stream: it reads to the end, writes nothing, and then either writes `done` or refuses the stream with a reason. The opener's finish SHALL say what the receiving end decided after it had passed every message on. A receiving end that does not hold `done` back SHALL write it at the end, as before.

#### Scenario: Done held back, then written

- **WHEN** `dst`'s answerer holds `done` back, `src` sends `a` and finishes, and the answerer writes `done` after reading to the end
- **THEN** `src`'s finish succeeds only after the answerer has seen the end of the stream

#### Scenario: Done held back, then refused

- **WHEN** `dst`'s answerer holds `done` back, reads `a` and the end, and then refuses the stream with the reason `wall`
- **THEN** `src`'s finish gives the reason `wall`

### Requirement: A receiving end may refuse its stream for a room

What answers at an input SHALL be able to refuse the stream it took as a wire with the reason `room`, before any message or after any whole one, as with any other reason. The reason `room` SHALL say that the program half of the receiving cell refused a message or was stopped. The opener's finish SHALL give the reason and say to read the receiving cell's report.

#### Scenario: Refused by a room

- **WHEN** `dst`'s answerer receives one message and then refuses the stream with the reason `room`, and `src` sends `a` and finishes
- **THEN** the line `refused: room` is written, nothing more is read, and `src`'s finish is an error that gives the reason `room` and says the program half of `dst` refused the message or was stopped, and to read the report of the cell that started `dst`
