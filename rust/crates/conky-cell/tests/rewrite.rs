//! A description is rewritten through its cell: what is refused, what is kept in the home, and
//! what a running cell gives after. The scenarios that need a running cell run on both bodies.
mod common;

use std::sync::{Arc, Barrier};

use common::*;
use conky_cell::{Cell, Description, Error, FolderHome, Home, MemoryHome, ask};
use conky_link::memory::MemoryEndpoint;

type MemoryCell = Cell<MemoryEndpoint>;

/// Sets one further field of the cell's description: the field line and the lines under it.
fn set<E: conky_link::Endpoint>(cell: &Cell<E>, name: &str, lines: &str) -> conky_cell::Result<()> {
    cell.rewrite(|now| Ok(now.with_field(name, lines)?.to_text()))
}

fn files(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

macro_rules! suite {
    ($($name:ident),* $(,)?) => {
        mod memory {
            use super::*;
            $(
                #[tokio::test]
                async fn $name() {
                    super::$name(&Memory::new()).await;
                }
            )*
        }
        mod network {
            use super::*;
            $(
                #[tokio::test]
                async fn $name() {
                    if loopback() {
                        super::$name(&Network).await;
                    }
                }
            )*
        }
    };
}

suite!(
    a_running_cell_gives_the_rewritten_description,
    rewritten_while_stopped,
);

async fn a_running_cell_gives_the_rewritten_description<B: Body>(body: &B) {
    let cell = Arc::new(
        Cell::<B::E>::make_with(MemoryHome::new(), "ada", secret(1), "colour: green\n", "")
            .unwrap(),
    );
    let life = started(body, &cell, &[2]).await;
    let life = tokio::spawn(life);
    let asker = plain(body, 2, conky_link::Settings::new()).await;
    let before = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    set(&cell, "colour", "colour: blue\n").unwrap();
    let after = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(before.field("colour").unwrap().value, "green");
    assert_eq!(after.field("colour").unwrap().value, "blue");
    assert_eq!(after, cell.description());
    assert!(cell.is_running());
    cell.stop().await;
    life.await.unwrap();
}

async fn rewritten_while_stopped<B: Body>(body: &B) {
    let cell = made::<B>(1, "ada");
    set(&cell, "colour", "colour: blue\n").unwrap();
    let life = tokio::spawn(started(body, &cell, &[2]).await);
    let asker = plain(body, 2, conky_link::Settings::new()).await;
    let told = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told.field("colour").unwrap().value, "blue");
    assert_eq!(told.identity(), cell.identity());
    cell.stop().await;
    life.await.unwrap();
}

#[test]
fn a_rewrite_that_is_refused() {
    let home = MemoryHome::new();
    let cell = MemoryCell::make(home.clone(), "ada", secret(1)).unwrap();
    let held = cell.description();
    let text = held.to_text();
    let long = format!("{text}{}\n", "x".repeat(4097));
    let cases = [
        (
            Description::new(id(9), "ada").unwrap().to_text(),
            "another identity",
        ),
        (
            Description::new(id(1), "bob").unwrap().to_text(),
            "another name",
        ),
        (text.replace("cell: 1", "cell: 2"), "`cell: 1`"),
        (
            text.replace("name: ada\n", "name: ada\nnot a field\n"),
            "a line of the frontmatter",
        ),
        (long, "longer than 4096 bytes"),
    ];
    for (new, said) in cases {
        let err = cell.rewrite(|_| Ok(new.clone())).unwrap_err();
        assert!(
            matches!(&err, Error::BadRewrite { why } if why.contains(said)),
            "{err:?}"
        );
        assert!(
            err.to_string().contains("identity and its name")
                || err.to_string().contains("the cell's identity")
        );
        assert_eq!(cell.description(), held);
        assert_eq!(home.give().unwrap().1, held);
    }
    // What the change itself refuses is given back as it is, and nothing is kept.
    let err = set(&cell, "name", "name: bob\n").unwrap_err();
    assert!(matches!(err, Error::BadFurther(_)), "{err:?}");
    assert_eq!(home.give().unwrap().1, held);
}

