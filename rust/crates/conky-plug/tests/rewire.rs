//! Plug, unplug and replug: what is rewritten, what is kept in the home, and what is refused.
mod common;

use std::sync::{Arc, Barrier};

use common::*;
use conky_cell::{Cell, FolderHome, Home, MemoryHome};
use conky_link::{Identity, memory::MemoryEndpoint};
use conky_plug::{Error, Plug, Plugs, plug, unplug};
use conky_port::{Board, Kind};

type MemoryCell = Cell<MemoryEndpoint>;

const SECRET: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
const TICK: &str = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";

fn hex(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

fn to(port: &str) -> Plug {
    Plug::new(Identity::from_text(TICK).unwrap(), port).unwrap()
}

fn two_ports() -> Board {
    board(&[
        ("greet", Kind::In, TEXT),
        ("clock", Kind::Slot, "conky/instant/1"),
    ])
}

fn three_ports() -> Board {
    board(&[
        ("greet", Kind::In, TEXT),
        ("news", Kind::Out, TEXT),
        ("clock", Kind::Slot, "conky/instant/1"),
    ])
}

fn four_ports() -> Board {
    board(&[
        ("greet", Kind::In, TEXT),
        ("news", Kind::Out, TEXT),
        ("clock", Kind::Slot, "conky/instant/1"),
        ("door", Kind::Wall, TEXT),
    ])
}

/// `ada` as the spec makes her, in a home the test keeps a handle to.
fn ada(home: impl Home, board: &Board) -> MemoryCell {
    conky_port::make(home, "ada", hex(SECRET), board, "").unwrap()
}

fn text(cell: &MemoryCell) -> String {
    cell.description().to_text()
}

#[test]
fn a_plugged_slot_in_the_description() {
    let cell = ada(MemoryHome::new(), &two_ports());
    plug(&cell, "clock", &to("tick")).unwrap();
    let lines = [
        "---",
        "cell: 1",
        "identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        "name: ada",
        "ports:",
        "- name: greet",
        "  kind: in",
        "  type: text/plain",
        "- name: clock",
        "  kind: slot",
        "  type: conky/instant/1",
        "  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/tick'",
        "---",
    ];
    assert_eq!(text(&cell), format!("{}\n", lines.join("\n")));
    // The board the port layer reads is the board the cell was made with.
    assert_eq!(Board::of(&cell.description()).unwrap(), two_ports());
}

#[test]
fn a_plugged_output_in_the_description() {
    let cell = ada(MemoryHome::new(), &board(&[("news", Kind::Out, TEXT)]));
    plug(&cell, "news", &to("take")).unwrap();
    let lines = [
        "---",
        "cell: 1",
        "identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        "name: ada",
        "ports:",
        "- name: news",
        "  kind: out",
        "  type: text/plain",
        "  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'",
        "---",
    ];
    assert_eq!(text(&cell), format!("{}\n", lines.join("\n")));
    assert_eq!(
        Board::of(&cell.description()).unwrap(),
        board(&[("news", Kind::Out, TEXT)])
    );
}

#[test]
fn a_plugged_wall_port_in_the_description() {
    let cell = ada(MemoryHome::new(), &board(&[("door", Kind::Wall, TEXT)]));
    plug(&cell, "door", &to("take")).unwrap();
    let lines = [
        "---",
        "cell: 1",
        "identity: d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        "name: ada",
        "ports:",
        "- name: door",
        "  kind: wall",
        "  type: text/plain",
        "  plug: '3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c/take'",
        "---",
    ];
    assert_eq!(text(&cell), format!("{}\n", lines.join("\n")));
    assert_eq!(
        Board::of(&cell.description()).unwrap(),
        board(&[("door", Kind::Wall, TEXT)])
    );
}

#[test]
fn a_wall_port_re_plugged() {
    let cell = ada(MemoryHome::new(), &four_ports());
    plug(&cell, "door", &to("take")).unwrap();
    let first = text(&cell);
    plug(&cell, "door", &to("other")).unwrap();
    assert_eq!(text(&cell), first.replace("/take'", "/other'"));
    assert_eq!(text(&cell).matches("plug:").count(), 1);
    let plugs = Plugs::of(&cell.description()).unwrap();
    assert_eq!(plugs.get("door").unwrap().plug(), Some(&to("other")));
    unplug(&cell, "door").unwrap();
    assert!(!text(&cell).contains("plug:"));
    assert_eq!(Board::of(&cell.description()).unwrap(), four_ports());
}

#[test]
fn an_output_re_plugged() {
    let cell = ada(MemoryHome::new(), &three_ports());
    plug(&cell, "news", &to("take")).unwrap();
    let first = text(&cell);
    plug(&cell, "news", &to("other")).unwrap();
    assert_eq!(text(&cell), first.replace("/take'", "/other'"));
    assert_eq!(text(&cell).matches("plug:").count(), 1);
    let plugs = Plugs::of(&cell.description()).unwrap();
    assert_eq!(plugs.get("news").unwrap().plug(), Some(&to("other")));
    unplug(&cell, "news").unwrap();
    assert!(!text(&cell).contains("plug:"));
    assert_eq!(Board::of(&cell.description()).unwrap(), three_ports());
}

#[test]
fn re_plugged() {
    let cell = ada(MemoryHome::new(), &two_ports());
    plug(&cell, "clock", &to("tick")).unwrap();
    let first = text(&cell);
    plug(&cell, "clock", &to("time")).unwrap();
    assert_eq!(text(&cell), first.replace("/tick'", "/time'"));
    assert_eq!(text(&cell).matches("plug:").count(), 1);
    let plugs = Plugs::of(&cell.description()).unwrap();
    assert_eq!(plugs.get("clock").unwrap().plug(), Some(&to("time")));
}

#[test]
fn unplugged() {
    let cell = ada(MemoryHome::new(), &two_ports());
    let before = text(&cell);
    plug(&cell, "clock", &to("tick")).unwrap();
    assert_ne!(text(&cell), before);
    unplug(&cell, "clock").unwrap();
    assert_eq!(text(&cell), before);
}

#[test]
fn unplugging_an_empty_slot() {
    let home = MemoryHome::new();
    let cell = ada(home.clone(), &two_ports());
    let before = text(&cell);
    unplug(&cell, "clock").unwrap();
    assert_eq!(text(&cell), before);
    assert_eq!(home.give().unwrap().1.to_text(), before);
    // Nothing was rewritten: a folder that cannot be written is not asked.
    let scratch = Scratch::new("unplug-empty");
    let folder = ada(FolderHome::at(scratch.path()), &two_ports());
    std::fs::create_dir(scratch.path().join("description.md.new")).unwrap();
    unplug(&folder, "clock").unwrap();
}

#[test]
fn a_port_that_is_not_a_slot() {
    let home = MemoryHome::new();
    let cell = ada(home.clone(), &four_ports());
    let before = text(&cell);
    for wrong in ["greet", "clok"] {
        for err in [
            plug(&cell, wrong, &to("tick")).unwrap_err(),
            unplug(&cell, wrong).unwrap_err(),
        ] {
            assert_eq!(
                err,
                Error::NotFacingOut {
                    port: wrong.into(),
                    ports: vec![
                        "out0 news".into(),
                        "slot0 clock".into(),
                        "wall0 door".into()
                    ]
                }
            );
            assert!(err.to_string().contains("a wall port"), "{err}");
        }
    }
    assert_eq!(text(&cell), before);
    assert_eq!(home.give().unwrap().1.to_text(), before);
}

#[test]
fn a_plug_that_does_not_fit() {
    let home = MemoryHome::new();
    let bare = ada(MemoryHome::new(), &two_ports());
    let room = 4096 - text(&bare).len();
    // Room for the body and ten bytes more: the plug line is about a hundred.
    let body = format!("{}\n", "x".repeat(room - 11));
    let cell: MemoryCell =
        conky_port::make(home.clone(), "ada", hex(SECRET), &two_ports(), &body).unwrap();
    let before = text(&cell);
    assert!(before.len() <= 4096 && before.len() > 4080);
    let err = plug(&cell, "clock", &to("tick")).unwrap_err();
    assert_eq!(err, Error::TooLong { limit: 4096 });
    let said = err.to_string();
    assert!(said.contains("4096") && said.contains("shorten the body or declare fewer ports"));
    assert_eq!(text(&cell), before);
    assert_eq!(home.give().unwrap().1.to_text(), before);
}

#[test]
fn the_board_after_a_replug() {
    let cell = ada(MemoryHome::new(), &two_ports());
    let body = cell.description().body().to_owned();
    for step in 0..3 {
        match step {
            0 => plug(&cell, "clock", &to("tick")).unwrap(),
            1 => plug(&cell, "clock", &to("time")).unwrap(),
            _ => unplug(&cell, "clock").unwrap(),
        }
        assert_eq!(Board::of(&cell.description()).unwrap(), two_ports());
        assert_eq!(cell.description().body(), body);
    }
}

#[test]
fn two_slots_plugged_at_once() {
    let home = MemoryHome::new();
    let board = board(&[
        ("clock", Kind::Slot, "conky/instant/1"),
        ("store", Kind::Slot, TEXT),
    ]);
    let cell = Arc::new(ada(home.clone(), &board));
    let barrier = Barrier::new(2);
    std::thread::scope(|s| {
        s.spawn(|| {
            barrier.wait();
            plug(&cell, "clock", &to("tick")).unwrap();
        });
        s.spawn(|| {
            barrier.wait();
            plug(&cell, "store", &to("put")).unwrap();
        });
    });
    for held in [cell.description(), home.give().unwrap().1] {
        let plugs = Plugs::of(&held).unwrap();
        assert_eq!(plugs.get("clock").unwrap().plug(), Some(&to("tick")));
        assert_eq!(plugs.get("store").unwrap().plug(), Some(&to("put")));
    }
}

#[test]
fn plugged_and_opened_again() {
    // The second process is this test binary again, started to open the home and say what it read.
    if let Ok(folder) = std::env::var("CONKY_PLUG_HOME") {
        let cell = MemoryCell::open(FolderHome::at(folder)).unwrap();
        let plugs = Plugs::of(&cell.description()).unwrap();
        println!("PLUG-LISTING {}", plugs.listing().join("|"));
        return;
    }
    let scratch = Scratch::new("plugged-opened-again");
    let cell = ada(FolderHome::at(scratch.path()), &two_ports());
    plug(&cell, "clock", &to("tick")).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "plugged_and_opened_again",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("CONKY_PLUG_HOME", scratch.path())
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    let listing = said
        .lines()
        .find_map(|line| line.split_once("PLUG-LISTING ").map(|(_, rest)| rest))
        .unwrap_or_else(|| panic!("the second process said nothing: {said}"));
    assert_eq!(
        listing,
        Plugs::of(&cell.description()).unwrap().listing().join("|")
    );
    assert!(listing.starts_with(&format!("slot0 clock plugged to {TICK}/tick")));
}
