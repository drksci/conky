//! The description, and the rule for a name.
mod common;

use common::*;
use conky_cell::{Cell, Description, Error, Fault, Home, LIMIT, MemoryHome, frontmatter};
use conky_link::memory::MemoryEndpoint;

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

fn five_lines(name: &str) -> String {
    format!("---\ncell: 1\nidentity: {IDENTITY}\nname: {name}\n---\n")
}

fn fault(text: &str) -> Fault {
    match Description::from_text(text.as_bytes()) {
        Err(Error::BadDescription(fault)) => fault,
        other => panic!("{text:?} gave {other:?}"),
    }
}

#[test]
fn a_description_is_written_and_read_back() {
    let cell = MemoryCell::make(MemoryHome::new(), "ada", hex(SECRET)).unwrap();
    let text = cell.description().to_text();
    assert_eq!(text, five_lines("ada"));
    assert_eq!(
        Description::from_text(text.as_bytes()).unwrap(),
        cell.description()
    );
}

#[test]
fn a_description_with_a_body() {
    let cell = MemoryCell::make_with(
        MemoryHome::new(),
        "ada",
        hex(SECRET),
        "",
        "I keep the door.\n",
    )
    .unwrap();
    let text = cell.description().to_text();
    assert_eq!(text, format!("{}I keep the door.\n", five_lines("ada")));
    assert!(text.ends_with("---\nI keep the door.\n"));
    let read = Description::from_text(text.as_bytes()).unwrap();
    assert_eq!(read.body(), "I keep the door.\n");
    assert_eq!(read, cell.description());
}

#[test]
fn a_field_from_a_later_layer() {
    let text = format!("---\ncell: 1\nidentity: {IDENTITY}\nname: ada\ncolour: green\n---\n");
    let read = Description::from_text(text.as_bytes()).unwrap();
    assert_eq!(read.identity().to_text(), IDENTITY);
    assert_eq!(read.name(), "ada");
}

#[test]
fn text_that_is_not_a_description() {
    let good = five_lines("ada");
    assert_eq!(
        Description::from_text(&vec![b'x'; LIMIT + 1]).unwrap_err(),
        Error::TooLong { limit: LIMIT }
    );
    assert_eq!(fault(&good.replace("cell: 1", "cell: 2")), Fault::FirstLine);
    assert_eq!(fault(&good.replace("cell: 1\n", "")), Fault::FirstLine);
    assert_eq!(
        fault(&good.replace("cell: 1\nidentity", "identity: x\ncell: 1\nidentity")),
        Fault::Twice("identity".into())
    );
    assert_eq!(
        fault(&good.replace(&format!("identity: {IDENTITY}\n"), "")),
        Fault::Missing("identity")
    );
    assert_eq!(
        fault(&good.replace("name: ada\n", "")),
        Fault::Missing("name")
    );
    assert_eq!(fault(&format!("{good}x")), Fault::BodyNotEnded);
    assert_eq!(fault(&good.replace(IDENTITY, "nope")), Fault::Identity);
    assert_eq!(
        Description::from_text(&[0xff, 0xfe]).unwrap_err(),
        Error::BadDescription(Fault::NotText)
    );
}

#[test]
fn text_that_is_not_a_page() {
    let good = five_lines("ada");
    assert_eq!(fault(&good.replacen("---\n", "", 1)), Fault::NoFrontmatter);
    assert_eq!(fault("cell: 1\nname: ada\n"), Fault::NoFrontmatter);
    assert_eq!(fault(&good.replace("---\n", "")), Fault::NoFrontmatter);
    assert_eq!(fault(&good[..good.len() - "---\n".len()]), Fault::Unclosed);
    assert_eq!(fault(&good[..good.len() - 1]), Fault::Unclosed);
    // The reference's own words.
    assert_eq!(
        Fault::NoFrontmatter.to_string(),
        "page does not start with frontmatter"
    );
    assert_eq!(Fault::Unclosed.to_string(), "frontmatter is not closed");
}

