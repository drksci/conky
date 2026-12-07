//! Documents and rewrites: what needs no link.
use conky_cell::{Cell, Description, MemoryHome};
use conky_link::{Identity, Secret, memory::MemoryEndpoint};
use conky_plug::plug;
use conky_port::{Board, Kind, Port, admit, make};
use conky_wall::{Error, Wall, hold, let_go};

const HALL_SECRET: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
const HELD: &str = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";
const OUTSIDE: &str = "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025";

fn hex(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

fn identity(text: &str) -> Identity {
    Identity::from_text(text).unwrap()
}

/// `hall`, made with the secret of the spec and one wall port `door`.
fn hall() -> Cell<MemoryEndpoint> {
    let board = Board::new([Port::new("door", Kind::Wall, "text/plain").unwrap()]).unwrap();
    make(MemoryHome::new(), "hall", hex(HALL_SECRET), &board, "").unwrap()
}

fn plugged(text: &str) -> conky_plug::Plug {
    conky_plug::Plug::from_text(text).unwrap()
}

/// A description with the field `holds` replaced by these lines.
fn with_holds(cell: &Cell<MemoryEndpoint>, lines: &str) -> Description {
    cell.description().with_field("holds", lines).unwrap()
}

#[test]
fn a_holder_in_its_description() {
    let cell = hall();
    assert_eq!(
        cell.identity(),
        Secret::from_bytes(hex(HALL_SECRET)).identity()
    );
    hold(&cell, identity(HELD)).unwrap();
    plug(&cell, "door", &plugged(&format!("{HELD}/take"))).unwrap();
    admit(&cell, "door", &[identity(OUTSIDE)]).unwrap();
    let lines = [
        "---",
        "cell: 1",
        "identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        "name: hall",
        "ports:",
        "- name: door",
        "  kind: wall",
        "  type: text/plain",
        "  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'",
        "  admit: fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025",
        "holds:",
        "- identity: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c'",
        "---",
    ];
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    assert_eq!(cell.description().to_text(), text);
    // And it reads back: the cell held, the socket with its plug.
    let wall = Wall::of(&cell.description()).unwrap();
    assert_eq!(wall.holds(), [identity(HELD)]);
    let [door] = wall.ports() else {
        panic!("{:?}", wall.ports());
    };
    assert_eq!(door.port().name(), "door");
    assert_eq!(door.short_name(), "wall0");
    assert_eq!(door.plug(), Some(&plugged(&format!("{HELD}/take"))));
    assert_eq!(door.default(), conky_plug::SlotDefault::None);
}

#[test]
fn a_holds_field_that_is_not_one() {
    let cell = hall();
    let own = cell.identity().to_text();
    let other = format!("'{HELD}'");
    let wrong = [
        ("a single value", "holds: abc\n".to_owned()),
        (
            "an entry with no identity",
            "holds:\n- name: x\n".to_owned(),
        ),
        (
            "an identity that is not one",
            "holds:\n- identity: abc\n".to_owned(),
        ),
        (
            "one identity twice",
            format!("holds:\n- identity: {other}\n- identity: {other}\n"),
        ),
        (
            "the cell's own identity",
            format!("holds:\n- identity: '{own}'\n"),
        ),
    ];
    let mut said = Vec::new();
    for (what, lines) in wrong {
        let description = with_holds(&cell, &lines);
        let err = Wall::of(&description).unwrap_err();
        let Error::BadHolds { .. } = &err else {
            panic!("{what}: {err:?}");
        };
        let line = err.to_string();
        assert!(!line.contains('\n'), "{what}: {line}");
        assert!(
            line.contains(
                "`holds` is a list of entries, each with the identity of another cell, once"
            ),
            "{what}: {line}"
        );
        said.push(line);
    }
    // Each says which of these was wrong.
    let mut distinct = said.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 5);
}

#[test]
fn a_key_from_a_later_layer_in_a_held_entry() {
    let cell = hall();
    let description = with_holds(
        &cell,
        &format!("holds:\n- identity: '{HELD}'\n  signers: some text\n"),
    );
    let wall = Wall::of(&description).unwrap();
    assert_eq!(wall.holds(), [identity(HELD)]);
}

#[test]
fn held_and_let_go() {
    let cell = hall();
    let before = cell.description().to_text();
    hold(&cell, identity(HELD)).unwrap();
    let after = cell.description().to_text();
    // One more field, as the last, and every byte before it kept.
    assert!(after.starts_with(&before[..before.len() - 4]));
    assert!(after.ends_with(&format!("holds:\n- identity: '{HELD}'\n---\n")));
    assert_eq!(
        Wall::of(&cell.description()).unwrap().holds(),
        [identity(HELD)]
    );
    let_go(&cell, identity(HELD)).unwrap();
    assert_eq!(cell.description().to_text(), before);
    assert!(Wall::of(&cell.description()).unwrap().holds().is_empty());
}

#[test]
fn held_and_let_go_among_others() {
    let cell = hall();
    let (a, b) = (identity(HELD), identity(OUTSIDE));
    hold(&cell, a).unwrap();
    hold(&cell, b).unwrap();
    assert_eq!(Wall::of(&cell.description()).unwrap().holds(), [a, b]);
    let with_both = cell.description().to_text();
    let_go(&cell, a).unwrap();
    assert_eq!(Wall::of(&cell.description()).unwrap().holds(), [b]);
    hold(&cell, a).unwrap();
    assert_eq!(Wall::of(&cell.description()).unwrap().holds(), [b, a]);
    let_go(&cell, b).unwrap();
    hold(&cell, b).unwrap();
    assert_eq!(cell.description().to_text().len(), with_both.len());
    // A cell that is not held cannot be let go.
    let err = let_go(&cell, Secret::from_bytes([7; 32]).identity()).unwrap_err();
    assert!(matches!(err, Error::NotHeld { .. }));
    assert!(
        err.to_string()
            .contains("let go of a cell the field `holds` lists")
    );
}

#[test]
fn holding_what_is_not_a_cell_to_hold() {
    let cell = hall();
    hold(&cell, identity(HELD)).unwrap();
    let before = cell.description().to_text();
    let own = cell.identity();
    let err = hold(&cell, own).unwrap_err();
    assert_eq!(err, Error::HoldSelf { identity: own });
    assert!(!err.to_string().contains('\n') && err.to_string().contains("hold another cell"));
    let err = hold(&cell, identity(HELD)).unwrap_err();
    assert_eq!(
        err,
        Error::AlreadyHeld {
            identity: identity(HELD)
        }
    );
    assert!(err.to_string().contains("let this one go first"));
    // Nothing was rewritten.
    assert_eq!(cell.description().to_text(), before);
}
