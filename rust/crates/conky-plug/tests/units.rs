//! A plug, and the plugs of a description: what is read from the written form and from the
//! document, and what is refused.
mod common;

use common::*;
use conky_cell::{Description, Error as CellError, Fault};
use conky_link::Identity;
use conky_plug::{Error, Misplaced, Plug, Plugs, SlotDefault};
use conky_port::{Board, Kind};

const TICK: &str = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";

fn tick() -> Identity {
    Identity::from_text(TICK).unwrap()
}

#[test]
fn a_plug_is_made() {
    let plug = Plug::new(tick(), "tick").unwrap();
    assert_eq!((plug.identity(), plug.port()), (tick(), "tick"));
    assert_eq!(plug.to_text(), format!("{TICK}/tick"));
    assert_eq!(plug.to_string(), format!("{TICK}/tick"));
}

#[test]
fn a_plug_read_from_its_written_form() {
    let read = Plug::from_text(&format!("{TICK}/tick")).unwrap();
    assert_eq!(read, Plug::new(tick(), "tick").unwrap());
}

#[test]
fn text_that_is_not_a_plug() {
    let short = &TICK[..63];
    let capital = TICK.replace('d', "D");
    for (text, part) in [
        (String::new(), "no `/`"),
        (format!("{short}/tick"), "the identity is wrong"),
        (format!("{capital}/tick"), "the identity is wrong"),
        (format!("{TICK}tick"), "no `/`"),
        (format!("{TICK}/Tick"), "the port is wrong"),
        (format!("{TICK}/"), "the port is wrong"),
    ] {
        let err = Plug::from_text(&text).unwrap_err();
        let Error::BadPlug { why } = &err else {
            panic!("{text:?} gave {err:?}");
        };
        assert!(why.contains(part), "{text:?}: {why}");
        let said = err.to_string();
        assert!(
            said.contains(
                "an identity of 64 lowercase hexadecimal characters, `/`, and a port's name"
            ),
            "{said}"
        );
    }
}

/// A description whose `ports` field is written by hand.
fn described(entries: &str) -> Description {
    Description::with(id(1), "ada", &format!("ports:\n{entries}"), "").unwrap()
}

fn entry(name: &str, kind: &str, type_label: &str, more: &[&str]) -> String {
    let mut text = format!("- name: {name}\n  kind: {kind}\n  type: {type_label}\n");
    for line in more {
        text.push_str(&format!("  {line}\n"));
    }
    text
}

#[test]
fn one_slot_plugged_and_one_empty() {
    let plugged = format!("plug: '{TICK}/tick'");
    let entries = [
        entry("greet", "in", "text/plain", &[]),
        entry("clock", "slot", "conky/instant/1", &[&plugged]),
        entry("store", "slot", "text/plain", &[]),
    ]
    .concat();
    let plugs = Plugs::of(&described(&entries)).unwrap();
    let [clock, store] = plugs.slots() else {
        panic!("{:?}", plugs.slots());
    };
    assert_eq!(
        (clock.short_name(), clock.port().name(), clock.default()),
        ("slot0", "clock", SlotDefault::None)
    );
    assert_eq!(clock.plug(), Some(&Plug::new(tick(), "tick").unwrap()));
    assert_eq!(
        (store.short_name(), store.port().name(), store.default()),
        ("slot1", "store", SlotDefault::None)
    );
    assert_eq!(store.plug(), None);
    assert_eq!(plugs.listing().len(), 2);
    assert!(plugs.listing()[0].starts_with("slot0 clock plugged to "));
    assert!(plugs.listing()[1].starts_with("slot1 store empty"));
}

#[test]
fn a_cell_with_no_slots() {
    let none = Description::new(id(1), "ada").unwrap();
    assert!(Plugs::of(&none).unwrap().slots().is_empty());
    let only_inputs = described(&entry("greet", "in", "text/plain", &[]));
    assert!(Plugs::of(&only_inputs).unwrap().slots().is_empty());
    assert!(Plugs::of(&only_inputs).unwrap().ports().is_empty());
}