#[test]
fn a_frontmatter_line_that_is_not_one() {
    let good = five_lines("ada");
    for (line, expected) in [
        ("\n", Fault::BadLine),
        ("\tcolour: green\n", Fault::BadLine),
        ("# a comment\n", Fault::BadLine),
        ("Colour: green\n", Fault::BadLine),
        ("colour green\n", Fault::BadLine),
        ("colour:green\n", Fault::BadLine),
        ("name: bob\n", Fault::Twice("name".into())),
        (" - under\n", Fault::UnderField("name")),
    ] {
        let text = good.replace("name: ada\n", &format!("name: ada\n{line}"));
        assert_eq!(fault(&text), expected, "{line:?}");
    }
}

#[test]
fn a_value_that_needs_quotes() {
    for (name, line) in [
        ("it's: me", "name: 'it''s: me'"),
        ("true", "name: 'true'"),
        ("7 of 9", "name: '7 of 9'"),
    ] {
        let cell = MemoryCell::make(MemoryHome::new(), name, secret(1)).unwrap();
        let text = cell.description().to_text();
        assert!(text.lines().any(|l| l == line), "{text}");
        let read = Description::from_text(text.as_bytes()).unwrap();
        assert_eq!(read.name(), name);
        assert_eq!(read, cell.description());
    }
}

#[test]
fn an_identity_that_starts_with_a_digit() {
    // Find a seed whose identity starts with a digit.
    let seed = (0u8..=255)
        .find(|seed| {
            id(*seed)
                .to_text()
                .starts_with(|c: char| c.is_ascii_digit())
        })
        .unwrap();
    let cell = MemoryCell::make(MemoryHome::new(), "ada", secret(seed)).unwrap();
    let text = cell.description().to_text();
    let quoted = format!("identity: '{}'", id(seed));
    assert!(text.lines().any(|l| l == quoted), "{text}");
    let read = Description::from_text(text.as_bytes()).unwrap();
    assert_eq!(read.identity(), id(seed));
}

#[test]
fn a_plain_value_that_should_have_been_quoted() {
    for plain in ["true", "7 of 9", "a: b", "False", "NULL"] {
        assert_eq!(
            fault(&five_lines("ada").replace("ada", plain)),
            Fault::Unquoted,
            "{plain}"
        );
    }
    assert_eq!(
        fault(&five_lines("ada").replace("ada", "'open")),
        Fault::BadQuote
    );
    assert_eq!(
        fault(&five_lines("ada").replace("ada", "'it's'")),
        Fault::BadQuote
    );
}

#[test]
fn the_same_bytes_come_back() {
    let text = format!(
        "---\ncell: 1\nidentity: {IDENTITY}\nname: ada\ncolour: green\nports:\n- name: greet\n  kind: in\n  type: text/plain\n---\nI keep the door.\n"
    );
    let read = Description::from_text(text.as_bytes()).unwrap();
    assert_eq!(read.to_text(), text);
    assert_eq!(read.field("colour").unwrap().value, "green");
    assert_eq!(
        read.field("ports").unwrap().under,
        "- name: greet\n  kind: in\n  type: text/plain\n"
    );
    assert_eq!(read.body(), "I keep the door.\n");
}

#[test]
fn two_descriptions_that_differ_in_a_kept_field() {
    let with = |colour: &str| {
        Description::from_text(
            format!("---\ncell: 1\nidentity: {IDENTITY}\nname: ada\ncolour: {colour}\n---\n")
                .as_bytes(),
        )
        .unwrap()
    };
    let (green, blue) = (with("green"), with("blue"));
    assert_eq!(
        (green.identity(), green.name()),
        (blue.identity(), blue.name())
    );
    assert_ne!(green, blue);
}

