//! Documents and rewrites: what needs no link and no engine.
use conky_cell::{Cell, MemoryHome};
use conky_link::{Identity, memory::MemoryEndpoint};
use conky_port::{Board, Kind, Port, admit, make};
use conky_room::{ANSWERS, Error, Kind as RoomKind, Program, Rooms, name};

const ECHO_SECRET: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
const OUTSIDE: &str = "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025";
const EMPTY: &str = "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const OTHER: &str = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn hex(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

/// `echo`, made with the secret of the spec: `take` in, admitting `fc51...`, and `news` out.
fn echo() -> Cell<MemoryEndpoint> {
    let board = Board::new([
        Port::new("take", Kind::In, "text/plain").unwrap(),
        Port::new("news", Kind::Out, "text/plain").unwrap(),
    ])
    .unwrap();
    let cell = make(MemoryHome::new(), "echo", hex(ECHO_SECRET), &board, "").unwrap();
    admit(&cell, "take", &[Identity::from_text(OUTSIDE).unwrap()]).unwrap();
    cell
}

const BEFORE: [&str; 13] = [
    "---",
    "cell: 1",
    "identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
    "name: echo",
    "ports:",
    "- name: take",
    "  kind: in",
    "  type: text/plain",
    "  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025",
    "- name: news",
    "  kind: out",
    "  type: text/plain",
    "---",
];

fn lines(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// The text form of a description whose own text is `BEFORE` with these lines before the last.
fn with_fields(fields: &[&str]) -> String {
    let mut all: Vec<&str> = BEFORE[..12].to_vec();
    all.extend_from_slice(fields);
    all.push("---");
    lines(&all)
}

fn page(front: &[&str]) -> String {
    format!("---\n{}---\n", lines(front))
}

#[test]
fn a_program_named_in_a_description() {
    let cell = echo();
    assert_eq!(cell.description().to_text(), lines(&BEFORE));
    name(&cell, Some(&Program::new(EMPTY).unwrap())).unwrap();
    let expected = lines(&[
        "---",
        "cell: 1",
        "identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        "name: echo",
        "ports:",
        "- name: take",
        "  kind: in",
        "  type: text/plain",
        "  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025",
        "- name: news",
        "  kind: out",
        "  type: text/plain",
        "program: 'sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'",
        "answers: 'conky:room/cell@0.1.0'",
        "---",
    ]);
    assert_eq!(cell.description().to_text(), expected);
    // The digest of no bytes is the one the spec names.
    assert_eq!(Program::digest_of(b""), EMPTY);
    let program = Program::of(&cell.description()).unwrap().unwrap();
    assert_eq!(program.digest(), EMPTY);
    assert_eq!(program.answers(), ANSWERS);
}

#[test]
fn a_program_field_that_is_not_one() {
    let bad = |fields: &[&str]| -> Error {
        let text = with_fields(fields);
        let description = conky_cell::Description::from_text(text.as_bytes()).unwrap();
        Program::of(&description).unwrap_err()
    };
    let upper = format!("program: 'sha256:{}'", "A".repeat(64));
    let short = format!("program: 'sha256:{}'", "a".repeat(63));
    let other_algorithm = format!("program: 'sha512:{}'", "a".repeat(64));
    let answers = "answers: 'conky:room/cell@0.1.0'";
    let program = format!("program: '{EMPTY}'");
    let cases: [(&[&str], &str); 7] = [
        (&[&upper, answers], "not `sha256:`"),
        (&[&short, answers], "not `sha256:`"),
        (&[&other_algorithm, answers], "not `sha256:`"),
        (&[&format!("program: {EMPTY}"), answers], "rule for a value"),
        (&[&program], "no `answers` beside it"),
        (
            &["answers: 'conky:room/cell@0.1.0'"],
            "no `program` beside it",
        ),
        (
            &[&program, "answers: 'conky:room/cell@0.2.0'"],
            "an interface this layer does not answer",
        ),
    ];
    for (fields, why) in cases {
        let error = bad(fields);
        let line = error.to_string();
        assert!(
            matches!(error, Error::BadProgram { .. }),
            "{fields:?}: {line}"
        );
        assert!(line.contains(why), "{fields:?}: {line}");
        assert!(!line.contains('\n'), "{line}");
        // The line gives the form of both fields.
        assert!(line.contains("`sha256:` and 64 lowercase hexadecimal characters"));
        assert!(line.contains(ANSWERS));
    }
}

#[test]
fn no_program_named() {
    assert_eq!(Program::of(&echo().description()), Ok(None));
}

#[test]
fn named_and_named_again() {
    let cell = echo();
    let before = cell.description().to_text();
    name(&cell, Some(&Program::new(EMPTY).unwrap())).unwrap();
    let first = cell.description().to_text();
    assert_eq!(
        first,
        with_fields(&[
            &format!("program: '{EMPTY}'"),
            "answers: 'conky:room/cell@0.1.0'"
        ])
    );
    name(&cell, Some(&Program::new(OTHER).unwrap())).unwrap();
    let second = cell.description().to_text();
    let changed: Vec<(&str, &str)> = first
        .lines()
        .zip(second.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(
        changed,
        [(
            "program: 'sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'",
            "program: 'sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad'"
        )]
    );
    assert_eq!(first.lines().count(), second.lines().count());
    name(&cell, None).unwrap();
    assert_eq!(cell.description().to_text(), before);
}

#[test]
fn a_machine_that_offers_components() {
    let rooms = Rooms::of(&page(&["rooms:", "- kind: component"])).unwrap();
    assert_eq!(rooms.offered(), [RoomKind::Component]);
    assert!(rooms.skipped().is_empty());
}

#[test]
fn a_kind_from_a_later_layer() {
    let document = page(&[
        "rooms:",
        "- kind: sandbox",
        "- kind: component",
        "  program: /usr/bin/bwrap",
    ]);
    let rooms = Rooms::of(&document).unwrap();
    assert_eq!(rooms.offered(), [RoomKind::Component]);
    assert_eq!(rooms.skipped().len(), 1);
    let said = &rooms.skipped()[0];
    assert!(
        said.contains("`sandbox`") && said.contains("not built here"),
        "{said}"
    );
}

#[test]
fn a_rooms_field_that_is_not_one() {
    let cases: [(&[&str], &str); 3] = [
        (&["rooms: component"], "a single value"),
        (&["rooms:", "- program: bwrap"], "no `kind`"),
        (
            &["rooms:", "- kind: component", "- kind: component"],
            "listed twice",
        ),
    ];
    for (front, why) in cases {
        let error = Rooms::of(&page(front)).unwrap_err();
        let line = error.to_string();
        assert!(matches!(error, Error::BadRooms { .. }), "{front:?}: {line}");
        assert!(line.contains(why), "{front:?}: {line}");
        assert!(
            line.contains("`rooms` is a list of entries, each with a `kind`, once"),
            "{line}"
        );
        assert!(!line.contains('\n'));
    }
}

/// A document with no `rooms` field offers what this build has, as no document does.
#[test]
fn no_document() {
    let rooms = Rooms::default();
    assert_eq!(Rooms::of(&page(&["name: marionette"])).unwrap(), rooms);
    if cfg!(feature = "wasmtime") {
        assert_eq!(rooms.offered(), [RoomKind::Component]);
    } else {
        assert!(rooms.offered().is_empty());
    }
}
