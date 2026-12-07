//! Ports, boards and the `ports` field, with no link: what a board is and how a description
//! declares it.
mod common;

use common::*;
use conky_cell::{Cell, Description, FolderHome, Home, MemoryHome};
use conky_link::memory::MemoryEndpoint;
use conky_port::{Board, Error, Kind, Port, PortsFault, make};

type MemoryCell = Cell<MemoryEndpoint>;

const SECRET: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
const IDENTITY: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";

fn hex(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

/// A description whose frontmatter has these further lines.
fn described(fields: &str) -> Description {
    Description::with(id(1), "ada", fields, "").unwrap()
}

#[test]
fn a_port_is_made() {
    let port = Port::new("greet", Kind::In, "text/plain").unwrap();
    assert_eq!(port.name(), "greet");
    assert_eq!(port.kind(), Kind::In);
    assert_eq!(port.type_label(), "text/plain");
}

#[test]
fn a_port_that_is_not_one() {
    for name in ["", "Greet", "9lives", &"a".repeat(33)] {
        let err = Port::new(name, Kind::In, "text/plain").unwrap_err();
        assert!(matches!(err, Error::BadName { .. }), "{name:?}: {err:?}");
    }
    let err = Kind::from_text("inout").unwrap_err();
    assert_eq!(
        err,
        Error::BadKind {
            given: "inout".into()
        }
    );
    for type_label in ["", &"t".repeat(65), "text plain"] {
        let err = Port::new("greet", Kind::In, type_label).unwrap_err();
        assert!(
            matches!(err, Error::BadType { .. }),
            "{type_label:?}: {err:?}"
        );
    }
    // The edges that are ports.
    Port::new("a".repeat(32), Kind::Slot, "t".repeat(64)).unwrap();
    Port::new("a-1", Kind::Out, "wasi:http/handler@0.2.0").unwrap();
}

#[test]
fn the_standard_order_and_the_short_names() {
    let board = Board::new([
        port("news", Kind::Out, "text/plain"),
        port("greet", Kind::In, "text/plain"),
        port("clock", Kind::Slot, "conky/instant/1"),
        port("ask", Kind::In, "text/plain"),
    ])
    .unwrap();
    let names: Vec<&str> = board.ports().iter().map(Port::name).collect();
    assert_eq!(names, ["greet", "ask", "news", "clock"]);
    let shorts: Vec<String> = board
        .ports()
        .iter()
        .map(|p| board.short_name(p).unwrap())
        .collect();
    assert_eq!(shorts, ["in0", "in1", "out0", "slot0"]);
    assert_eq!(board.short_name(&port("other", Kind::In, "x")), None);
}

#[test]
fn two_ports_with_one_name() {
    let err = Board::new([
        port("greet", Kind::In, "text/plain"),
        port("greet", Kind::Out, "text/plain"),
    ])
    .unwrap_err();
    assert_eq!(
        err,
        Error::NameTwice {
            name: "greet".into()
        }
    );
}

#[test]
fn a_cell_is_made_with_a_board() {
    let board = Board::new([
        port("greet", Kind::In, "text/plain"),
        port("news", Kind::Out, "text/plain"),
        port("clock", Kind::Slot, "conky/instant/1"),
    ])
    .unwrap();
    let cell: MemoryCell = make(MemoryHome::new(), "ada", hex(SECRET), &board, "").unwrap();
    let lines = [
        "---",
        "cell: 1",
        &format!("identity: {IDENTITY}"),
        "name: ada",
        "ports:",
        "- name: greet",
        "  kind: in",
        "  type: text/plain",
        "- name: news",
        "  kind: out",
        "  type: text/plain",
        "- name: clock",
        "  kind: slot",
        "  type: conky/instant/1",
        "---",
    ];
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    assert_eq!(cell.description().to_text(), text);
    assert_eq!(Board::of(&cell.description()).unwrap(), board);
}

#[test]
fn a_type_that_needs_quotes() {
    let board = Board::new([port("handle", Kind::In, "wasi:http/handler@0.2.0")]).unwrap();
    let cell: MemoryCell = make(MemoryHome::new(), "ada", secret(1), &board, "").unwrap();
    let text = cell.description().to_text();
    assert!(
        text.lines()
            .any(|l| l == "  type: 'wasi:http/handler@0.2.0'"),
        "{text}"
    );
    let read = Description::from_text(text.as_bytes()).unwrap();
    assert_eq!(
        Board::of(&read)
            .unwrap()
            .get("handle")
            .unwrap()
            .type_label(),
        "wasi:http/handler@0.2.0"
    );
}

#[test]
fn a_ports_field_that_is_not_a_board() {
    let entry = |lines: &str| format!("ports:\n{lines}");
    let err = |fields: String| Board::of(&described(&fields)).unwrap_err();
    let form = |e: Error| match e {
        Error::BadPorts(PortsFault::Form(fault)) => fault,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        form(err("ports: x\n".into())),
        conky_cell::Fault::NotASequence
    );
    assert_eq!(
        form(err(entry("  a: b\n"))),
        conky_cell::Fault::NotASequence
    );
    // An entry that lacks a key.
    for (lines, missing) in [
        ("- kind: in\n  type: t\n", "name"),
        ("- name: a\n  type: t\n", "kind"),
        ("- name: a\n  kind: in\n", "type"),
    ] {
        assert_eq!(
            err(entry(lines)),
            Error::BadPorts(PortsFault::Missing(missing))
        );
    }
    // A key twice is not YAML, and the description that holds it is refused where it is read.
    let text = format!(
        "---\ncell: 1\nidentity: {IDENTITY}\nname: ada\nports:\n- name: a\n  name: b\n  kind: in\n  type: t\n---\n"
    );
    assert!(matches!(
        Description::from_text(text.as_bytes()),
        Err(conky_cell::Error::BadDescription(
            conky_cell::Fault::NotYaml(_)
        ))
    ));
    // A kind that is none of the three, and a name used twice.
    assert_eq!(
        err(entry("- name: a\n  kind: inout\n  type: t\n")),
        Error::BadPorts(PortsFault::Port(Box::new(Error::BadKind {
            given: "inout".into()
        })))
    );
    assert_eq!(
        err(entry(
            "- name: a\n  kind: in\n  type: t\n- name: a\n  kind: out\n  type: t\n"
        )),
        Error::BadPorts(PortsFault::Port(Box::new(Error::NameTwice {
            name: "a".into()
        })))
    );
}

#[test]
fn a_board_that_does_not_fit() {
    let ports: Vec<Port> = (0..40)
        .map(|i| port(&format!("{}{i}", "n".repeat(30)), Kind::In, &"t".repeat(64)))
        .collect();
    let board = Board::new(ports).unwrap();
    let home = MemoryHome::new();
    let err = make::<MemoryEndpoint>(home.clone(), "ada", secret(1), &board, "").unwrap_err();
    assert_eq!(err, Error::TooLong { limit: 4096 });
    assert!(!home.holds_any().unwrap());
}

#[test]
fn the_board_comes_back_from_the_home() {
    let scratch = Scratch::new("board-from-home");
    let made: MemoryCell = make(
        FolderHome::at(scratch.path()),
        "ada",
        secret(1),
        &board(),
        "I keep the door.\n",
    )
    .unwrap();
    let opened = MemoryCell::open(FolderHome::at(scratch.path())).unwrap();
    assert_eq!(opened.description(), made.description());
    assert_eq!(Board::of(&opened.description()).unwrap(), board());
    assert_eq!(opened.description().body(), "I keep the door.\n");
}

#[test]
fn a_description_with_no_ports_field() {
    let cell = MemoryCell::make(MemoryHome::new(), "ada", secret(1)).unwrap();
    assert_eq!(Board::of(&cell.description()).unwrap(), Board::default());
    let made: MemoryCell =
        make(MemoryHome::new(), "ada", secret(1), &Board::default(), "").unwrap();
    assert_eq!(made.description(), cell.description());
}

#[test]
fn a_key_from_a_later_layer() {
    let fields = "ports:\n- name: clock\n  kind: slot\n  type: conky/instant/1\n  default: none\n";
    let read = Board::of(&described(fields)).unwrap();
    let expected = Board::new([port("clock", Kind::Slot, "conky/instant/1")]).unwrap();
    assert_eq!(read, expected);
}

const ADMITTED: &str = "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025";
const OTHER: &str = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";

fn identity(text: &str) -> conky_link::Identity {
    conky_link::Identity::from_text(text).unwrap()
}

fn greeter_cell() -> MemoryCell {
    let board = Board::new([port("greet", Kind::In, "text/plain")]).unwrap();
    make(MemoryHome::new(), "ada", hex(SECRET), &board, "").unwrap()
}

#[test]
fn a_wall_port_is_made() {
    let port = Port::new("door", Kind::Wall, "text/plain").unwrap();
    assert_eq!(port.name(), "door");
    assert_eq!(port.kind(), Kind::Wall);
    assert_eq!(port.type_label(), "text/plain");
    assert_eq!(port.kind().as_str(), "wall");
    assert_eq!(Kind::from_text("wall").unwrap(), Kind::Wall);
}

#[test]
fn wall_ports_come_last() {
    let board = Board::new([
        port("door", Kind::Wall, "text/plain"),
        port("news", Kind::Out, "text/plain"),
        port("post", Kind::Wall, "text/plain"),
        port("greet", Kind::In, "text/plain"),
    ])
    .unwrap();
    let names: Vec<&str> = board.ports().iter().map(Port::name).collect();
    assert_eq!(names, ["greet", "news", "door", "post"]);
    let shorts: Vec<String> = board
        .ports()
        .iter()
        .map(|p| board.short_name(p).unwrap())
        .collect();
    assert_eq!(shorts, ["in0", "out0", "wall0", "wall1"]);
}

#[test]
fn an_input_in_the_description_with_its_list() {
    let cell = greeter_cell();
    conky_port::admit(&cell, "greet", &[identity(ADMITTED)]).unwrap();
    assert_eq!(
        cell.description().to_text(),
        format!(
            "---\ncell: 1\nidentity: {IDENTITY}\nname: ada\nports:\n- name: greet\n  kind: in\n  type: text/plain\n  admit: {ADMITTED}\n---\n"
        )
    );
    // The board does not see the list, and the list is read back.
    assert_eq!(
        Board::of(&cell.description()).unwrap(),
        Board::new([port("greet", Kind::In, "text/plain")]).unwrap()
    );
    assert_eq!(
        Board::admitting(&cell.description()).unwrap(),
        [("greet".to_owned(), vec![identity(ADMITTED)])]
    );
}

#[test]
fn an_admit_that_is_not_one() {
    let wrong = |lines: &str| Board::of(&described(&format!("ports:\n{lines}"))).unwrap_err();
    let admit_fault = |e: Error| match e {
        Error::BadPorts(PortsFault::Admit { port, .. }) => port,
        other => panic!("{other:?}"),
    };
    // On an out or a slot entry.
    for kind in ["out", "slot"] {
        let lines = format!("- name: a\n  kind: {kind}\n  type: t\n  admit: {ADMITTED}\n");
        assert_eq!(admit_fault(wrong(&lines)), "a");
    }
    // Text that is not identities, two spaces, one identity twice.
    for value in [
        "ada".to_owned(),
        format!("{ADMITTED}  {OTHER}"),
        format!("{ADMITTED} {ADMITTED}"),
    ] {
        let value = conky_cell::frontmatter::write_value(&value);
        let lines = format!("- name: a\n  kind: wall\n  type: t\n  admit: {value}\n");
        let err = wrong(&lines);
        assert_eq!(admit_fault(err.clone()), "a");
        let said = err.to_string();
        assert!(
            said.contains("an input or a wall port once, as identities separated by one space"),
            "{said}"
        );
    }
    // Twice on one entry is not YAML, so the description that holds it is refused where read.
    let text = format!(
        "---\ncell: 1\nidentity: {IDENTITY}\nname: ada\nports:\n- name: a\n  kind: in\n  type: t\n  admit: {ADMITTED}\n  admit: {OTHER}\n---\n"
    );
    assert!(Description::from_text(text.as_bytes()).is_err());
}

#[test]
fn admitted_and_turned_away() {
    let cell = greeter_cell();
    let before = cell.description().to_text();
    conky_port::admit(&cell, "greet", &[identity(ADMITTED), identity(OTHER)]).unwrap();
    let both = cell.description().to_text();
    assert!(
        both.contains(&format!("  admit: {ADMITTED} {OTHER}\n")),
        "{both}"
    );
    conky_port::admit(&cell, "greet", &[identity(ADMITTED)]).unwrap();
    let one = cell.description().to_text();
    assert_eq!(one.matches("admit:").count(), 1);
    assert_eq!(one.find("  admit:"), both.find("  admit:"));
    conky_port::admit(&cell, "greet", &[]).unwrap();
    assert_eq!(cell.description().to_text(), before);
}

#[test]
fn admitting_a_port_that_takes_nothing_in() {
    let cell: MemoryCell = make(
        MemoryHome::new(),
        "ada",
        hex(SECRET),
        &Board::new([
            port("news", Kind::Out, "text/plain"),
            port("greet", Kind::In, "text/plain"),
            port("door", Kind::Wall, "text/plain"),
        ])
        .unwrap(),
        "",
    )
    .unwrap();
    let before = cell.description();
    for wrong in ["news", "nws"] {
        let err = conky_port::admit(&cell, wrong, &[identity(ADMITTED)]).unwrap_err();
        assert_eq!(
            err,
            Error::NotAdmitting {
                port: wrong.into(),
                ports: vec!["in0 greet".into(), "wall0 door".into()]
            }
        );
        assert!(err.to_string().contains("in0 greet; wall0 door"), "{err}");
        assert_eq!(cell.description(), before);
    }
}
