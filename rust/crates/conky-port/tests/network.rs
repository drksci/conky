//! The suite against the network body on loopback, and the scenarios that need a second process.
//! The network body's tests skip with one line where loopback cannot be bound.
mod common;

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use common::*;
use conky_cell::{Cell, FolderHome};
use conky_link::{Address, Identity, Secret, Settings, network::NetworkEndpoint};
use conky_port::{Answerers, Board, ports_of};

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
    the_same_listing_on_the_memory_body,
    a_cell_that_declares_no_ports,
    a_listing_that_is_not_a_board,
    an_answerer_for_a_declared_input,
    an_answerer_for_a_port_the_board_does_not_declare,
    an_input_with_no_answerer,
    a_stream_is_opened_and_answered,
    a_bare_endpoint_opens_a_port,
    an_opener_that_does_not_wait,
    the_same_exchange_over_both_bodies,
    a_megabyte_through_a_port,
    labels_that_differ,
    bytes_that_are_not_the_type,
    a_port_the_cell_does_not_have,
    the_wrong_type,
    a_port_that_takes_nothing_in,
    the_board_comes_back_with_the_refusal,
    a_first_line_that_is_not_one,
    a_refusal_that_names_another_identity,
    an_answer_that_is_neither,
    a_label_that_is_not_a_port,
    bytes_behind_a_refused_first_line,
    each_answerer_gets_its_own_streams,
    an_opener_that_is_not_admitted,
    a_wall_port_is_answered_as_an_input_is,
    a_wall_port_with_no_answerer,
    from_a_wall_port_to_an_input,
    an_opener_the_port_does_not_admit,
    an_input_with_no_list,
    admitted_while_running,
    a_refusal_reported,
    from_an_output_to_an_input,
    from_a_slot_to_an_input,
    opening_from_a_port_that_is_not_an_output,
    an_output_of_another_type,
    opening_from_a_stopped_cell,
    two_streams_on_one_connection,
    an_endpoint_that_has_no_board,
    an_error_after_a_refusal,
    a_refusal_after_a_rewrite,
);

// The second process. The child half does nothing unless the parent started it with CONKY_PORT.

type Cells = Cell<NetworkEndpoint>;

/// What the parent tells the child: `make <seed> <name>` or `open <folder>`, then the identity to
/// admit, then optionally `<identity> <address>...` of a cell whose ports it is to list.
const TELL: &str = "CONKY_PORT";

/// Writes `admit` on every input of the child's cell, listing the identity it was told.
fn admit_ports_to(cell: &Cells, identity: Identity) {
    let board = Board::of(&cell.description()).unwrap();
    for port in board.of_kind(conky_port::Kind::In) {
        conky_port::admit(cell, port.name(), &[identity]).unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn port_child() {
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
            conky_port::make(
                conky_cell::MemoryHome::new(),
                name,
                secret(seed.parse().unwrap()),
                &board(),
                "",
            )
            .unwrap()
        }
        ("open", folder) => Cells::open(FolderHome::at(folder)).unwrap(),
        other => panic!("{other:?}"),
    };
    admit_ports_to(&cell, admit);
    let life = conky_port::start(
        &cell,
        Settings::new(),
        async |secret: &Secret, settings: Settings| Network.open(secret, settings).await,
        Answerers::new(),
    )
    .await
    .unwrap();
    let life = tokio::spawn(life);
    println!("PORT-READY {}", cell.identity());
    println!("PORT-ADDRESSES {}", addresses(&cell));
    println!(
        "PORT-BOARD {}",
        Board::of(&cell.description()).unwrap().listing().join("|")
    );
    if !ask_of.is_empty() {
        let words: Vec<&str> = ask_of.split(' ').collect();
        let identity = Identity::from_text(words[0]).unwrap();
        let at: Vec<Address> = words[1..].iter().map(|a| Address::from_text(*a)).collect();
        let told = cell.ask(dial(identity, &at), patience()).await.unwrap();
        println!(
            "PORT-ASKED {}",
            Board::of(&told).unwrap().listing().join("|")
        );
    }
    tokio::task::spawn_blocking(|| std::io::stdin().read_line(&mut String::new()))
        .await
        .unwrap()
        .unwrap();
    cell.stop().await;
    life.await.unwrap();
}

fn addresses(cell: &Cells) -> String {
    cell.addresses()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

struct Second {
    child: Child,
    lines: Option<BufReader<ChildStdout>>,
    stdin: Option<ChildStdin>,
}

impl Second {
    fn start(tell: String) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["port_child", "--exact", "--nocapture", "--test-threads=1"])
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

    /// The text after `prefix` on the first line of the child's output that holds it.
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

    async fn finish(mut self) -> bool {
        writeln!(self.stdin.take().unwrap()).unwrap();
        let mut child = self.child;
        tokio::task::spawn_blocking(move || child.wait().unwrap().success())
            .await
            .unwrap()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cell_lists_its_ports_to_another_cell() {
    if !loopback() {
        return;
    }
    let (ada, ada_life) = greeter(&Network, 1, &[2], &Log::default()).await;
    let ask_ada = format!("{} {}", ada.identity(), addresses(&ada));
    let mut bob = Second::start(format!("make 2 bob;{};{ask_ada}", ada.identity()));
    bob.said("PORT-READY ").await;
    let at: Vec<Address> = bob
        .said("PORT-ADDRESSES ")
        .await
        .split(' ')
        .map(Address::from_text)
        .collect();
    // Bob listed Ada's ports, and Ada lists Bob's.
    let expected = board().listing().join("|");
    assert_eq!(bob.said("PORT-ASKED ").await, expected);
    let told = ada.ask(dial(id(2), &at), patience()).await.unwrap();
    assert_eq!(Board::of(&told).unwrap(), board());
    assert!(bob.finish().await);
    ada.stop().await;
    ada_life.await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_board_comes_back_in_another_process() {
    if !loopback() {
        return;
    }
    let scratch = Scratch::new("board-another-process");
    conky_port::make::<NetworkEndpoint>(
        FolderHome::at(scratch.path()),
        "carol",
        secret(5),
        &board(),
        "",
    )
    .unwrap();
    let asker = plain(&Network, 7, Settings::new()).await;
    let mut carol = Second::start(format!("open {};{};", scratch.path().display(), id(7)));
    carol.said("PORT-READY ").await;
    let at: Vec<Address> = carol
        .said("PORT-ADDRESSES ")
        .await
        .split(' ')
        .map(Address::from_text)
        .collect();
    // The board the second process read from the opened cell's description, and the one an asker
    // is given, are the board the cell was made with.
    assert_eq!(carol.said("PORT-BOARD ").await, board().listing().join("|"));
    let told = ports_of(&asker, dial(id(5), &at), patience())
        .await
        .unwrap();
    assert_eq!(told, board());
    assert!(carol.finish().await);
}
