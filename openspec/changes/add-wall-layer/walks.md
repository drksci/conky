# Walks 1.1 to 1.3 (scratch note, to be moved into the wall crate's README by task 8.5)

## 1.1 The frontmatter module on the document of `design.md` (walked by hand, 7 December)

- `read_entries` on the `ports` field gives `admit` as one string: `fc51...8025` plain (starts with a letter), `3d40...660c` as the text inside its quotes (written quoted because it starts with a digit). A list of two identities, the first starting with a letter, is written plain with one space between; read back, it is one string of identities separated by one space.
- `set_key(under, 0, "admit", Some(two identities))` replaces the `admit` line of `door` in place; `set_key(.., None)` removes it; setting it again puts it back as the entry's last line. Only that line differs in each case, and setting the one identity again gives back the original lines byte for byte.
- `read_entries` on `holds` gives `identity` as the text inside the quotes. `Description::with_field("holds", ...)` with a second entry added, then with the first removed: every other byte is kept (ports, plugs, admits), the results are 672 and 593 bytes, within 4096.
- Result: all as the design says. Nothing needs the frontmatter module widened.

## 1.2 Where the dial list's check goes (walked on the link, both bodies)

- Both bodies call `Settings::dialling().check(&identity)` as the first thing in `dial` after the closed check and before the address check (`memory.rs`, `network.rs`), and `Dialling` lives in `settings.rs`, which both bodies share. No `iroh` type is touched. A dial to an identity not on the list returns `Error::NotDialable` before anything is sent, on both bodies alike; `a_listed_identity_is_dialled`, `an_unlisted_identity_is_not_dialled` and `any_identity_by_default` run on both.

## 1.3 A crossing through a middle cell (the wire as it is)

- The wire's test `hops_through_a_middle_cell` (memory and network bodies) is the walk: src sends to `mid/take`; mid's answerer sends each message on from its own output `news`. The far cell sees `[src -> mid/take, mid/news -> dst/take]`, the middle cell saw only the first hop. The receiver at the far cell passes the message only because its last hop runs from the opener (the middle cell) to itself (`Receiver::route`). Two hops for one crossing, one added at the socket, exactly as `design.md` says.
