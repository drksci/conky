//! The suite against the network body on loopback, and the scenarios that need a second process.
//! The network body's tests skip with one line where loopback cannot be bound.
mod common;

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use common::*;
use conky_cell::{Cell, Description, FolderHome, MemoryHome, ask};
use conky_link::{Address, Identity, Secret, Settings, network::NetworkEndpoint};

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            if loopback() {
                common::$name(&Network).await;
            }
        }
    )*};
}

suite!(
    the_link_carries_the_question,
    where_it_runs_is_not_in_what_it_is,
    stopped_and_started_again,
    a_stopped_cell_answers_nobody,
    started_twice,
    stopped_twice,
    a_life_that_is_driven,
    a_life_that_nobody_drives,
    the_same_exchange_on_the_memory_body,
    asking_from_a_cell_that_is_not_running,
    an_endpoint_that_is_not_a_cell,
    an_asker_that_is_not_admitted,
    nobody_is_admitted_by_default,
    admission_set_in_code,
    admitted_by_a_rewrite_while_running,
    a_description_that_names_another_identity,
    an_answer_that_is_too_long,
    a_description_of_the_limit_is_accepted,
    a_registered_label_is_answered,
    a_label_nobody_registered,
    a_label_that_cannot_be_registered,
    stopping_ends_what_a_label_holds,
    dialled_from_a_running_cell,
    dialled_from_a_stopped_cell,
    stopped_while_starting,
);

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_life_can_be_spawned_on_many_threads() {
    if loopback() {
        common::a_life_that_is_driven(&Network).await;
    }
}

// The second process. The child half does nothing unless the parent started it with CONKY_CELL.

type Cells = Cell<NetworkEndpoint>;

/// What the parent tells the child: `make <seed> <name>` or `open <folder>`, then the identity
/// to admit, then optionally `ask <identity> <expected name> <address>...`.
const TELL: &str = "CONKY_CELL";

fn parse_target(words: &[&str]) -> (Identity, Vec<Address>) {
    (
        Identity::from_text(words[0]).unwrap(),
        words[1..].iter().map(|a| Address::from_text(*a)).collect(),
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cell_child() {
    let Ok(tell) = std::env::var(TELL) else {
        return;
    };
    let mut parts = tell.split(';');
    let (how, admit, ask_of) = (
        parts.next().unwrap(),
        Identity::from_text(parts.next().unwrap()).unwrap(),
        parts.next().unwrap_or(""),
    );
    let cell = match how.split_once(' ').unwrap() {
        ("make", rest) => {
            let (seed, name) = rest.split_once(' ').unwrap();
            Cells::make(MemoryHome::new(), name, secret(seed.parse().unwrap())).unwrap()
        }
        ("open", folder) => Cells::open(FolderHome::at(folder)).unwrap(),
        other => panic!("{other:?}"),
    };
    admit_identities(&cell, &[admit]);
    let life = cell
        .start(
            Settings::new(),
            async |secret: &Secret, settings: Settings| Network.open(secret, settings).await,
        )
        .await
        .unwrap();
    let life = tokio::spawn(life);
    let addresses = addresses_text(&cell.addresses()).join(" ");
    println!("CELL-READY {} {}", cell.identity(), cell.name());
    println!("CELL-ADDRESSES {addresses}");
    if !ask_of.is_empty() {
        let words: Vec<&str> = ask_of.split(' ').collect();
        let (identity, addresses) = parse_target(&words[1..]);
        let told = cell
            .ask(dial(identity, &addresses), patience())
            .await
            .unwrap();
        assert_eq!((told.identity(), told.name()), (identity, words[0]));
        println!("CELL-ASKED {}", told.name());
    }
    // Stay until the parent has asked, so that a close is not mistaken for a loss.
    tokio::task::spawn_blocking(|| std::io::stdin().read_line(&mut String::new()))
        .await
        .unwrap()
        .unwrap();
    cell.stop().await;
    life.await.unwrap();
}

struct Child2 {
    child: Child,
    lines: Option<BufReader<ChildStdout>>,
    stdin: Option<ChildStdin>,
}

impl Child2 {
    fn start(tell: String) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["cell_child", "--exact", "--nocapture", "--test-threads=1"])
            .env(TELL, tell)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Self {
            lines: Some(BufReader::new(child.stdout.take().unwrap())),
            stdin: child.stdin.take(),
            child,
        }
    }

    /// The text after `prefix` on the first line of the child's output that starts with it.
    async fn said(&mut self, prefix: &'static str) -> String {
        let mut lines = self.lines.take().unwrap();
        let (lines, found) = tokio::task::spawn_blocking(move || {
            let mut line = String::new();
            loop {
                line.clear();
                assert!(
                    lines.read_line(&mut line).unwrap() > 0,
                    "the child ended before {prefix}"
                );
                // The harness may have begun the line with its own words.
                if let Some(at) = line.find(prefix) {
                    return (lines, line[at + prefix.len()..].trim_end().to_owned());
                }
            }
        })
        .await
        .unwrap();
        self.lines = Some(lines);
        found
    }

    /// Lets the child go and says whether it ended well.
    async fn finish(mut self) -> bool {
        writeln!(self.stdin.take().unwrap()).unwrap();
        let mut child = self.child;
        tokio::task::spawn_blocking(move || child.wait().unwrap().success())
            .await
            .unwrap()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_cells_in_two_processes() {
    if !loopback() {
        return;
    }
    let (ada, ada_life) = running(&Network, 1, "ada", &[2]).await;
    let ask_ada = format!(
        "ada {} {}",
        ada.identity(),
        addresses_text(&ada.addresses()).join(" ")
    );
    let mut bob = Child2::start(format!("make 2 bob;{};{ask_ada}", ada.identity()));
    let ready = bob.said("CELL-READY ").await;
    assert_eq!(ready, format!("{} bob", id(2)));
    let addresses = bob.said("CELL-ADDRESSES ").await;
    // Bob asked Ada, and Ada asks Bob.
    bob.said("CELL-ASKED ").await;
    let addresses: Vec<Address> = addresses.split(' ').map(Address::from_text).collect();
    // Ada's own endpoint must be admitted by Bob: Bob admitted Ada's identity above.
    let told = ada.ask(dial(id(2), &addresses), patience()).await.unwrap();
    assert_eq!((told.identity(), told.name()), (id(2), "bob"));
    assert!(bob.finish().await);
    ada.stop().await;
    ada_life.await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn opened_and_started_again_in_another_process() {
    if !loopback() {
        return;
    }
    let scratch = Scratch::new("another-process");
    let made = Cells::make(FolderHome::at(scratch.path()), "carol", secret(5)).unwrap();
    let asker = plain(&Network, 7, Settings::new()).await;
    // The folder's description lists the asker, as the second process will find it.
    admit_identities(&made, &[id(7)]);
    let mut carol = Child2::start(format!("open {};{};", scratch.path().display(), id(7)));
    // The second process opened the same cell from the same folder.
    assert_eq!(
        carol.said("CELL-READY ").await,
        format!("{} carol", made.identity())
    );
    let addresses: Vec<Address> = carol
        .said("CELL-ADDRESSES ")
        .await
        .split(' ')
        .map(Address::from_text)
        .collect();
    // An asker that admitted and dialled the first identity reaches it and reads the description.
    let told = ask(&asker, dial(made.identity(), &addresses), patience())
        .await
        .unwrap();
    assert_eq!(told, made.description());
    assert_eq!(
        told,
        Description::new(id(5), "carol")
            .unwrap()
            .with_field("admit", &format!("admit: {}\n", id(7)))
            .unwrap()
    );
    assert!(carol.finish().await);
}