#[test]
fn rewritten_and_opened_again() {
    // The second process is this test binary again, started to open the home and say what it read.
    if let Ok(folder) = std::env::var("CONKY_CELL_REWRITE") {
        let cell = MemoryCell::open(FolderHome::at(folder)).unwrap();
        println!(
            "REWRITE-TEXT {} {} {}",
            cell.identity(),
            cell.name(),
            cell.description().to_text().escape_default()
        );
        return;
    }
    let scratch = Scratch::new("rewritten-opened-again");
    let made = MemoryCell::make_with(
        FolderHome::at(scratch.path()),
        "ada",
        secret(1),
        "colour: green\n",
        "",
    )
    .unwrap();
    set(&made, "colour", "colour: blue\n").unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "rewritten_and_opened_again",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("CONKY_CELL_REWRITE", scratch.path())
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    let line = said
        .lines()
        .find_map(|line| line.split_once("REWRITE-TEXT ").map(|(_, rest)| rest))
        .unwrap_or_else(|| panic!("the second process said nothing: {said}"));
    let (who, text) = line.split_once(" ada ").unwrap();
    assert_eq!(who, id(1).to_string());
    assert_eq!(
        text,
        made.description().to_text().escape_default().to_string()
    );
    assert!(text.contains("colour: blue"));
    assert_eq!(files(scratch.path()), ["description.md", "secret"]);
}

#[test]
fn rewritten_in_a_folder() {
    let scratch = Scratch::new("rewritten-in-a-folder");
    let cell = MemoryCell::make(FolderHome::at(scratch.path()), "ada", secret(1)).unwrap();
    let secret_before = std::fs::read(scratch.path().join("secret")).unwrap();
    set(&cell, "colour", "colour: blue\n").unwrap();
    assert_eq!(files(scratch.path()), ["description.md", "secret"]);
    assert_eq!(
        std::fs::read(scratch.path().join("secret")).unwrap(),
        secret_before
    );
    #[cfg(unix)]
    assert_eq!(
        std::os::unix::fs::PermissionsExt::mode(
            &std::fs::metadata(scratch.path().join("secret"))
                .unwrap()
                .permissions()
        ) & 0o777,
        0o600
    );
    let kept = std::fs::read_to_string(scratch.path().join("description.md")).unwrap();
    assert_eq!(kept, cell.description().to_text());
    assert!(kept.contains("colour: blue\n"));
}

#[test]
fn a_home_that_cannot_be_written() {
    let scratch = Scratch::new("rewrite-cannot-write");
    let cell = MemoryCell::make(FolderHome::at(scratch.path()), "ada", secret(1)).unwrap();
    let held = cell.description();
    let file_before = std::fs::read(scratch.path().join("description.md")).unwrap();
    // A folder where the new file is to go cannot be written to, whoever the process is.
    let in_the_way = scratch.path().join("description.md.new");
    std::fs::create_dir(&in_the_way).unwrap();
    let err = set(&cell, "colour", "colour: blue\n").unwrap_err();
    assert!(
        matches!(&err, Error::CannotRewrite { path } if path.ends_with("description.md.new")),
        "{err:?}"
    );
    let said = err.to_string();
    assert!(said.contains(&in_the_way.display().to_string()));
    assert!(said.contains("make the folder writable") && said.contains("memory home"));
    assert_eq!(cell.description(), held);
    assert_eq!(
        std::fs::read(scratch.path().join("description.md")).unwrap(),
        file_before
    );
}

#[test]
fn two_rewrites_at_once() {
    let scratch = Scratch::new("two-rewrites");
    let memory = MemoryHome::new();
    for (cell, kept) in [
        (
            MemoryCell::make(memory.clone(), "ada", secret(1)).unwrap(),
            Box::new(move || memory.give().unwrap().1) as Box<dyn Fn() -> Description>,
        ),
        {
            let cell = MemoryCell::make(FolderHome::at(scratch.path()), "bob", secret(2)).unwrap();
            let path = scratch.path().join("description.md");
            (
                cell,
                Box::new(move || Description::from_text(&std::fs::read(&path).unwrap()).unwrap()),
            )
        },
    ] {
        let barrier = Barrier::new(2);
        std::thread::scope(|s| {
            s.spawn(|| {
                barrier.wait();
                set(&cell, "colour", "colour: green\n").unwrap();
            });
            s.spawn(|| {
                barrier.wait();
                set(&cell, "size", "size: small\n").unwrap();
            });
        });
        for held in [cell.description(), kept()] {
            assert_eq!(held.field("colour").unwrap().value, "green");
            assert_eq!(held.field("size").unwrap().value, "small");
        }
    }
}
