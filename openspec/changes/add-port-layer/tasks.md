# Tasks

Proving command for this change: `cargo test -p conky-cell -p conky-port` from `rust/` (both link bodies, each crate under five seconds warm). For a landing, once: the WebAssembly checks and the dependency check of 9.1, and `scripts/check` in full.

Each test carries the name of the scenario it holds. Stop and report if a task in section 1 fails, or if any task seems to need a crate the design does not list: the choice goes back to the architect. `saphyr` 0.4.1 is listed, approved by the owner on 7 December 2026. The cell comes first (sections 2 to 4) and is green before the port crate is begun.

## 1. Walk the unknowns by hand before building on them

- [x] 1.1 With the reference: write the description of `design.md` (frontmatter with `ports`, then a body) to a file and read it with `conky.page`'s reader. Confirm that it parses, that `identity`, `name` and each port's `name`, `kind` and `type` come back as text, and that the values `'true'`, `'7 of 9'`, `'it''s: me'` and `'wasi:http/handler@0.2.0'` come back as the text inside the quotes. Record the result in the crate's README. This is a check by hand and adds no test that needs Python.
- [x] 1.2 With the link alone, on the memory body and the network body: an endpoint accepts on `conky/cell/1` and `conky/port/1`; a second opens a stream on `conky/port/1`, writes `greet text/plain\n` and `hello` in one write and finishes; the first reads the line one byte at a time, writes `ok\n`, reads `hello` to the end and writes `hi`. Then two streams on one connection, the first left open, both answered from one future with the cell's poll list.
- [x] 1.3 With `conky-port` added as an empty crate (task 5.1): the two WebAssembly checks succeed with no feature flag, and `cargo tree -p conky-port -e features,normal` shows no `iroh` and no `tokio` feature beyond `sync`.

## 2. The cell: the description is a document

- [x] 2.1 `description.rs`: the document form of the spec. Write `---`, `cell: 1`, `identity`, `name`, further fields, `---`, body. The value rule (plain or single-quoted) for writing and reading. Read field lines and lines under a field; keep unknown fields and the body as bytes; reading and writing again gives the same bytes; equality is equality of text. The limit stays 4096 bytes. Remove the line form and its faults; nothing of it is kept.
- [x] 2.2 The errors: each fault of "Text that is not a description", and the two reference texts `page does not start with frontmatter` and `frontmatter is not closed`, each with what form a description has.
- [x] 2.3 `Cell::make` takes a body and further fields, with the refusals of the spec. `home.rs`: the folder home's file is `description.md`.
- [x] 2.4 Tests to change in `tests/description.rs`: `a_description_is_written_and_read_back` (the five lines); `a_field_from_a_later_layer` (read with no error, and kept); `text_that_is_not_a_description` (the new faults); `two_cells_with_one_name` (still differs in the identity only). Tests to add there: `a_description_with_a_body`, `text_that_is_not_a_page`, `a_frontmatter_line_that_is_not_one`, `a_value_that_needs_quotes`, `an_identity_that_starts_with_a_digit`, `a_plain_value_that_should_have_been_quoted`, `the_same_bytes_come_back`, `two_descriptions_that_differ_in_a_kept_field`.
- [x] 2.5 Tests to change in `tests/homes.rs`: `made_in_a_folder`, `a_home_that_already_holds_a_cell`, `a_home_that_holds_part_of_a_cell` and `a_description_that_is_not_the_secrets` (the file `description.md`). Tests to add there: `made_with_a_further_field_and_a_body`, `a_further_field_that_is_not_one`.
- [x] 2.6 Tests to change in `tests/common/suite.rs`: `the_link_carries_the_question` (the bytes of a document, not three lines) and `a_description_of_the_limit_is_accepted` (padded to 4096 bytes through the body). Read `liar`, `a_description_that_names_another_identity`, `an_answer_that_is_too_long`, the recording body in `tests/common/recording.rs` and the printing tests in `tests/memory.rs` for any text built by hand in the line form, and bring each to the document form.

## 3. The cell: further labels, the lent endpoint, the stop during a start

- [x] 3.1 `start` takes further labels with answerers; the settings gain each label; the life hands a connection to the answerer for its label, in the same poll list and the same 32; `conky/cell/1` and a label given twice are refused and the cell is left stopped. Expose the poll list to the crate above.
- [x] 3.2 A running cell dials for a layer above from its own endpoint; a stopped cell refuses.
- [x] 3.3 A stop during a start is remembered: when the opening returns, the endpoint is closed, the start returns the error of the spec, and the cell is stopped.
- [x] 3.4 Tests to add to the suite, on both bodies: `a_registered_label_is_answered`, `a_label_nobody_registered`, `a_label_that_cannot_be_registered`, `stopping_ends_what_a_label_holds`, `dialled_from_a_running_cell`, `dialled_from_a_stopped_cell`, `stopped_while_starting` (an opening that waits on a signal the test holds).

## 4. The cell is green again

- [x] 4.1 `cargo test -p conky-cell` passes, under five seconds warm, and the crate's README table of tests and scenarios matches the spec as changed.

## 5. The port crate

