//! The suite against the memory body, and the scenarios only the memory body can hold.
mod common;

use std::time::Duration;

use common::*;
use conky_cell::{Cell, Error, LABEL, MemoryHome, ask};
use conky_link::{
    Connection, Endpoint, Error as LinkError, Secret, Settings, Stream, StreamWriter,
    memory::{MemoryEndpoint, Mesh},
};

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            common::$name(&Memory::new()).await;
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
    common::a_life_that_is_driven(&Memory::new()).await;
}

#[tokio::test]
async fn an_answer_that_is_cut_short() {
    let body = Memory::new();
    let liar = std::sync::Arc::new(plain(&body, 2, admitting(&[1]).accept_protocol(LABEL)).await);
    let task = {
        let liar = liar.clone();
        tokio::spawn(async move {
            let connection = liar.accept().await.unwrap();
            // Let ten bytes through and cut the link in the middle of the answer.
            connection.link().cut_after(10);
            let stream = connection.accept_stream().await.unwrap();
            let (_, mut writer) = stream.split();
            let _ = writer.write(&[b'c'; 100]).await;
        })
    };
    let asker = plain(&body, 1, Settings::new()).await;
    let err = ask(&asker, dial(liar.identity(), &liar.addresses()), patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::Link(LinkError::LinkLost));
    task.await.unwrap();
}

#[tokio::test]
async fn a_stalled_asker_and_a_second_one() {
    let body = Memory::new();
    let (cell, life) = running(&body, 1, "ada", &[2, 3]).await;
    // The first asker connects, opens its stream, and its link stalls.
    let first = plain(&body, 2, Settings::new()).await;
    let connection = first
        .dial(cell.identity(), &cell.addresses(), LABEL, DIAL)
        .await
        .unwrap();
    connection.link().stall();
    let mut stream = connection.open_stream().await.unwrap();
    stream.finish().await.unwrap();
    // The second asker is answered while the first is still stalled.
    let second = plain(&body, 3, Settings::new()).await;
    let told = ask(
        &second,
        dial(cell.identity(), &cell.addresses()),
        patience(),
    )
    .await
    .unwrap();
    assert_eq!(told, cell.description());
    connection.link().resume();
    cell.stop().await;
    life.await.unwrap();
}

#[tokio::test]
async fn the_thirty_third_connection_waits_for_a_place() {
    let body = Memory::new();
    let (cell, life) = running(&body, 1, "ada", &[2, 3]).await;
    let holder = plain(&body, 2, Settings::new()).await;
    let mut held = Vec::new();
    for _ in 0..32 {
        held.push(
            holder
                .dial(cell.identity(), &cell.addresses(), LABEL, DIAL)
                .await
                .unwrap(),
        );
    }
    // Let the life take all thirty-two.
    tokio::time::sleep(Duration::from_millis(50)).await;
    let waiting = plain(&body, 3, Settings::new()).await;
    let err = ask(
        &waiting,
        dial(cell.identity(), &cell.addresses()),
        impatience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, Error::Link(LinkError::TimedOut));
    // One of the thirty-two goes, and the next asker is answered.
    held.pop().unwrap().close().await;
    let told = ask(
        &waiting,
        dial(cell.identity(), &cell.addresses()),
        patience(),
    )
    .await
    .unwrap();
    assert_eq!(told, cell.description());
    cell.stop().await;
    life.await.unwrap();
}

#[tokio::test]
async fn an_opened_endpoint_must_be_the_cells() {
    let body = Memory::new();
    let cell = made::<Memory>(1, "ada");
    let err = cell
        .start(Settings::new(), async |_: &Secret, settings: Settings| {
            Ok(MemoryEndpoint::open(
                &body.0,
                &Secret::from_bytes(secret(9)),
                settings,
            ))
        })
        .await
        .unwrap_err();
    assert_eq!(
        err,
        Error::OpenedOtherSecret {
            cell: id(1),
            endpoint: id(9)
        }
    );
    // The cell is stopped, and can be started rightly.
    assert!(!cell.is_running());
    let life = started(&body, &cell, &[]).await;
    drop(life);
}

#[tokio::test]
async fn a_failed_open_leaves_the_cell_stopped() {
    let cell = made::<Memory>(1, "ada");
    let err = cell
        .start(Settings::new(), async |_: &Secret, _: Settings| {
            Err::<MemoryEndpoint, _>(LinkError::Closed)
        })
        .await
        .unwrap_err();
    assert_eq!(err, Error::Link(LinkError::Closed));
    assert!(!cell.is_running());
}