#[test]
fn a_name_that_is_not_one() {
    for name in [
        String::new(),
        "x".repeat(65),
        "line\nfeed".into(),
        " starts".into(),
        "ends ".into(),
    ] {
        let home = MemoryHome::new();
        let err = MemoryCell::make(home.clone(), &name, secret(1)).unwrap_err();
        assert!(matches!(err, Error::BadName { .. }), "{name:?}: {err:?}");
        assert!(err.to_string().contains("1 to 64 characters"));
        assert!(!home.holds_any().unwrap(), "{name:?} wrote to the home");
    }
    // The edges that are names.
    for name in ["x".repeat(64), "a b".into(), "ada lovelace".into()] {
        MemoryCell::make(MemoryHome::new(), &name, secret(1)).unwrap();
    }
}

#[test]
fn two_cells_with_one_name() {
    let a = MemoryCell::make(MemoryHome::new(), "ada", secret(1)).unwrap();
    let b = MemoryCell::make(MemoryHome::new(), "ada", secret(2)).unwrap();
    assert_eq!(a.name(), b.name());
    assert_ne!(a.identity(), b.identity());
    assert_ne!(a.description(), b.description());
    let bare = |cell: &MemoryCell| {
        cell.description()
            .to_text()
            .lines()
            .filter(|line| !line.starts_with("identity: "))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(bare(&a), bare(&b));
}

const ENTRIES: &str = "- name: greet\n  kind: in\n  type: text/plain\n- name: clock\n  kind: slot\n  type: conky/instant/1\n  default: none\n";

#[test]
fn a_key_is_added_as_the_last_line_of_its_entry() {
    let set = frontmatter::set_key(ENTRIES, 1, "plug", Some("3d4017/tick")).unwrap();
    assert_eq!(
        set,
        ENTRIES.replace(
            "  default: none\n",
            "  default: none\n  plug: '3d4017/tick'\n"
        )
    );
}

#[test]
fn a_key_is_replaced_where_it_stands() {
    let first = frontmatter::set_key(ENTRIES, 1, "kind", Some("out")).unwrap();
    assert_eq!(first, ENTRIES.replace("  kind: slot\n", "  kind: out\n"));
    let head = frontmatter::set_key(ENTRIES, 0, "name", Some("hello")).unwrap();
    assert_eq!(head, ENTRIES.replace("- name: greet\n", "- name: hello\n"));
}

#[test]
fn a_key_is_removed_and_the_rest_kept() {
    let removed = frontmatter::set_key(ENTRIES, 1, "default", None).unwrap();
    assert_eq!(removed, ENTRIES.replace("  default: none\n", ""));
    let first = frontmatter::set_key(ENTRIES, 0, "name", None).unwrap();
    assert!(first.starts_with("- kind: in\n  type: text/plain\n- name: clock\n"));
    // A key the entry does not hold is left alone.
    assert_eq!(
        frontmatter::set_key(ENTRIES, 0, "plug", None).unwrap(),
        ENTRIES
    );
}

#[test]
fn a_value_is_written_by_the_rule_for_a_value() {
    let set = frontmatter::set_key(ENTRIES, 1, "plug", Some("3d4017c3/tick")).unwrap();
    assert!(set.contains("  plug: '3d4017c3/tick'\n"));
    let set = frontmatter::set_key(ENTRIES, 1, "plug", Some("it's")).unwrap();
    assert!(set.contains("  plug: 'it''s'\n"));
}

#[test]
fn a_key_with_lines_under_it_is_replaced_whole() {
    let nested = "- name: a\n  note:\n    deep: 1\n  type: t\n";
    let set = frontmatter::set_key(nested, 0, "note", Some("flat")).unwrap();
    assert_eq!(set, "- name: a\n  note: flat\n  type: t\n");
    let gone = frontmatter::set_key(nested, 0, "note", None).unwrap();
    assert_eq!(gone, "- name: a\n  type: t\n");
}

#[test]
fn an_entry_that_does_not_exist() {
    for at in [2, 9] {
        assert_eq!(
            frontmatter::set_key(ENTRIES, at, "plug", Some("x")),
            Err(Fault::NoSuchEntry(at))
        );
    }
    assert_eq!(
        frontmatter::set_key("", 0, "plug", Some("x")),
        Err(Fault::NoSuchEntry(0))
    );
}

#[test]
fn a_description_with_one_field_replaced() {
    let held = Description::with(id(1), "ada", "colour: green\nsize: small\n", "Hello.\n").unwrap();
    let blue = held.with_field("colour", "colour: blue\n").unwrap();
    assert_eq!(
        blue.to_text(),
        held.to_text().replace("colour: green", "colour: blue")
    );
    // A field that is not there is added after the last one, and an empty replacement removes.
    let added = held.with_field("shape", "shape: round\n").unwrap();
    assert_eq!(
        added.to_text(),
        held.to_text()
            .replace("---\nHello", "shape: round\n---\nHello")
    );
    let removed = held.with_field("size", "").unwrap();
    assert_eq!(
        removed.to_text(),
        held.to_text().replace("size: small\n", "")
    );
    assert_eq!(held.with_field("shape", "").unwrap(), held);
    assert_eq!(blue.body(), "Hello.\n");
}

#[test]
fn a_field_that_cannot_replace() {
    let held = Description::new(id(1), "ada").unwrap();
    for (name, lines, expected) in [
        ("name", "name: bob\n", Fault::Reserved("name")),
        ("cell", "cell: 2\n", Fault::Reserved("cell")),
        ("identity", "identity: x\n", Fault::Reserved("identity")),
        ("a", "b: c\n", Fault::BadLine),
        ("a", "a: b\nc: d\n", Fault::BadLine),
        ("a", "a: b", Fault::BadLine),
        ("a", &format!("a: {}\n", "x".repeat(4096)), Fault::TooLong),
    ] {
        assert_eq!(
            held.with_field(name, lines).unwrap_err(),
            Error::BadFurther(expected),
            "{lines:?}"
        );
    }
}

const ADMITTED: &str = "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025";

#[test]
fn an_admit_field_in_a_description() {
    let cell = MemoryCell::make_with(
        MemoryHome::new(),
        "ada",
        hex(SECRET),
        &format!("admit: {ADMITTED}\n"),
        "",
    )
    .unwrap();
    assert_eq!(
        cell.description().to_text(),
        format!("---\ncell: 1\nidentity: {IDENTITY}\nname: ada\nadmit: {ADMITTED}\n---\n")
    );
    let read = Description::from_text(cell.description().to_text().as_bytes()).unwrap();
    assert_eq!(
        read.admitted(),
        [conky_link::Identity::from_text(ADMITTED).unwrap()]
    );
    // Two identities, the first starting with a digit, so that the value is written quoted.
    let two = format!("{IDENTITY} {ADMITTED}");
    let both = read
        .with_field(
            "admit",
            &format!("admit: {}\n", frontmatter::write_value(&two)),
        )
        .unwrap();
    assert_eq!(both.admitted().len(), 2);
    // No field admits nobody.
    assert!(
        Description::new(read.identity(), "ada")
            .unwrap()
            .admitted()
            .is_empty()
    );
}

#[test]
fn an_admit_field_that_is_not_one() {
    for value in [
        "ada".to_owned(),
        format!("{ADMITTED} "),
        format!("{ADMITTED}  {IDENTITY}"),
        format!("{ADMITTED} {ADMITTED}"),
        ADMITTED.to_uppercase(),
    ] {
        let text = format!(
            "---\ncell: 1\nidentity: {IDENTITY}\nname: ada\nadmit: {}\n---\n",
            frontmatter::write_value(&value)
        );
        assert_eq!(
            Description::from_text(text.as_bytes()).unwrap_err(),
            Error::BadDescription(Fault::BadAdmit),
            "{value:?}"
        );
        assert!(
            MemoryCell::make_with(
                MemoryHome::new(),
                "ada",
                hex(SECRET),
                &format!("admit: {}\n", frontmatter::write_value(&value)),
                ""
            )
            .is_err()
        );
    }
    let err = Description::from_text(
        format!("---\ncell: 1\nidentity: {IDENTITY}\nname: ada\nadmit: ada\n---\n").as_bytes(),
    )
    .unwrap_err();
    assert!(err.to_string().contains("separated by one space"), "{err}");
}
