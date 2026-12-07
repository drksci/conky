use std::sync::Arc;

use conky_cell::{Cell, Description, Error, LABEL, LIMIT, Labels, ask};
use conky_link::{
    Connection, Endpoint, Error as LinkError, Secret, Settings, Stream, StreamReader, StreamWriter,
};

use super::*;

/// A new reader of the label asked: an endpoint that is not a cell, or one that lies, which
/// accepts the cell's label and answers every stream with `bytes`.
pub async fn liar<B: Body>(
    body: &B,
    seed: u8,
    admit: &[u8],
    bytes: Vec<u8>,
) -> (Arc<B::E>, tokio::task::JoinHandle<()>) {
    let endpoint = Arc::new(plain(body, seed, admitting(admit).accept_protocol(LABEL)).await);
    let task = {
        let endpoint = endpoint.clone();
        tokio::spawn(async move {
            let Ok(connection) = endpoint.accept().await else {
                return;
            };
            while let Ok(stream) = connection.accept_stream().await {
                let (_, mut writer) = stream.split();
                if writer.write(&bytes).await.is_err() || writer.finish().await.is_err() {
                    break;
                }
            }
        })
    };
    (endpoint, task)
}

/// Task 2.2: the question works on the link alone, before any cell is built on it.
pub async fn the_link_carries_the_question<B: Body>(body: &B) {
    let listener = plain(body, 2, admitting(&[1]).accept_protocol(LABEL)).await;
    let asker = plain(body, 1, Settings::new()).await;
    let addresses = listener.addresses();
    let (dialled, accepted) = tokio::join!(
        asker.dial(listener.identity(), &addresses, LABEL, DIAL),
        listener.accept()
    );
    let (dialled, accepted) = (dialled.unwrap(), accepted.unwrap());
    let mut asking = dialled.open_stream().await.unwrap();
    asking.finish().await.unwrap();
    let answering = accepted.accept_stream().await.unwrap();
    let (_, mut writer) = answering.split();
    writer
        .write(b"---\ncell: 1\nidentity: x\nname: y\n---\n")
        .await
        .unwrap();
    writer.finish().await.unwrap();
    assert_eq!(
        asking.read_to_end().await.unwrap(),
        b"---\ncell: 1\nidentity: x\nname: y\n---\n"
    );
    dialled.close().await;
}

pub async fn where_it_runs_is_not_in_what_it_is<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[2]).await;
    let asker = plain(body, 2, Settings::new()).await;
    let stopped = cell.description();
    let told = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told, stopped);
    let text = told.to_text();
    // The delimiters, `cell`, `identity`, `name` and the `admit` line the test wrote.
    assert_eq!(text.lines().count(), 6);
    for address in addresses_text(&cell.addresses()) {
        assert!(!text.contains(&address), "{text} holds {address}");
    }
    assert_eq!(told.identity(), id(1));
    assert_eq!(told.name(), "ada");
    cell.stop().await;
    life.await.unwrap();
}

pub async fn stopped_and_started_again<B: Body>(body: &B) {
    let cell = made::<B>(1, "ada");
    let asker = plain(body, 2, Settings::new()).await;
    let mut told = Vec::new();
    for _ in 0..2 {
        let life = tokio::spawn(started(body, &cell, &[2]).await);
        assert!(cell.is_running());
        told.push(
            ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
                .await
                .unwrap(),
        );
        cell.stop().await;
        life.await.unwrap();
        assert!(!cell.is_running());
    }
    assert_eq!(told[0], told[1]);
    assert_eq!(told[0], cell.description());
}

pub async fn a_stopped_cell_answers_nobody<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[2]).await;
    let old = cell.addresses();
    cell.stop().await;
    life.await.unwrap();
    assert!(cell.addresses().is_empty());
    let asker = plain(body, 2, Settings::new()).await;
    let err = ask(
        &asker,
        dial_within(cell.identity(), &old, std::time::Duration::from_millis(300)),
        patience(),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, Error::Link(LinkError::NothingAnswered { .. })),
        "{err:?}"
    );
}

pub async fn started_twice<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[2]).await;
    let err = cell
        .start(
            Settings::new(),
            async |secret: &Secret, settings: Settings| body.open(secret, settings).await,
        )
        .await
        .unwrap_err();
    assert_eq!(err, Error::Running);
    assert!(err.to_string().contains("stop it"));
    let asker = plain(body, 2, Settings::new()).await;
    let told = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told, cell.description());
    cell.stop().await;
    life.await.unwrap();
}