#[test]
fn a_plug_written_where_it_does_not_belong() {
    let plug = format!("plug: '{TICK}/tick'");
    let entries = entry("greet", "in", "text/plain", &[&plug]);
    let err = Plugs::of(&described(&entries)).unwrap_err();
    assert_eq!(
        err,
        Error::Misplaced {
            port: "greet".into(),
            why: Misplaced::NotFacingOut(Kind::In)
        }
    );
    let said = err.to_string();
    assert!(
        said.contains("`greet`")
            && said
                .contains("only an output's, a slot's or a wall port's entry holds a plug, once")
    );
    assert!(said.contains("an identity, `/` and a port's name"));
    // An output's entry, a slot's entry and a wall port's entry hold one.
    for kind in ["out", "slot", "wall"] {
        assert!(Plugs::of(&described(&entry("p", kind, "x", &[&plug]))).is_ok());
    }
    // A value that is not a plug, on a slot's entry, an output's and a wall port's.
    for (kind, bad) in [
        ("slot", "plug: nothing"),
        ("out", "plug: nothing"),
        ("wall", "plug: nothing"),
        ("slot", &format!("plug: '{TICK}tick'")[..]),
        ("out", &format!("plug: '{TICK}tick'")[..]),
        ("wall", &format!("plug: '{TICK}tick'")[..]),
    ] {
        let err = Plugs::of(&described(&entry("clock", kind, "x", &[bad]))).unwrap_err();
        let Error::Misplaced {
            port,
            why: Misplaced::NotAPlug(inner),
        } = &err
        else {
            panic!("{err:?}");
        };
        assert_eq!(port, "clock");
        assert!(matches!(**inner, Error::BadPlug { .. }));
        assert!(err.to_string().contains("not a plug"));
    }
}

#[test]
fn a_plug_written_twice_is_not_a_description() {
    // A key twice in one entry is not YAML, so the cell layer refuses the document before the
    // plugs can be read from it: no description holds a slot with `plug` or `default` twice.
    for key in ["plug: a", "default: none"] {
        let twice = format!("ports:\n- name: clock\n  kind: slot\n  type: x\n  {key}\n  {key}\n");
        let err = Description::with(id(1), "ada", &twice, "").unwrap_err();
        assert!(
            matches!(err, CellError::BadFurther(Fault::NotYaml(_))),
            "{err:?}"
        );
    }
}

#[test]
fn the_board_does_not_see_the_plug() {
    let plug = format!("plug: '{TICK}/tick'");
    let entries = [
        entry("greet", "in", "text/plain", &[]),
        entry(
            "clock",
            "slot",
            "conky/instant/1",
            &[&plug, "default: none"],
        ),
    ]
    .concat();
    let plugged = Board::of(&described(&entries)).unwrap();
    let bare = Board::of(&described(
        &[
            entry("greet", "in", "text/plain", &[]),
            entry("clock", "slot", "conky/instant/1", &[]),
        ]
        .concat(),
    ))
    .unwrap();
    assert_eq!(plugged, bare);
    assert_eq!(plugged.listing(), bare.listing());
    // The same for an output's entry.
    let wired = format!("plug: '{TICK}/take'");
    let plugged = Board::of(&described(&entry(
        "news",
        "out",
        "text/plain",
        &[&wired, "default: none"],
    )))
    .unwrap();
    let bare = Board::of(&described(&entry("news", "out", "text/plain", &[]))).unwrap();
    assert_eq!(plugged, bare);
    // And for a wall port's entry.
    let plugged = Board::of(&described(&entry(
        "door",
        "wall",
        "text/plain",
        &[&wired, "default: none"],
    )))
    .unwrap();
    let bare = Board::of(&described(&entry("door", "wall", "text/plain", &[]))).unwrap();
    assert_eq!(plugged, bare);
}

