# conky-cell

The cell: one keyed, named thing with a life of its own, kept in a home and able to say what it is, and whose description can be rewritten. Layer 1 of the Rust core. See `docs/primitives/cell.md`, the requirements in `openspec/specs/cell/spec.md`, and decisions 0082 and 0083. The description is a document in the form of a page, and all frontmatter is read and written in one module, `conky_cell::frontmatter` (reading is `saphyr` 0.4.1).

```bash
cd rust
cargo test -p conky-cell                                  # both link bodies, a second or two warm
cargo check -p conky-cell --target wasm32-unknown-unknown # the browser (no folder home)
cargo check -p conky-cell --target wasm32-wasip2          # a component
```

## Which test holds which scenario

Tests are named after their scenario. `suite` means a function in `tests/common/suite.rs`, written once over the link's `Endpoint` and run by `tests/memory.rs` against the memory body and by `tests/network.rs` against the network body under the same name. The network tests need to bind loopback; where that fails they print one line that says so and stop. `rewrite.rs` holds the rewrite scenarios: the two with a running cell are written once over the link's `Endpoint` and run on both bodies, in its modules `memory` and `network`.

| Scenario | Test | Where |
|---|---|---|
| Where it runs is not in what it is | `where_it_runs_is_not_in_what_it_is` | suite |
| A name that is not one | `a_name_that_is_not_one` | `description.rs` |
| Two cells with one name | `two_cells_with_one_name` | `description.rs` |
| A description is written and read back | `a_description_is_written_and_read_back` (the exact five lines of the spec) | `description.rs` |
| A description with a body | `a_description_with_a_body` | `description.rs` |
| A field from a later layer | `a_field_from_a_later_layer` | `description.rs` |
| Text that is not a description | `text_that_is_not_a_description` (matches the `Fault` variant of each case) | `description.rs` |
| Text that is not a page | `text_that_is_not_a_page` | `description.rs` |
| A frontmatter line that is not one | `a_frontmatter_line_that_is_not_one` | `description.rs` |
| A value that needs quotes | `a_value_that_needs_quotes` | `description.rs` |
| An identity that starts with a digit | `an_identity_that_starts_with_a_digit` | `description.rs` |
| A plain value that should have been quoted | `a_plain_value_that_should_have_been_quoted` | `description.rs` |
| The same bytes come back | `the_same_bytes_come_back` | `description.rs` |
| Two descriptions that differ in a kept field | `two_descriptions_that_differ_in_a_kept_field` | `description.rs` |
| Made with a further field and a body | `made_with_a_further_field_and_a_body` | `homes.rs` |
| A further field that is not one | `a_further_field_that_is_not_one` | `homes.rs` |
| Two homes side by side | `two_homes_side_by_side` | `homes.rs` |
| Made in a folder | `made_in_a_folder` (Unix: files, mode `0600`, contents) | `homes.rs` |
| Opened from its home | `opened_from_its_home` (memory and folder, one process), `opened_and_started_again_in_another_process` (a second process) | `homes.rs`, `network.rs` |
| A home that already holds a cell | `a_home_that_already_holds_a_cell` | `homes.rs` |
| A home that holds no cell | `a_home_that_holds_no_cell` | `homes.rs` |
| A home that holds part of a cell | `a_home_that_holds_part_of_a_cell` | `homes.rs` |
| A description that is not the secret's | `a_description_that_is_not_the_secrets` | `homes.rs` |
| A folder that cannot be written | `a_folder_that_cannot_be_written` (a folder under a file, which fails for any user) | `homes.rs` |
| Stopped and started again | `stopped_and_started_again` | suite |
| Started again in another process | `opened_and_started_again_in_another_process` | `network.rs` |
| A stopped cell answers nobody | `a_stopped_cell_answers_nobody` | suite |
| Started twice | `started_twice` | suite |
| Stopped while starting | `stopped_while_starting` (an opening that waits on a signal the test holds) | suite |
| A registered label is answered | `a_registered_label_is_answered` | suite |
| A label nobody registered | `a_label_nobody_registered` | suite |
| A label that cannot be registered | `a_label_that_cannot_be_registered` | suite |
| Stopping ends what a label holds | `stopping_ends_what_a_label_holds` | suite |
| Dialled from a running cell | `dialled_from_a_running_cell` | suite |
| Dialled from a stopped cell | `dialled_from_a_stopped_cell` | suite |
| Stopped twice | `stopped_twice` | suite |
| A life that is driven | `a_life_that_is_driven`, and on a multi-thread runtime `the_life_can_be_spawned_on_many_threads` | suite |
| A life that nobody drives | `a_life_that_nobody_drives` | suite |
| Two cells in two processes | `two_cells_in_two_processes` | `network.rs` |
| The same exchange on the memory body | `the_same_exchange_on_the_memory_body` (run on both bodies) | suite |
| An endpoint that is not a cell | `an_endpoint_that_is_not_a_cell` | suite |
| An asker that is not admitted | `an_asker_that_is_not_admitted` | suite |
| Nobody is admitted by default | `nobody_is_admitted_by_default` | suite |
| Admission set in code | `admission_set_in_code` (the test helper writes the page's `admit` lists) | suite |
| Admitted by a rewrite while running | `admitted_by_a_rewrite_while_running` | suite |
| An admit field in a description | `an_admit_field_in_a_description` | `description.rs` |
| An admit field that is not one | `an_admit_field_that_is_not_one` | `description.rs` |
| A description that names another identity | `a_description_that_names_another_identity` | suite |
| An answer that is too long | `an_answer_that_is_too_long` (the asker reads at most the limit and one byte more; the byte tells a description of exactly 4096 bytes from a longer answer, held by `a_description_of_the_limit_is_accepted`) | suite |
| An answer that is cut short | `an_answer_that_is_cut_short` (a cut is a setting of the memory body) | `memory.rs` |
| A stalled asker and a second one | `a_stalled_asker_and_a_second_one` (a stall is a setting of the memory body); the limit itself by `a_cell_holds_at_most_thirty_two_connections` and `the_thirty_third_connection_waits_for_a_place` | `memory.rs`, `lib.rs` |
| A key is never sent over a link | `a_key_is_never_sent_over_a_link` (a recording body keeps every byte written and searches for both secrets as bytes, as hexadecimal text and as a debug array) | `memory.rs` |
| A cell and its home are printed | `a_cell_and_its_home_are_printed` (also every error the test makes) | `memory.rs` |
| A rewrite that is refused | `a_rewrite_that_is_refused` (another identity, another name, a first field other than `cell: 1`, a line that is not a field, 4097 bytes: the error variant and its reason, and the home and the cell unchanged) | `rewrite.rs` |
| Two rewrites at once | `two_rewrites_at_once` (two threads at a barrier, on a memory home and a folder home) | `rewrite.rs` |
| Rewritten and opened again | `rewritten_and_opened_again` (a second process opens the folder; the folder holds `secret` and `description.md` only) | `rewrite.rs` |
| A running cell gives the rewritten description | `a_running_cell_gives_the_rewritten_description` | `rewrite.rs` |
| A home that cannot be written | `a_home_that_cannot_be_written` (a folder in the place of `description.md.new`, which fails for any user, so it does not need Unix) | `rewrite.rs` |
| Rewritten while stopped | `rewritten_while_stopped` | `rewrite.rs` |
| Rewritten in a folder | `rewritten_in_a_folder` (files, `secret` unchanged with mode `0600` on Unix, the rewritten text) | `rewrite.rs` |
| The browser target | `cargo check -p conky-cell --target wasm32-unknown-unknown`, in `scripts/check` | |
| The component target | `cargo check -p conky-cell --target wasm32-wasip2`, in `scripts/check` | |
| No network library is brought in | the `cargo tree -p conky-cell -e features,normal` check in `scripts/check` | |
| Every error says what to do next | each refusal test above asserts the error variant and, for the scenarios that name one, the words of what to do | the files above |

Other tests: `description.rs` holds the unit tests of the frontmatter call that sets or removes one key of one entry (`a_key_is_added_as_the_last_line_of_its_entry`, `a_key_is_replaced_where_it_stands`, `a_key_is_removed_and_the_rest_kept`, `a_value_is_written_by_the_rule_for_a_value`, `a_key_with_lines_under_it_is_replaced_whole`, `an_entry_that_does_not_exist`) and of the description with one field replaced (`a_description_with_one_field_replaced`, `a_field_that_cannot_replace`). `the_link_carries_the_question` walks the question on the link alone before the cell stands on it; `an_opened_endpoint_must_be_the_cells`, `a_failed_open_leaves_the_cell_stopped`, `nothing_but_the_label_is_answered`, `asking_from_a_cell_that_is_not_running`, `a_secret_file_that_is_not_one` and `made_with_a_fresh_secret_each_time` hold behaviour the spec does not name.

The result of a first check with the reference (task 1.1 of the port change): a description with a `ports` field and a body, written by this crate's rule, was read by `conky.page.parse`. `identity`, `name` and each port's `name`, `kind` and `type` came back as text, and the values `'true'`, `'7 of 9'`, `'it''s: me'` and `'wasi:http/handler@0.2.0'` came back as the text inside the quotes.

The results of the plug change's first walk (task 1.1): the folder home rewrites by writing `description.md.new` beside `description.md` and renaming it over it. On the host the folder then held `secret` and `description.md` only, and the file held the new bytes (`rewritten_in_a_folder`). `cargo check -p conky-cell --target wasm32-wasip2` succeeds with the rename in the folder home's code, since WASI gives `rename`. The rename is not followed by a sync of the folder, so a power cut may lose the last rewrite.
