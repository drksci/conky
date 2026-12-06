//! The description, and the rule for a name.
mod common;

use common::*;
use conky_cell::{Cell, Description, Error, Fault, Home, LIMIT, MemoryHome};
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

#[test]
fn a_description_is_written_and_read_back() {
    let cell = MemoryCell::make(MemoryHome::new(), "ada", hex(SECRET)).unwrap();
    let text = cell.description().to_text();
    assert_eq!(text, format!("cell: 1\nidentity: {IDENTITY}\nname: ada\n"));
    assert_eq!(
        Description::from_text(text.as_bytes()).unwrap(),
        *cell.description()
    );
}

#[test]
fn a_field_from_a_later_layer() {
    let text = format!("cell: 1\nidentity: {IDENTITY}\nname: ada\ncolour: green\n");
    let read = Description::from_text(text.as_bytes()).unwrap();
    assert_eq!(read.identity().to_text(), IDENTITY);
    assert_eq!(read.name(), "ada");
    assert_eq!(
        read.to_text(),
        format!("cell: 1\nidentity: {IDENTITY}\nname: ada\n")
    );
}

#[test]
fn text_that_is_not_a_description() {
    let good = format!("cell: 1\nidentity: {IDENTITY}\nname: ada\n");
    let fault = |text: &str| match Description::from_text(text.as_bytes()) {
        Err(Error::BadDescription(fault)) => fault,
        other => panic!("{text:?} gave {other:?}"),
    };
    assert_eq!(
        Description::from_text(&vec![b'x'; LIMIT + 1]).unwrap_err(),
        Error::TooLong { limit: LIMIT }
    );
    assert_eq!(fault(&good.replace("cell: 1", "cell: 2")), Fault::FirstLine);
    assert_eq!(fault(&good.replace("cell: 1\n", "")), Fault::FirstLine);
    assert_eq!(fault("cell: 1\nname: ada\n"), Fault::Missing("identity"));
    assert_eq!(
        fault(&format!("cell: 1\nidentity: {IDENTITY}\n")),
        Fault::Missing("name")
    );
    assert_eq!(fault(&format!("{good}name: bob\n")), Fault::Twice("name"));
    assert_eq!(
        fault(&format!("{good}identity: {IDENTITY}\n")),
        Fault::Twice("identity")
    );
    assert_eq!(fault(&format!("{good}Colour: green\n")), Fault::BadLine);
    assert_eq!(fault(good.trim_end()), Fault::BadLine);
    assert_eq!(fault(&good.replace(IDENTITY, "nope")), Fault::Identity);
    assert_eq!(
        Description::from_text(&[0xff, 0xfe]).unwrap_err(),
        Error::BadDescription(Fault::NotText)
    );
    // The message says what a description is.
    let said = Error::BadDescription(Fault::FirstLine).to_string();
    assert!(said.contains("cell: 1") && said.contains("identity") && said.contains("name"));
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
    assert_eq!(
        a.description()
            .to_text()
            .replace(&a.identity().to_text(), "-"),
        b.description()
            .to_text()
            .replace(&b.identity().to_text(), "-"),
    );
}