- [x] 5.1 Add `rust/crates/conky-port/` to the workspace's members: `conky-cell`, `conky-link` with default features off, and `tokio` 1.54.1 with `sync` only if the stream list needs it, as dependencies; `conky-link` with `iroh` and `tokio` with its runtime as development dependencies; the workspace's lints. Commit the change to `rust/Cargo.lock`, which gains no package but the crate itself.
- [x] 5.2 `Port` and `Kind`: the name, kind and type rules and their errors.
- [x] 5.3 `Board`: no name twice, the standard order, the short names.
- [x] 5.4 The `ports` field: written in the standard order with `name`, `kind`, `type`, values by the description's rule; read from a description with unknown keys of an entry skipped; every refusal of "A ports field that is not a board"; the empty board when the field is absent.
- [x] 5.5 `make` with a board and a body, through the cell's further fields; the refusal of a board that does not fit. The exact-text test with the secret and identity the spec names.

## 6. Answering

- [x] 6.1 `Answerers` and `start`: read the board from the cell's description, refuse an answerer for a port that is not a declared input, register `conky/port/1` with the cell.
- [x] 6.2 The answerer for `conky/port/1`: for each stream of a connection, read the first line one byte at a time within 98 bytes, run the checks in their order, write `ok` and hand the stream, the port's name and the opener's identity to the port's answerer, or write `refused: ` with the reason and the description and finish. Streams of one connection are answered together, at most 32 at once; a unit test holds the constant.

## 7. Listing and opening

- [x] 7.1 `ports_of`: the cell's `ask`, then `Board::of`.
- [x] 7.2 `open` from a bare endpoint: dial for `conky/port/1` with the time allowed, write the first line, read the answer line within 32 bytes; on `ok` give the stream; on a refusal read the description within the limit, check it as an asker does, and return the reason and the board; the whole raced against the caller's deadline. The opener closes the connection when the stream is done.
- [x] 7.3 `open_from` a running cell: the output named is checked against the cell's own board before any dial, its type is the type sent, and the dial is made through the cell's lent endpoint.
- [x] 7.4 The errors, each one line: the port, the reason, the board with short names, and what to do. The link's and the cell's errors carried through with their meaning; the error for an endpoint that does not accept `conky/port/1`.

## 8. One suite, both bodies

- [x] 8.1 Write the suite once over the link's `Endpoint` and run it on the memory body and the network body: listing, a stream opened and answered, a megabyte through a port, each refusal reason, a label that is not a port, each answerer getting its own streams, an opener that is not admitted, opening from an output and each refusal of it, a bare endpoint, an input with no answerer, an answerer for an undeclared port.
- [x] 8.2 With the link alone: a refusal that names another identity, an answer that is neither, a first line that is not one, bytes behind a refused first line, two streams on one connection. On the memory body: a stalled opener and a second one, a cut in the middle of a port's stream.
- [x] 8.3 The two-process tests on the network body: a cell lists its ports to another cell; the board comes back from a folder home opened by a second process. Skip them with one line where loopback cannot be bound.
- [x] 8.4 The crate's README: what the crate is, the three commands, the result of task 1.1, and the table of which test holds which scenario.

## 9. Targets and time

- [x] 9.1 Extend the Rust part of `scripts/check` so that it covers the new crate: the WebAssembly loop checks `conky-port` for `wasm32-unknown-unknown` and `wasm32-wasip2` beside `conky-link` and `conky-cell`, and the check fails with one line saying what to do if `cargo tree -p conky-port -e features,normal` shows `iroh` or a `tokio` feature beyond `sync`. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` already run over the whole workspace; confirm that they pick the crate up. Make the same change in the Rust job of the hosted checks.
- [x] 9.2 Time `cargo test -p conky-cell` and `cargo test -p conky-port` on a warm build and record both figures in the status page. Over five seconds for either is a finding to fix, not to accept.

## 10. Words and records

- [x] 10.1 Write the decision record: the description is a document in the form of a page, the board is declared in it, the three kinds, the standard order and the short names, the port protocol and its refusal, the further labels and the stop during a start, and the prior art weighed, with its `arch` frontmatter so the generated index picks it up. Add a line to decision 0082 that its line form and its file name `description` are replaced by this record.
- [x] 10.2 Add the names this layer exposes to `docs/reference/vocabulary.md` (`port`, `board`, `kind`, `type`, `short name`, `answerer`, the label `conky/port/1`, the file `description.md`) and a page for the layer at `docs/primitives/port.md`, with the targets table, the table of what is left to the layers above and what is not built. Bring `docs/primitives/cell.md` up to the document form.
- [x] 10.3 Add one line to the context of `openspec/config.yaml`: a layer's configuration and a cell's description of itself are documents in the form of a page, and a layer that needs a setting says which document holds it.
- [x] 10.4 Say in `docs/project/status.md` what is built and what is not: slots hold nothing; an output is not bound; a stream is not framed; a type is not checked; admission is for the whole cell; an answerer is not confined; the YAML read is a closed subset; the suite is not run inside a browser or as a component. Bring the built-so-far line of the roadmap's Rust step up to date.
- [x] 10.5 Add the changelog line.
- [x] 10.6 Run `scripts/check` once, in full, for the landing.
