use std::sync::Arc;

use conky_cell::{Description, Error, LABEL, LIMIT, ask};
use conky_link::{
    Connection, Endpoint, Error as LinkError, Settings, Stream, StreamReader, StreamWriter,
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
        .write(b"cell: 1\nidentity: x\nname: y\n")
        .await
        .unwrap();
    writer.finish().await.unwrap();
    assert_eq!(
        asking.read_to_end().await.unwrap(),
        b"cell: 1\nidentity: x\nname: y\n"
    );
    dialled.close().await;
}

pub async fn where_it_runs_is_not_in_what_it_is<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[2]).await;
    let asker = plain(body, 2, Settings::new()).await;
    let stopped = cell.description().clone();
    let told = ask(&asker, cell.identity(), &cell.addresses(), DIAL, patience())
        .await
        .unwrap();
    assert_eq!(told, stopped);
    let text = told.to_text();
    assert_eq!(text.lines().count(), 3);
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
            ask(&asker, cell.identity(), &cell.addresses(), DIAL, patience())
                .await
                .unwrap(),
        );
        cell.stop().await;
        life.await.unwrap();
        assert!(!cell.is_running());
    }
    assert_eq!(told[0], told[1]);
    assert_eq!(told[0], *cell.description());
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
        cell.identity(),
        &old,
        std::time::Duration::from_millis(300),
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
            admitting(&[2]),
            async |secret: &Secret, settings: Settings| body.open(secret, settings).await,
        )
        .await
        .unwrap_err();
    assert_eq!(err, Error::Running);
    assert!(err.to_string().contains("stop it"));
    let asker = plain(body, 2, Settings::new()).await;
    let told = ask(&asker, cell.identity(), &cell.addresses(), DIAL, patience())
        .await
        .unwrap();
    assert_eq!(told, *cell.description());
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
    ask(&asker, cell.identity(), &cell.addresses(), DIAL, patience())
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
        cell.identity(),
        &cell.addresses(),
        DIAL,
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
        .ask(b.identity(), &b.addresses(), DIAL, patience())
        .await
        .unwrap();
    let from_b = b
        .ask(a.identity(), &a.addresses(), DIAL, patience())
        .await
        .unwrap();
    assert_eq!(from_a, *b.description());
    assert_eq!(from_b, *a.description());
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
    let err = a.ask(id(2), &[], DIAL, patience()).await.unwrap_err();
    assert_eq!(err, Error::NotRunning);
}

pub async fn an_endpoint_that_is_not_a_cell<B: Body>(body: &B) {
    let listener = plain(body, 2, admitting(&[1]).accept_protocol("conky/test/0")).await;
    let asker = plain(body, 1, Settings::new()).await;
    let err = ask(
        &asker,
        listener.identity(),
        &listener.addresses(),
        DIAL,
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
        cell.identity(),
        &cell.addresses(),
        DIAL,
        patience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, Error::Link(LinkError::Refused { by: id(1) }));
    assert!(err.to_string().contains("admit"));
    cell.stop().await;
    life.await.unwrap();
}

pub async fn nobody_is_admitted_by_default<B: Body>(body: &B) {
    let (cell, life) = running(body, 1, "ada", &[]).await;
    let asker = plain(body, 2, Settings::new()).await;
    let err = ask(&asker, cell.identity(), &cell.addresses(), DIAL, patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::Link(LinkError::Refused { by: id(1) }));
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
    let err = ask(&asker, liar.identity(), &liar.addresses(), DIAL, patience())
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
    let err = ask(&asker, liar.identity(), &liar.addresses(), DIAL, patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::TooLong { limit: LIMIT });
    assert!(err.to_string().contains("4096"));
    // The limit and one byte more, which is what tells a full description from a longer answer.
    assert!(tape.read() <= LIMIT + 1, "read {} bytes", tape.read());
}

pub async fn a_description_of_the_limit_is_accepted<B: Body>(body: &B) {
    let mut text = Description::new(id(2), "ada").unwrap().to_text();
    let rest = LIMIT - text.len();
    text.push_str(&format!("pad: {}\n", "-".repeat(rest - 6)));
    assert_eq!(text.len(), LIMIT);
    let (liar, _task) = liar(body, 2, &[1], text.into_bytes()).await;
    let asker = plain(body, 1, Settings::new()).await;
    let told = ask(&asker, liar.identity(), &liar.addresses(), DIAL, patience())
        .await
        .unwrap();
    assert_eq!(told.identity(), id(2));
}