// A key is never sent over a link, and a cell and its home are printed.

fn found_in(haystack: &[u8], seed: u8) -> bool {
    let bytes = secret(seed);
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let text = String::from_utf8_lossy(haystack);
    haystack.windows(32).any(|w| w == bytes)
        || text.contains(&hex)
        || text.contains(&format!("{bytes:?}"))
}

#[tokio::test]
async fn a_key_is_never_sent_over_a_link() {
    let tape = Tape::default();
    let mesh = Mesh::new();
    let body = Watched(mesh, tape.clone());
    let (a, a_life) = running(&body, 0x31, "ada", &[0x32]).await;
    let (b, b_life) = running(&body, 0x32, "bob", &[0x31]).await;
    a.ask(dial(b.identity(), &b.addresses()), patience())
        .await
        .unwrap();
    b.ask(dial(a.identity(), &a.addresses()), patience())
        .await
        .unwrap();
    let written = tape.written();
    // The control: what was recorded is not nothing, and holds the descriptions.
    assert!(String::from_utf8_lossy(&written).contains(&a.identity().to_text()));
    assert!(String::from_utf8_lossy(&written).contains(&b.identity().to_text()));
    assert!(!found_in(&written, 0x31), "the first secret was sent");
    assert!(!found_in(&written, 0x32), "the second secret was sent");
    a.stop().await;
    b.stop().await;
    a_life.await.unwrap();
    b_life.await.unwrap();
}

/// The memory body, watched by a tape: every endpoint it opens is a recording one.
struct Watched(Mesh, Tape);

impl Body for Watched {
    type E = Recording<MemoryEndpoint>;
    async fn open(&self, secret: &Secret, settings: Settings) -> conky_link::Result<Self::E> {
        Ok(Recording {
            inner: MemoryEndpoint::open(&self.0, secret, settings),
            tape: self.1.clone(),
        })
    }
}

#[tokio::test]
async fn a_cell_and_its_home_are_printed() {
    let home = MemoryHome::new();
    let cell = Cell::<MemoryEndpoint>::make(home.clone(), "ada", secret(0x41)).unwrap();
    let body = Memory::new();
    let mut shown = Vec::new();
    let mut show = |cell: &Cell<MemoryEndpoint>, home: &MemoryHome| {
        for text in [
            format!("{cell}"),
            format!("{cell:?}"),
            format!("{cell:#?}"),
            format!("{home:?}"),
            format!("{home:#?}"),
        ] {
            assert!(!found_in(text.as_bytes(), 0x41), "{text}");
            shown.push(text);
        }
    };
    show(&cell, &home);
    let life = started(&body, &cell, &[]).await;
    show(&cell, &home);
    let identity = cell.identity().to_text();
    assert!(
        shown
            .iter()
            .any(|t| t.contains(&identity) && t.contains("ada"))
    );
    assert!(shown.iter().any(|t| t.contains("running: true")));
    drop(life);
    cell.stop().await;
    // Every error the suite can produce is free of the secret as well.
    let errors = [
        Cell::<MemoryEndpoint>::make(home.clone(), "bob", secret(0x41)).unwrap_err(),
        Cell::<MemoryEndpoint>::make(MemoryHome::new(), "", secret(0x41)).unwrap_err(),
        Cell::<MemoryEndpoint>::open(MemoryHome::new()).unwrap_err(),
        cell.ask(dial(id(2), &[]), patience()).await.unwrap_err(),
    ];
    for err in errors {
        for text in [err.to_string(), format!("{err:?}")] {
            assert!(!found_in(text.as_bytes(), 0x41), "{text}");
        }
    }
}

#[tokio::test]
async fn nothing_but_the_label_is_answered() {
    // A connection for another label that the caller let the endpoint accept is closed, and the
    // cell's own label still answers.
    let body = Memory::new();
    let cell = made::<Memory>(1, "ada");
    admit_seeds(&*cell, &[2]);
    let life = cell
        .start(
            Settings::new().accept_protocol("conky/other/0"),
            async |secret: &Secret, settings: Settings| body.open(secret, settings).await,
        )
        .await
        .unwrap();
    let life = tokio::spawn(life);
    let asker = plain(&body, 2, Settings::new()).await;
    let other = asker
        .dial(cell.identity(), &cell.addresses(), "conky/other/0", DIAL)
        .await
        .unwrap();
    let mut stream = other.open_stream().await.unwrap();
    stream.finish().await.unwrap();
    let told = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told, cell.description());
    cell.stop().await;
    life.await.unwrap();
}