pub async fn stopped_twice<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[2]).await;
    cell.stop().await;
    cell.stop().await;
    life.await.unwrap();
    assert!(!cell.is_running());
    // A cell never started is stopped already.
    made::<B>(3, "bob").stop().await;
}

pub async fn a_life_that_is_driven<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[2]).await;
    let asker = plain(body, 2, Settings::new()).await;
    ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    cell.stop().await;
    // The task ends, and it does not panic.
    life.await.unwrap();
}

pub async fn a_life_that_nobody_drives<B: Body>(body: &B) {
    let cell = made::<B>(1, "ada");
    let life = started(body, &cell, &[2]).await;
    let asker = plain(body, 2, Settings::new()).await;
    let err = ask(
        &asker,
        dial(cell.identity(), &cell.addresses()),
        impatience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, Error::Link(LinkError::TimedOut));
    drop(life);
    cell.stop().await;
}

pub async fn the_same_exchange_on_the_memory_body<B: Body>(body: &B) {
    let (a, a_life) = running(body, 1, "ada", &[2]).await;
    let (b, b_life) = running(body, 2, "bob", &[1]).await;
    let from_a = a
        .ask(dial(b.identity(), &b.addresses()), patience())
        .await
        .unwrap();
    let from_b = b
        .ask(dial(a.identity(), &a.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(from_a, b.description());
    assert_eq!(from_b, a.description());
    assert_eq!((from_a.name(), from_b.name()), ("bob", "ada"));
    a.stop().await;
    b.stop().await;
    a_life.await.unwrap();
    b_life.await.unwrap();
}

pub async fn asking_from_a_cell_that_is_not_running<B: Body>(body: &B) {
    let (a, life) = running(body, 1, "ada", &[]).await;
    a.stop().await;
    life.await.unwrap();
    let err = a.ask(dial(id(2), &[]), patience()).await.unwrap_err();
    assert_eq!(err, Error::NotRunning);
}

pub async fn an_endpoint_that_is_not_a_cell<B: Body>(body: &B) {
    let listener = plain(body, 2, admitting(&[1]).accept_protocol("conky/test/0")).await;
    let asker = plain(body, 1, Settings::new()).await;
    let err = ask(
        &asker,
        dial(listener.identity(), &listener.addresses()),
        patience(),
    )
    .await
    .unwrap_err();
    assert_eq!(
        err,
        Error::NotACell {
            label: LABEL.into()
        }
    );
    assert!(err.to_string().contains("conky/cell/1"));
}

pub async fn an_asker_that_is_not_admitted<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[2]).await;
    let stranger = plain(body, 3, Settings::new()).await;
    let err = ask(
        &stranger,
        dial(cell.identity(), &cell.addresses()),
        patience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, Error::NotAdmitted { by: id(1) });
    assert!(err.to_string().contains("`admit`"), "{err}");
    cell.stop().await;
    life.await.unwrap();
}

pub async fn nobody_is_admitted_by_default<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[]).await;
    let asker = plain(body, 2, Settings::new()).await;
    let err = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::NotAdmitted { by: id(1) });
    cell.stop().await;
    life.await.unwrap();
}

pub async fn a_description_that_names_another_identity<B: Body>(body: &B) {
    let lie = Description::new(id(9), "mallory")
        .unwrap()
        .to_text()
        .into_bytes();
    let (liar, _task) = liar(body, 2, &[1], lie).await;
    let asker = plain(body, 1, Settings::new()).await;
    let err = ask(&asker, dial(liar.identity(), &liar.addresses()), patience())
        .await
        .unwrap_err();
    assert_eq!(
        err,
        Error::NotThatCell {
            reached: id(2),
            told: id(9)
        }
    );
    let said = err.to_string();
    assert!(said.contains(&id(2).to_text()) && said.contains(&id(9).to_text()));
}

