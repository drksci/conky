//! The homes: what they keep, and what making and opening refuse.
mod common;

use common::*;
use conky_cell::{Cell, Error, Fault, FolderHome, Home, MemoryHome};
use conky_link::memory::MemoryEndpoint;

type MemoryCell = Cell<MemoryEndpoint>;

fn files(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn two_homes_side_by_side() {
    let scratch = (
        Scratch::new("side-by-side-1"),
        Scratch::new("side-by-side-2"),
    );
    let memory = (MemoryHome::new(), MemoryHome::new());
    let folders = (
        FolderHome::at(scratch.0.path()),
        FolderHome::at(scratch.1.path()),
    );
    MemoryCell::make(memory.0.clone(), "m1", secret(1)).unwrap();
    MemoryCell::make(memory.1.clone(), "m2", secret(2)).unwrap();
    MemoryCell::make(folders.0.clone(), "f1", secret(3)).unwrap();
    MemoryCell::make(folders.1.clone(), "f2", secret(4)).unwrap();
    let open = |home: &dyn Fn() -> MemoryCell| {
        let cell = home();
        (cell.name().to_owned(), cell.identity())
    };
    assert_eq!(
        open(&|| MemoryCell::open(memory.0.clone()).unwrap()),
        ("m1".into(), id(1))
    );
    assert_eq!(
        open(&|| MemoryCell::open(memory.1.clone()).unwrap()),
        ("m2".into(), id(2))
    );
    assert_eq!(
        open(&|| MemoryCell::open(folders.0.clone()).unwrap()),
        ("f1".into(), id(3))
    );
    // Removing one home leaves the other three as they were.
    drop(memory.0);
    drop(scratch.0);
    assert_eq!(
        open(&|| MemoryCell::open(memory.1.clone()).unwrap()),
        ("m2".into(), id(2))
    );
    assert_eq!(
        open(&|| MemoryCell::open(folders.1.clone()).unwrap()),
        ("f2".into(), id(4))
    );
}

#[cfg(unix)]
#[test]
fn made_in_a_folder() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new("made-in-a-folder");
    let cell = MemoryCell::make_fresh(FolderHome::at(scratch.path()), "ada").unwrap();
    assert_eq!(files(scratch.path()), ["description.md", "secret"]);
    let mode = std::fs::metadata(scratch.path().join("secret"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    let text = std::fs::read_to_string(scratch.path().join("description.md")).unwrap();
    assert!(text.contains(&cell.identity().to_text()) && text.contains("name: ada\n"));
    assert_eq!(text, cell.description().to_text());
    let secret = std::fs::read_to_string(scratch.path().join("secret")).unwrap();
    assert_eq!(secret.len(), 65);
    assert!(secret.ends_with('\n'));
    assert!(
        secret[..64]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    // The secret is the cell's: its identity is the one the description names.
    assert_eq!(
        MemoryCell::open(FolderHome::at(scratch.path()))
            .unwrap()
            .identity(),
        cell.identity()
    );
}

#[test]
fn made_with_a_fresh_secret_each_time() {
    let a = MemoryCell::make_fresh(MemoryHome::new(), "ada").unwrap();
    let b = MemoryCell::make_fresh(MemoryHome::new(), "ada").unwrap();
    assert_ne!(a.identity(), b.identity());
}

#[test]
fn opened_from_its_home() {
    let memory = MemoryHome::new();
    let made = MemoryCell::make(memory.clone(), "ada", secret(1)).unwrap();
    let opened = MemoryCell::open(memory).unwrap();
    assert_eq!(
        (opened.identity(), opened.name()),
        (made.identity(), made.name())
    );
    assert!(!opened.is_running());
    let scratch = Scratch::new("opened-in-one-process");
    let made = MemoryCell::make(FolderHome::at(scratch.path()), "bob", secret(2)).unwrap();
    let opened = MemoryCell::open(FolderHome::at(scratch.path())).unwrap();
    assert_eq!(opened.description(), made.description());
}

#[test]
fn a_home_that_already_holds_a_cell() {
    let memory = MemoryHome::new();
    MemoryCell::make(memory.clone(), "ada", secret(1)).unwrap();
    let scratch = Scratch::new("holds-a-cell");
    MemoryCell::make(FolderHome::at(scratch.path()), "ada", secret(1)).unwrap();
    let before: Vec<_> = ["secret", "description.md"]
        .map(|f| std::fs::read(scratch.path().join(f)).unwrap())
        .into();
    for result in [
        MemoryCell::make(memory.clone(), "bob", secret(2)),
        MemoryCell::make(FolderHome::at(scratch.path()), "bob", secret(2)),
    ] {
        let err = result.unwrap_err();
        assert!(matches!(err, Error::HomeHoldsCell { .. }), "{err:?}");
        assert!(err.to_string().contains("open the cell that is there"));
        assert!(err.to_string().contains("another home"));
    }
    assert_eq!(MemoryCell::open(memory).unwrap().identity(), id(1));
    let after: Vec<_> = ["secret", "description.md"]
        .map(|f| std::fs::read(scratch.path().join(f)).unwrap())
        .into();
    assert_eq!(before, after);
}

#[test]
fn a_home_that_holds_no_cell() {
    std::fs::create_dir_all(std::env::temp_dir()).unwrap();
    let scratch = Scratch::new("holds-no-cell");
    std::fs::create_dir_all(scratch.path()).unwrap();
    for err in [
        MemoryCell::open(MemoryHome::new()).unwrap_err(),
        MemoryCell::open(FolderHome::at(scratch.path())).unwrap_err(),
        MemoryCell::open(FolderHome::at(scratch.path().join("not-there"))).unwrap_err(),
    ] {
        assert!(matches!(err, Error::NoCell { .. }), "{err:?}");
        assert!(err.to_string().contains("make one"));
    }
}

#[test]
fn a_home_that_holds_part_of_a_cell() {
    let scratch = Scratch::new("holds-part");
    MemoryCell::make(FolderHome::at(scratch.path()), "ada", secret(1)).unwrap();
    std::fs::remove_file(scratch.path().join("description.md")).unwrap();
    let err = MemoryCell::open(FolderHome::at(scratch.path())).unwrap_err();
    assert!(
        matches!(
            &err,
            Error::PartOfCell {
                missing: "description.md",
                ..
            }
        ),
        "{err:?}"
    );
    assert!(err.to_string().contains("description.md"));
    // Part of a cell is not a home to make a cell in.
    let err = MemoryCell::make(FolderHome::at(scratch.path()), "bob", secret(2)).unwrap_err();
    assert!(matches!(err, Error::HomeHoldsCell { .. }), "{err:?}");

    let scratch = Scratch::new("holds-part-2");
    MemoryCell::make(FolderHome::at(scratch.path()), "ada", secret(1)).unwrap();
    std::fs::remove_file(scratch.path().join("secret")).unwrap();
    let err = MemoryCell::open(FolderHome::at(scratch.path())).unwrap_err();
    assert!(
        matches!(
            &err,
            Error::PartOfCell {
                missing: "secret",
                ..
            }
        ),
        "{err:?}"
    );
    assert!(err.to_string().contains("secret"));
}

#[test]
fn a_description_that_is_not_the_secrets() {
    let scratch = Scratch::new("not-the-secrets");
    MemoryCell::make(FolderHome::at(scratch.path()), "ada", secret(1)).unwrap();
    let other = Scratch::new("not-the-secrets-other");
    MemoryCell::make(FolderHome::at(other.path()), "ada", secret(2)).unwrap();
    std::fs::copy(
        other.path().join("description.md"),
        scratch.path().join("description.md"),
    )
    .unwrap();
    let err = MemoryCell::open(FolderHome::at(scratch.path())).unwrap_err();
    assert!(matches!(err, Error::NotTheSecrets { .. }), "{err:?}");
    assert!(err.to_string().contains("do not belong together"));
}

#[test]
fn a_secret_file_that_is_not_one() {
    let scratch = Scratch::new("bad-secret");
    MemoryCell::make(FolderHome::at(scratch.path()), "ada", secret(1)).unwrap();
    for bad in ["nope\n", "", &"A".repeat(64)] {
        std::fs::write(scratch.path().join("secret"), bad).unwrap();
        let err = MemoryCell::open(FolderHome::at(scratch.path())).unwrap_err();
        assert!(matches!(err, Error::BadSecretFile { .. }), "{err:?}");
        assert!(!err.to_string().contains("nope"));
    }
}

#[test]
fn a_folder_that_cannot_be_written() {
    // A folder under a file cannot be made, whoever the process is.
    let scratch = Scratch::new("cannot-write");
    std::fs::create_dir_all(scratch.path()).unwrap();
    let file = scratch.path().join("a-file");
    std::fs::write(&file, "x").unwrap();
    let home = FolderHome::at(file.join("home"));
    let err = MemoryCell::make(home.clone(), "ada", secret(1)).unwrap_err();
    assert!(matches!(&err, Error::CannotWrite { .. }), "{err:?}");
    let said = err.to_string();
    assert!(said.contains(&file.display().to_string()));
    assert!(said.contains("could not be written"));
    assert!(said.contains("name a folder that can be written") && said.contains("memory home"));
    assert!(!home.holds_any().unwrap_or(false));
}

#[test]
fn made_with_a_further_field_and_a_body() {
    let scratch = Scratch::new("further-and-body");
    let fields = "colour: green\nports:\n- name: greet\n  kind: in\n  type: text/plain\n";
    let made = MemoryCell::make_with(
        FolderHome::at(scratch.path()),
        "ada",
        secret(1),
        fields,
        "I keep the door.\n",
    )
    .unwrap();
    let opened = MemoryCell::open(FolderHome::at(scratch.path())).unwrap();
    assert_eq!(opened.description(), made.description());
    assert_eq!(opened.description().field("colour").unwrap().value, "green");
    assert_eq!(opened.description().body(), "I keep the door.\n");
    let memory = MemoryHome::new();
    let made = MemoryCell::make_with(memory.clone(), "ada", secret(1), fields, "").unwrap();
    assert_eq!(
        MemoryCell::open(memory).unwrap().description(),
        made.description()
    );
}

#[test]
fn a_further_field_that_is_not_one() {
    let long_body = format!("{}\n", "x".repeat(4096));
    for (fields, body, expected) in [
        ("name: bob\n", "", Fault::Reserved("name")),
        ("cell: 2\n", "", Fault::Reserved("cell")),
        ("identity: x\n", "", Fault::Reserved("identity")),
        ("a: b\na: c\n", "", Fault::Twice("a".into())),
        ("\ta: b\n", "", Fault::BadLine),
        ("a: b", "", Fault::BadLine),
        ("", "no line feed", Fault::BodyNotEnded),
        ("", long_body.as_str(), Fault::TooLong),
    ] {
        let home = MemoryHome::new();
        let err = MemoryCell::make_with(home.clone(), "ada", secret(1), fields, body).unwrap_err();
        assert_eq!(err, Error::BadFurther(expected), "{fields:?}");
        assert!(!home.holds_any().unwrap(), "{fields:?} wrote to the home");
    }
}