#[test]
fn a_slot_with_no_default_written() {
    let plugs = Plugs::of(&described(&entry("clock", "slot", "x", &[]))).unwrap();
    let clock = plugs.get("clock").unwrap();
    assert_eq!((clock.plug(), clock.default()), (None, SlotDefault::None));
    assert_eq!(SlotDefault::None.as_str(), "none");
    let written = Plugs::of(&described(&entry("clock", "slot", "x", &["default: none"]))).unwrap();
    assert_eq!(written, plugs);
}

#[test]
fn a_default_that_is_not_one() {
    for kind in ["slot", "out", "wall"] {
        let err =
            Plugs::of(&described(&entry("clock", kind, "x", &["default: local"]))).unwrap_err();
        assert_eq!(
            err,
            Error::BadDefault {
                port: "clock".into(),
                given: "local".into()
            }
        );
        let said = err.to_string();
        assert!(
            said.contains("`clock`")
                && said
                    .contains("of an output, a slot or a wall port is written once and is `none`")
        );
    }
    // An `in` entry holds no default, even `none`.
    let err = Plugs::of(&described(&entry(
        "greet",
        "in",
        "text/plain",
        &["default: none"],
    )))
    .unwrap_err();
    assert_eq!(
        err,
        Error::BadDefault {
            port: "greet".into(),
            given: "none".into()
        }
    );
    assert!(err.to_string().contains("`greet`"));
}

#[test]
fn outputs_before_slots() {
    let plugged = format!("plug: '{TICK}/take'");
    let entries = [
        entry("clock", "slot", "conky/instant/1", &[]),
        entry("news", "out", "text/plain", &[&plugged]),
        entry("greet", "in", "text/plain", &[]),
    ]
    .concat();
    let plugs = Plugs::of(&described(&entries)).unwrap();
    let [news, clock] = plugs.ports() else {
        panic!("{:?}", plugs.ports());
    };
    assert_eq!(
        (news.short_name(), news.port().name(), news.default()),
        ("out0", "news", SlotDefault::None)
    );
    assert_eq!(news.plug(), Some(&Plug::new(tick(), "take").unwrap()));
    assert_eq!(
        (clock.short_name(), clock.port().name(), clock.default()),
        ("slot0", "clock", SlotDefault::None)
    );
    assert_eq!(clock.plug(), None);
    assert_eq!(
        (plugs.outputs(), plugs.slots()),
        (&[news.clone()][..], &[clock.clone()][..])
    );
    assert!(plugs.get("greet").is_none());
}

#[test]
fn wall_ports_after_slots() {
    let plugged = format!("plug: '{TICK}/take'");
    let entries = [
        entry("door", "wall", "text/plain", &[&plugged]),
        entry("clock", "slot", "conky/instant/1", &[]),
        entry("news", "out", "text/plain", &[]),
    ]
    .concat();
    let plugs = Plugs::of(&described(&entries)).unwrap();
    let shorts: Vec<(&str, &str)> = plugs
        .ports()
        .iter()
        .map(|slot| (slot.short_name(), slot.port().name()))
        .collect();
    assert_eq!(
        shorts,
        [("out0", "news"), ("slot0", "clock"), ("wall0", "door")]
    );
    let [news, clock, door] = plugs.ports() else {
        panic!("{:?}", plugs.ports());
    };
    assert_eq!((news.plug(), clock.plug()), (None, None));
    assert_eq!(door.plug(), Some(&Plug::new(tick(), "take").unwrap()));
    assert!(
        plugs
            .ports()
            .iter()
            .all(|s| s.default() == SlotDefault::None)
    );
    assert_eq!(plugs.wall_ports(), &[door.clone()][..]);
    assert_eq!(plugs.slots(), &[clock.clone()][..]);
    assert_eq!(plugs.outputs(), &[news.clone()][..]);
}