pub async fn an_answer_that_is_too_long<B: Body>(body: &B) {
    let (liar, _task) = liar(body, 2, &[1], vec![b'x'; 5000]).await;
    let tape = Tape::default();
    let asker = Recording {
        inner: plain(body, 1, Settings::new()).await,
        tape: tape.clone(),
    };
    let err = ask(&asker, dial(liar.identity(), &liar.addresses()), patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::TooLong { limit: LIMIT });
    assert!(err.to_string().contains("4096"));
    // The limit and one byte more, which is what tells a full description from a longer answer.
    assert!(tape.read() <= LIMIT + 1, "read {} bytes", tape.read());
}

pub async fn a_description_of_the_limit_is_accepted<B: Body>(body: &B) {
    let bare = Description::new(id(2), "ada").unwrap().to_text();
    let pad = format!("{}\n", "-".repeat(LIMIT - bare.len() - 1));
    let text = Description::with(id(2), "ada", "", &pad).unwrap().to_text();
    assert_eq!(text.len(), LIMIT);
    let (liar, _task) = liar(body, 2, &[1], text.into_bytes()).await;
    let asker = plain(body, 1, Settings::new()).await;
    let told = ask(&asker, dial(liar.identity(), &liar.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told.identity(), id(2));
}

// Further labels, the lent endpoint, and a stop during a start.

const TEST_LABEL: &str = "conky/test/0";

/// An answerer that writes back what it reads, on each stream of each connection.
async fn echo<C: Connection>(connection: C) {
    while let Ok(stream) = connection.accept_stream().await {
        let (mut reader, mut writer) = stream.split();
        let Ok(bytes) = reader.read_to_end().await else {
            break;
        };
        if writer.write(&bytes).await.is_err() || writer.finish().await.is_err() {
            break;
        }
    }
}

/// An answerer that holds each stream open and reads until the other end goes.
async fn hold<C: Connection>(connection: C) {
    while let Ok(stream) = connection.accept_stream().await {
        let (mut reader, _writer) = stream.split();
        let _ = reader.read_to_end().await;
    }
}

/// A cell made and started with the label `conky/test/0`, driven as a task.
async fn with_test_label<B: Body>(
    body: &B,
    hold_open: bool,
) -> (Arc<Cell<B::E>>, tokio::task::JoinHandle<()>) {
    let cell = made::<B>(1, "ada");
    admit_seeds(&*cell, &[2]);
    let labels = if hold_open {
        Labels::<B::E>::new().at(TEST_LABEL, hold)
    } else {
        Labels::<B::E>::new().at(TEST_LABEL, echo)
    };
    let life = cell
        .start_with(
            Settings::new(),
            async |secret: &Secret, settings: Settings| body.open(secret, settings).await,
            labels,
            nothing_more(),
        )
        .await
        .unwrap();
    (cell, tokio::spawn(life))
}

pub async fn a_registered_label_is_answered<B: Body>(body: &B) {
    let (cell, life) = with_test_label(body, false).await;
    let endpoint = plain(body, 2, Settings::new()).await;
    let connection = endpoint
        .dial(cell.identity(), &cell.addresses(), TEST_LABEL, DIAL)
        .await
        .unwrap();
    let mut stream = connection.open_stream().await.unwrap();
    stream.write(b"ping").await.unwrap();
    stream.finish().await.unwrap();
    assert_eq!(stream.read_to_end().await.unwrap(), b"ping");
    connection.close().await;
    let told = ask(
        &endpoint,
        dial(cell.identity(), &cell.addresses()),
        patience(),
    )
    .await
    .unwrap();
    assert_eq!(told, cell.description());
    cell.stop().await;
    life.await.unwrap();
}

pub async fn a_label_nobody_registered<B: Body>(body: &B) {
    let (cell, life) = with_test_label(body, false).await;
    let endpoint = plain(body, 2, Settings::new()).await;
    let err = endpoint
        .dial(cell.identity(), &cell.addresses(), "conky/other/0", DIAL)
        .await
        .unwrap_err();
    assert_eq!(
        err,
        LinkError::ProtocolRefused {
            label: "conky/other/0".into()
        }
    );
    cell.stop().await;
    life.await.unwrap();
}

pub async fn a_label_that_cannot_be_registered<B: Body>(body: &B) {
    let cell = made::<B>(1, "ada");
    for (labels, label) in [
        (Labels::<B::E>::new().at(LABEL, echo), LABEL),
        (
            Labels::<B::E>::new()
                .at(TEST_LABEL, echo)
                .at(TEST_LABEL, echo),
            TEST_LABEL,
        ),
    ] {
        let err = cell
            .start_with(
                Settings::new(),
                async |secret: &Secret, settings: Settings| body.open(secret, settings).await,
                labels,
                nothing_more(),
            )
            .await
            .unwrap_err();
        assert_eq!(
            err,
            Error::BadLabel {
                label: label.into()
            }
        );
        assert!(!cell.is_running());
    }
}

pub async fn stopping_ends_what_a_label_holds<B: Body>(body: &B) {
    let (cell, life) = with_test_label(body, true).await;
    let endpoint = plain(body, 2, Settings::new()).await;
    let connection = endpoint
        .dial(cell.identity(), &cell.addresses(), TEST_LABEL, DIAL)
        .await
        .unwrap();
    let mut stream = connection.open_stream().await.unwrap();
    stream.write(b"x").await.unwrap();
    cell.stop().await;
    life.await.unwrap();
    let mut buf = [0u8; 8];
    let read = stream.read_within(&mut buf, patience()).await;
    assert!(read.is_err(), "{read:?}");
}

pub async fn dialled_from_a_running_cell<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[]).await;
    let other = plain(body, 2, admitting(&[1]).accept_protocol(TEST_LABEL)).await;
    let addresses = other.addresses();
    let (dialled, accepted) = tokio::join!(
        cell.dial(dial(other.identity(), &addresses), TEST_LABEL),
        other.accept()
    );
    let (dialled, accepted) = (dialled.unwrap(), accepted.unwrap());
    assert_eq!(accepted.remote_identity(), id(1));
    assert_eq!(dialled.remote_identity(), id(2));
    dialled.close().await;
    cell.stop().await;
    life.await.unwrap();
}

pub async fn dialled_from_a_stopped_cell<B: Body>(body: &B) {
    let other = plain(body, 2, admitting(&[1]).accept_protocol(TEST_LABEL)).await;
    let cell = made::<B>(1, "ada");
    let err = cell
        .dial(dial(other.identity(), &other.addresses()), TEST_LABEL)
        .await
        .unwrap_err();
    assert_eq!(err, Error::NotRunning);
}

pub async fn stopped_while_starting<B: Body>(body: &B) {
    let cell = made::<B>(1, "ada");
    admit_seeds(&*cell, &[2]);
    let gate = tokio::sync::Notify::new();
    let opened = std::sync::Mutex::new(Vec::new());
    let (started, ()) = tokio::join!(
        cell.start(
            Settings::new(),
            async |secret: &Secret, settings: Settings| {
                gate.notified().await;
                let endpoint = body.open(secret, settings).await?;
                *opened.lock().unwrap() = endpoint.addresses();
                Ok(endpoint)
            },
        ),
        async {
            tokio::task::yield_now().await;
            cell.stop().await;
            gate.notify_one();
        }
    );
    assert_eq!(started.unwrap_err(), Error::StoppedWhileStarting);
    assert!(!cell.is_running());
    let addresses = opened.lock().unwrap().clone();
    assert!(!addresses.is_empty());
    let asker = plain(body, 2, Settings::new()).await;
    let err = ask(
        &asker,
        dial_within(
            cell.identity(),
            &addresses,
            std::time::Duration::from_millis(300),
        ),
        patience(),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, Error::Link(LinkError::NothingAnswered { .. })),
        "{err:?}"
    );
}

pub async fn admission_set_in_code<B: Body>(body: &B) {
    for settings in [
        Settings::new().admit(id(2)),
        Settings::new().decide(|_| true),
    ] {
        let cell = made::<B>(1, "ada");
        let err = cell
            .start(settings, async |secret: &Secret, settings: Settings| {
                body.open(secret, settings).await
            })
            .await
            .unwrap_err();
        assert_eq!(err, Error::AdmissionInCode);
        assert!(err.to_string().contains("`admit`"), "{err}");
        assert!(!cell.is_running());
        assert!(cell.addresses().is_empty());
    }
}

pub async fn admitted_by_a_rewrite_while_running<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[]).await;
    let asker = plain(body, 2, Settings::new()).await;
    let err = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::NotAdmitted { by: id(1) });
    admit_seeds(&*cell, &[2]);
    let told = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told, cell.description());
    assert_eq!(told.admitted(), [id(2)]);
    cell.stop().await;
    life.await.unwrap();
}
