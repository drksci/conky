use std::sync::Arc;

use conky_cell::{Cell, Description, MemoryHome, ask};
use conky_link::{
    Connection, Endpoint, Error as LinkError, Settings, Stream, StreamReader, StreamWriter,
};
use conky_port::{
    Answerers, Board, Error, Kind, LABEL, Opened, PortsFault, Reason, open, open_from, ports_of,
};

use super::*;

const TEXT: &str = "text/plain";

/// Opens `port` on `cell` from a bare endpoint of seed 2.
async fn open_greet<B: Body>(
    asker: &B::E,
    cell: &Cell<B::E>,
    port: &str,
    type_label: &str,
) -> conky_port::Result<Opened<<B::E as Endpoint>::Connection>> {
    open(
        asker,
        dial(cell.identity(), &cell.addresses()),
        port,
        type_label,
        patience(),
    )
    .await
}

/// An endpoint that is not a cell and speaks `label`, and answers each stream with `bytes`. It
/// finishes the stream unless `hold` is set.
pub async fn liar<B: Body>(
    body: &B,
    seed: u8,
    admit: &[u8],
    label: &str,
    bytes: Vec<u8>,
    hold: bool,
) -> (Arc<B::E>, tokio::task::JoinHandle<()>) {
    let endpoint = Arc::new(plain(body, seed, admitting(admit).accept_protocol(label)).await);
    let task = {
        let endpoint = endpoint.clone();
        tokio::spawn(async move {
            let Ok(connection) = endpoint.accept().await else {
                return;
            };
            while let Ok(stream) = connection.accept_stream().await {
                let (_, mut writer) = stream.split();
                if writer.write(&bytes).await.is_err() {
                    break;
                }
                if hold {
                    std::future::pending::<()>().await;
                }
                if writer.finish().await.is_err() {
                    break;
                }
            }
        })
    };
    (endpoint, task)
}

/// A stream on `conky/port/1` that has no first line yet.
async fn raw<B: Body>(
    asker: &B::E,
    cell: &Cell<B::E>,
) -> (
    <B::E as Endpoint>::Connection,
    <<B::E as Endpoint>::Connection as Connection>::Stream,
) {
    let connection = asker
        .dial(cell.identity(), &cell.addresses(), LABEL, DIAL)
        .await
        .unwrap();
    let stream = connection.open_stream().await.unwrap();
    (connection, stream)
}

async fn stop<B: Body>(cell: &Cell<B::E>, life: tokio::task::JoinHandle<()>) {
    cell.stop().await;
    life.await.unwrap();
}

fn seen(log: &Log) -> Vec<Seen> {
    log.lock().unwrap().clone()
}

// The listing.

pub async fn the_same_listing_on_the_memory_body<B: Body>(body: &B) {
    let (a, a_life) = greeter(body, 1, &[2], &Log::default()).await;
    let (b, b_life) = greeter(body, 2, &[1], &Log::default()).await;
    let told = a
        .ask(dial(b.identity(), &b.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(Board::of(&told).unwrap(), board());
    let from_b = b
        .ask(dial(a.identity(), &a.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(Board::of(&from_b).unwrap(), board());
    stop::<B>(&a, a_life).await;
    stop::<B>(&b, b_life).await;
}

pub async fn a_cell_that_declares_no_ports<B: Body>(body: &B) {
    let cell = Arc::new(Cell::<B::E>::make(MemoryHome::new(), "ada", secret(1)).unwrap());
    admit_asking(&*cell, &[2]);
    let life = serving(body, &cell, &[2], Answerers::new()).await;
    let asker = plain(body, 2, Settings::new()).await;
    let told = ports_of(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told, Board::default());
    stop::<B>(&cell, life).await;
}

pub async fn a_listing_that_is_not_a_board<B: Body>(body: &B) {
    let lie = Description::with(
        id(2),
        "mallory",
        "ports:\n- name: clock\n  kind: slot\n",
        "",
    )
    .unwrap()
    .to_text()
    .into_bytes();
    let (liar, _task) = liar(body, 2, &[1], conky_cell::LABEL, lie, false).await;
    let asker = plain(body, 1, Settings::new()).await;
    let err = ports_of(&asker, dial(liar.identity(), &liar.addresses()), patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::BadPorts(PortsFault::Missing("type")));
}

// Answering.

pub async fn an_answerer_for_a_declared_input<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let mut opened = open_greet::<B>(&asker, &cell, "greet", TEXT).await.unwrap();
    opened.stream.write(b"hello").await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(
        seen(&log),
        [Seen {
            port: "greet".into(),
            opener: id(2),
            read: Ok(b"hello".to_vec())
        }]
    );
    opened.connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn an_answerer_for_a_port_the_board_does_not_declare<B: Body>(body: &B) {
    for wrong in ["gret", "news"] {
        let cell = made::<B>(1, "ada");
        let err = conky_port::start(
            &cell,
            Settings::new(),
            async |secret: &conky_link::Secret, settings: Settings| {
                body.open(secret, settings).await
            },
            answering::<B>(&[wrong], &Log::default(), b"hi"),
        )
        .await
        .unwrap_err();
        assert_eq!(
            err,
            Error::NotAnInput {
                port: wrong.into(),
                inputs: vec!["greet".into(), "ask".into()]
            }
        );
        assert!(!cell.is_running());
    }
}

pub async fn an_input_with_no_answerer<B: Body>(body: &B) {
    let cell = made::<B>(1, "ada");
    let life = serving(body, &cell, &[2], Answerers::new()).await;
    let asker = plain(body, 2, Settings::new()).await;
    assert!(cell.is_running());
    let listed = ports_of(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert!(listed.get("greet").is_some());
    let Err(Error::Refused { reason, .. }) = open_greet::<B>(&asker, &cell, "greet", TEXT).await
    else {
        panic!("the stream was not refused");
    };
    assert_eq!(reason, Reason::Unanswered);
    stop::<B>(&cell, life).await;
}

pub async fn a_stream_is_opened_and_answered<B: Body>(body: &B) {
    // A bare endpoint of the link opens the port by naming the type itself.
    an_answerer_for_a_declared_input(body).await;
}

pub async fn a_bare_endpoint_opens_a_port<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    // `asker` is an endpoint of the link and no cell: it names the type itself.
    let asker = plain(body, 2, Settings::new()).await;
    let mut opened = open_greet::<B>(&asker, &cell, "greet", TEXT).await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(seen(&log)[0].opener, id(2));
    opened.connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn an_opener_that_does_not_wait<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let (connection, mut stream) = raw::<B>(&asker, &cell).await;
    stream.write(b"greet text/plain\nhello").await.unwrap();
    stream.finish().await.unwrap();
    assert_eq!(stream.read_to_end().await.unwrap(), b"ok\nhi");
    assert_eq!(seen(&log)[0].read, Ok(b"hello".to_vec()));
    connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn the_same_exchange_over_both_bodies<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let (connection, mut stream) = raw::<B>(&asker, &cell).await;
    stream.write(b"greet text/plain\n").await.unwrap();
    let mut said = [0u8; 3];
    let mut have = 0;
    while have < said.len() {
        have += stream.read(&mut said[have..]).await.unwrap().unwrap();
    }
    assert_eq!(&said, b"ok\n");
    stream.write(b"hello").await.unwrap();
    stream.finish().await.unwrap();
    assert_eq!(stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(seen(&log)[0].read, Ok(b"hello".to_vec()));
    connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn a_megabyte_through_a_port<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let pattern: Vec<u8> = (0..1_048_576usize).map(|i| (i % 251) as u8).collect();
    let mut opened = open_greet::<B>(&asker, &cell, "greet", TEXT).await.unwrap();
    let (mut reader, mut writer) = opened.stream.split();
    let sending = async {
        for chunk in pattern.chunks(16 * 1024) {
            writer.write(chunk).await.unwrap();
        }
        writer.finish().await.unwrap();
    };
    let (answer, ()) = tokio::join!(reader.read_to_end(), sending);
    assert_eq!(answer.unwrap(), b"hi");
    assert_eq!(seen(&log)[0].read.as_ref().unwrap(), &pattern);
    opened.connection = {
        let c = opened.connection;
        c.close().await;
        c
    };
    stop::<B>(&cell, life).await;
}

// Types.

pub async fn labels_that_differ<B: Body>(body: &B) {
    let (cell, life) = greeter(body, 1, &[2], &Log::default()).await;
    let asker = plain(body, 2, Settings::new()).await;
    let Err(Error::Refused { reason, .. }) =
        open_greet::<B>(&asker, &cell, "greet", "Text/Plain").await
    else {
        panic!("not refused");
    };
    assert_eq!(reason, Reason::Type);
    stop::<B>(&cell, life).await;
}

pub async fn bytes_that_are_not_the_type<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let mut opened = open_greet::<B>(&asker, &cell, "greet", TEXT).await.unwrap();
    let bytes = vec![0xff, 0xfe, 0x00, 0x80];
    opened.stream.write(&bytes).await.unwrap();
    opened.stream.finish().await.unwrap();
    opened.stream.read_to_end().await.unwrap();
    assert_eq!(seen(&log)[0].read, Ok(bytes));
    stop::<B>(&cell, life).await;
}

// Refusals.

async fn refused<B: Body>(body: &B, port: &str, type_label: &str) -> (Reason, Board, Board) {
    let (cell, life) = greeter(body, 1, &[2], &Log::default()).await;
    let asker = plain(body, 2, Settings::new()).await;
    let Err(Error::Refused {
        reason,
        port: named,
        sent,
        board: given,
        ..
    }) = open_greet::<B>(&asker, &cell, port, type_label).await
    else {
        panic!("{port} {type_label} was not refused");
    };
    assert_eq!((named.as_str(), sent.as_str()), (port, type_label));
    let listed = ports_of(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    stop::<B>(&cell, life).await;
    (reason, given, listed)
}

pub async fn a_port_the_cell_does_not_have<B: Body>(body: &B) {
    let (reason, given, _) = refused(body, "gret", TEXT).await;
    assert_eq!(reason, Reason::Unknown);
    let said = Error::Refused {
        reason,
        port: "gret".into(),
        sent: TEXT.into(),
        board: given,
        listed: Box::new(conky_port::Listed {
            opener: id(2),
            admitted: vec![id(2)],
        }),
    }
    .to_string();
    assert!(said.contains("gret"));
    assert!(said.contains("in0 greet in text/plain") && said.contains("out0 news out text/plain"));
}

pub async fn the_wrong_type<B: Body>(body: &B) {
    let (reason, given, _) = refused(body, "greet", "image/png").await;
    assert_eq!(reason, Reason::Type);
    assert_eq!(given, board());
}

pub async fn a_port_that_takes_nothing_in<B: Body>(body: &B) {
    assert_eq!(refused(body, "news", TEXT).await.0, Reason::Kind);
    assert_eq!(
        refused(body, "clock", "conky/instant/1").await.0,
        Reason::Kind
    );
}

pub async fn the_board_comes_back_with_the_refusal<B: Body>(body: &B) {
    let (_, given, listed) = refused(body, "gret", TEXT).await;
    assert_eq!(given, listed);
}

pub async fn a_first_line_that_is_not_one<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let first = format!("refused: malformed\n{}", cell.description().to_text());
    for bytes in [
        vec![b'x'; 99],
        b"greet\n".to_vec(),
        b"Greet text/plain\n".to_vec(),
    ] {
        let (connection, mut stream) = raw::<B>(&asker, &cell).await;
        stream.write(&bytes).await.unwrap();
        stream.finish().await.unwrap();
        assert_eq!(stream.read_to_end().await.unwrap(), first.as_bytes());
        connection.close().await;
    }
    assert!(seen(&log).is_empty());
    stop::<B>(&cell, life).await;
}

// What the opener accepts.

pub async fn a_refusal_that_names_another_identity<B: Body>(body: &B) {
    let mut lie = b"refused: unknown\n".to_vec();
    lie.extend(
        Description::new(id(9), "mallory")
            .unwrap()
            .to_text()
            .into_bytes(),
    );
    let (liar, _task) = liar(body, 2, &[1], LABEL, lie, false).await;
    let asker = plain(body, 1, Settings::new()).await;
    let err = open(
        &asker,
        dial(liar.identity(), &liar.addresses()),
        "gret",
        TEXT,
        patience(),
    )
    .await
    .unwrap_err();
    assert_eq!(
        err,
        Error::RefusedByAnother {
            port: "gret".into()
        }
    );
}

pub async fn an_answer_that_is_neither<B: Body>(body: &B) {
    // 33 bytes with no line feed, and the stream held open: an opener that read more than that
    // would wait for the rest and miss its deadline.
    let (liar, _task) = liar(body, 2, &[1], LABEL, vec![b'x'; 33], true).await;
    let asker = plain(body, 1, Settings::new()).await;
    let err = open(
        &asker,
        dial(liar.identity(), &liar.addresses()),
        "greet",
        TEXT,
        impatience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, Error::NotSpeakingPorts);
}

// Nothing enters, nothing leaves.

pub async fn a_label_that_is_not_a_port<B: Body>(body: &B) {
    let (cell, life) = greeter(body, 1, &[2], &Log::default()).await;
    let asker = plain(body, 2, Settings::new()).await;
    let err = asker
        .dial(cell.identity(), &cell.addresses(), "conky/other/0", DIAL)
        .await
        .unwrap_err();
    assert_eq!(
        err,
        LinkError::ProtocolRefused {
            label: "conky/other/0".into()
        }
    );
    stop::<B>(&cell, life).await;
}

pub async fn bytes_behind_a_refused_first_line<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let (connection, mut stream) = raw::<B>(&asker, &cell).await;
    let mut bytes = b"gret text/plain\n".to_vec();
    bytes.extend(std::iter::repeat_n(b'z', 1000));
    stream.write(&bytes).await.unwrap();
    stream.finish().await.unwrap();
    let said = stream.read_to_end().await.unwrap();
    assert!(said.starts_with(b"refused: unknown\n"));
    assert!(seen(&log).is_empty());
    connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn each_answerer_gets_its_own_streams<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2, 3], &log).await;
    let first = plain(body, 2, Settings::new()).await;
    let second = plain(body, 3, Settings::new()).await;
    let mut a = open_greet::<B>(&first, &cell, "greet", TEXT).await.unwrap();
    let mut b = open_greet::<B>(&second, &cell, "ask", TEXT).await.unwrap();
    a.stream.write(b"a").await.unwrap();
    b.stream.write(b"b").await.unwrap();
    a.stream.finish().await.unwrap();
    b.stream.finish().await.unwrap();
    a.stream.read_to_end().await.unwrap();
    b.stream.read_to_end().await.unwrap();
    let mut got = seen(&log);
    got.sort_by(|x, y| x.port.cmp(&y.port));
    assert_eq!(
        got,
        [
            Seen {
                port: "ask".into(),
                opener: id(3),
                read: Ok(b"b".to_vec())
            },
            Seen {
                port: "greet".into(),
                opener: id(2),
                read: Ok(b"a".to_vec())
            },
        ]
    );
    stop::<B>(&cell, life).await;
}

pub async fn an_opener_that_is_not_admitted<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let stranger = plain(body, 3, Settings::new()).await;
    let err = open_greet::<B>(&stranger, &cell, "greet", TEXT)
        .await
        .unwrap_err();
    assert_eq!(err, Error::NotAdmitted { by: id(1) });
    assert!(err.to_string().contains("`admit` of the port"), "{err}");
    assert!(seen(&log).is_empty());
    stop::<B>(&cell, life).await;
}

/// A sender cell (seed 3) with the test board, running, and a greeter (seed 1) that admits it.
async fn sender_and_greeter<B: Body>(
    body: &B,
    log: &Log,
) -> (
    (Arc<Cell<B::E>>, tokio::task::JoinHandle<()>),
    (Arc<Cell<B::E>>, tokio::task::JoinHandle<()>),
) {
    let greeter = greeter(body, 1, &[3], log).await;
    let sender = made::<B>(3, "sam");
    let life = serving(body, &sender, &[], Answerers::new()).await;
    ((sender, life), greeter)
}

pub async fn from_an_output_to_an_input<B: Body>(body: &B) {
    let log = Log::default();
    let ((sender, sender_life), (greeter, greeter_life)) = sender_and_greeter(body, &log).await;
    let mut opened = open_from(
        &sender,
        "news",
        dial(greeter.identity(), &greeter.addresses()),
        "greet",
        patience(),
    )
    .await
    .unwrap();
    opened.stream.write(b"news").await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(
        seen(&log),
        [Seen {
            port: "greet".into(),
            opener: id(3),
            read: Ok(b"news".to_vec())
        }]
    );
    stop::<B>(&sender, sender_life).await;
    stop::<B>(&greeter, greeter_life).await;
}

pub async fn from_a_slot_to_an_input<B: Body>(body: &B) {
    let log = Log::default();
    let (greeter, greeter_life) = greeter(body, 1, &[3, 4], &log).await;
    let sender = made::<B>(3, "sam");
    let sender_life = serving(body, &sender, &[], Answerers::new()).await;
    // The type sent is the slot's own, so the stream is refused for it at an input of text.
    let Err(Error::Refused { reason, sent, .. }) = open_from(
        &sender,
        "clock",
        dial(greeter.identity(), &greeter.addresses()),
        "greet",
        patience(),
    )
    .await
    else {
        panic!("not refused");
    };
    assert_eq!((reason, sent.as_str()), (Reason::Type, "conky/instant/1"));
    let slotted = Board::new([
        port("next", Kind::Slot, TEXT),
        port("other", Kind::Slot, "image/png"),
    ])
    .unwrap();
    let slotter =
        Arc::new(conky_port::make(MemoryHome::new(), "sue", secret(4), &slotted, "").unwrap());
    let slotter_life = serving(body, &slotter, &[], Answerers::new()).await;
    let mut opened = open_from(
        &slotter,
        "next",
        dial(greeter.identity(), &greeter.addresses()),
        "greet",
        patience(),
    )
    .await
    .unwrap();
    opened.stream.write(b"slot").await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(
        seen(&log),
        [Seen {
            port: "greet".into(),
            opener: id(4),
            read: Ok(b"slot".to_vec())
        }]
    );
    stop::<B>(&slotter, slotter_life).await;
    stop::<B>(&sender, sender_life).await;
    stop::<B>(&greeter, greeter_life).await;
}

pub async fn opening_from_a_port_that_is_not_an_output<B: Body>(body: &B) {
    let log = Log::default();
    let ((sender, sender_life), (greeter, greeter_life)) = sender_and_greeter(body, &log).await;
    for wrong in ["greet", "nws"] {
        // No address is given: a dial would say so, and the refusal comes first.
        let err = open_from(
            &sender,
            wrong,
            dial(greeter.identity(), &[]),
            "greet",
            patience(),
        )
        .await
        .unwrap_err();
        assert_eq!(
            err,
            Error::NotAnOpener {
                port: wrong.into(),
                outputs: vec!["news".into(), "picture".into(), "clock".into()]
            }
        );
        assert!(err.to_string().contains("wall port"), "{err}");
    }
    stop::<B>(&sender, sender_life).await;
    stop::<B>(&greeter, greeter_life).await;
}

pub async fn an_output_of_another_type<B: Body>(body: &B) {
    let log = Log::default();
    let ((sender, sender_life), (greeter, greeter_life)) = sender_and_greeter(body, &log).await;
    let Err(Error::Refused {
        reason,
        board: given,
        ..
    }) = open_from(
        &sender,
        "picture",
        dial(greeter.identity(), &greeter.addresses()),
        "greet",
        patience(),
    )
    .await
    else {
        panic!("not refused");
    };
    assert_eq!(reason, Reason::Type);
    assert_eq!(given, board());
    stop::<B>(&sender, sender_life).await;
    stop::<B>(&greeter, greeter_life).await;
}

pub async fn opening_from_a_stopped_cell<B: Body>(body: &B) {
    let (greeter, life) = greeter(body, 1, &[3], &Log::default()).await;
    let sender = made::<B>(3, "sam");
    let err = open_from(
        &sender,
        "news",
        dial(greeter.identity(), &greeter.addresses()),
        "greet",
        patience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, Error::Cell(conky_cell::Error::NotRunning));
    stop::<B>(&greeter, life).await;
}

// Many at once.

pub async fn two_streams_on_one_connection<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = greeter(body, 1, &[2], &log).await;
    let asker = plain(body, 2, Settings::new()).await;
    let connection = asker
        .dial(cell.identity(), &cell.addresses(), LABEL, DIAL)
        .await
        .unwrap();
    // The first stream is left unfinished.
    let mut first = connection.open_stream().await.unwrap();
    first.write(b"greet text/plain\n").await.unwrap();
    let mut second = connection.open_stream().await.unwrap();
    second.write(b"ask text/plain\nb").await.unwrap();
    second.finish().await.unwrap();
    assert_eq!(second.read_to_end().await.unwrap(), b"ok\nhi");
    assert_eq!(seen(&log).len(), 1);
    drop(first);
    connection.close().await;
    stop::<B>(&cell, life).await;
}

/// An answerer is never started for a stream that is refused: nothing is counted here, and a
/// listing is unchanged by a refusal.
pub async fn an_endpoint_that_has_no_board<B: Body>(body: &B) {
    let cell = Arc::new(
        Cell::<B::E>::make_with(
            MemoryHome::new(),
            "ada",
            secret(1),
            &format!(
                "admit: {}\n",
                conky_cell::frontmatter::write_value(&id(2).to_text())
            ),
            "",
        )
        .unwrap(),
    );
    let life = cell
        .start(
            Settings::new(),
            async |secret: &conky_link::Secret, settings: Settings| {
                body.open(secret, settings).await
            },
        )
        .await
        .unwrap();
    let life = tokio::spawn(life);
    let asker = plain(body, 2, Settings::new()).await;
    let err = open_greet::<B>(&asker, &cell, "greet", TEXT)
        .await
        .unwrap_err();
    assert_eq!(err, Error::NoPorts);
    stop::<B>(&cell, life).await;
}

pub async fn a_refusal_after_a_rewrite<B: Body>(body: &B) {
    let (cell, life) = greeter(body, 1, &[2], &Log::default()).await;
    let asker = plain(body, 2, Settings::new()).await;
    cell.rewrite(|now| Ok(now.with_field("colour", "colour: blue\n")?.to_text()))
        .unwrap();
    let (connection, mut stream) = raw::<B>(&asker, &cell).await;
    stream.write(b"gret text/plain\n").await.unwrap();
    stream.finish().await.unwrap();
    let said = stream.read_to_end().await.unwrap();
    let rewritten = cell.description().to_text();
    assert_eq!(said, format!("refused: unknown\n{rewritten}").as_bytes());
    assert!(rewritten.contains("colour: blue\n"));
    // An asker on `conky/cell/1` is given the same bytes, and the board enforced is unchanged.
    let told = ask(&asker, dial(cell.identity(), &cell.addresses()), patience())
        .await
        .unwrap();
    assert_eq!(told.to_text(), rewritten);
    assert_eq!(Board::of(&told).unwrap(), board());
    connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn an_error_after_a_refusal<B: Body>(body: &B) {
    let (cell, life) = greeter(body, 1, &[2], &Log::default()).await;
    let asker = plain(body, 2, Settings::new()).await;
    let err = open_greet::<B>(&asker, &cell, "gret", TEXT)
        .await
        .unwrap_err();
    let said = err.to_string();
    assert!(!said.contains('\n'));
    assert!(said.contains("gret") && said.contains("in0 greet in text/plain"));
    assert!(said.contains("open one of the inputs"));
    assert_eq!(
        board()
            .of_kind(Kind::In)
            .map(|p| p.name())
            .collect::<Vec<_>>(),
        ["greet", "ask"]
    );
    stop::<B>(&cell, life).await;
}

// Wall ports and the list on each entry.

/// `greet` takes text in and `door` is a wall port, both of text.
fn walled_board() -> Board {
    Board::new([
        port("door", Kind::Wall, TEXT),
        port("greet", Kind::In, TEXT),
    ])
    .unwrap()
}

fn made_walled<B: Body>(seed: u8, name: &str) -> Arc<Cell<B::E>> {
    Arc::new(conky_port::make(MemoryHome::new(), name, secret(seed), &walled_board(), "").unwrap())
}

pub async fn a_wall_port_is_answered_as_an_input_is<B: Body>(body: &B) {
    let log = Log::default();
    let cell = made_walled::<B>(1, "ada");
    let life = serving(body, &cell, &[2], answering::<B>(&["door"], &log, b"hi")).await;
    let asker = plain(body, 2, Settings::new()).await;
    let mut opened = open_greet::<B>(&asker, &cell, "door", TEXT).await.unwrap();
    opened.stream.write(b"a").await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(
        seen(&log),
        [Seen {
            port: "door".into(),
            opener: id(2),
            read: Ok(b"a".to_vec())
        }]
    );
    opened.connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn a_wall_port_with_no_answerer<B: Body>(body: &B) {
    let cell = made_walled::<B>(1, "ada");
    let life = serving(body, &cell, &[2], Answerers::new()).await;
    let asker = plain(body, 2, Settings::new()).await;
    let Err(Error::Refused { reason, .. }) = open_greet::<B>(&asker, &cell, "door", TEXT).await
    else {
        panic!("the stream was not refused");
    };
    assert_eq!(reason, Reason::Unanswered);
    stop::<B>(&cell, life).await;
}

pub async fn from_a_wall_port_to_an_input<B: Body>(body: &B) {
    let log = Log::default();
    let greeter = greeter(body, 1, &[3], &log).await;
    let sender = made_walled::<B>(3, "sam");
    let life = serving(body, &sender, &[], Answerers::new()).await;
    let mut opened = open_from(
        &sender,
        "door",
        dial(greeter.0.identity(), &greeter.0.addresses()),
        "greet",
        patience(),
    )
    .await
    .unwrap();
    opened.stream.write(b"door").await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(
        seen(&log),
        [Seen {
            port: "greet".into(),
            opener: id(3),
            read: Ok(b"door".to_vec())
        }]
    );
    opened.connection.close().await;
    stop::<B>(&sender, life).await;
    stop::<B>(&greeter.0, greeter.1).await;
}

/// A cell with the test board whose `greet` admits seed 2 and whose `ask` admits seed 3, so that
/// both are let in at the link and each is judged at the port.
async fn two_lists<B: Body>(
    body: &B,
    log: &Log,
    greet: &[u8],
    ask: &[u8],
) -> (Arc<Cell<B::E>>, tokio::task::JoinHandle<()>) {
    let cell = made::<B>(1, "ada");
    for (port, seeds) in [("greet", greet), ("ask", ask)] {
        let identities: Vec<_> = seeds.iter().map(|seed| id(*seed)).collect();
        conky_port::admit(&*cell, port, &identities).unwrap();
    }
    let life = serving(
        body,
        &cell,
        &[],
        answering::<B>(&["greet", "ask"], log, b"hi"),
    )
    .await;
    (cell, life)
}

pub async fn an_opener_the_port_does_not_admit<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = two_lists(body, &log, &[2], &[3]).await;
    let b = plain(body, 3, Settings::new()).await;
    let err = open_greet::<B>(&b, &cell, "greet", TEXT).await.unwrap_err();
    let Error::Refused { reason, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, Reason::Admit);
    let said = err.to_string();
    assert!(said.contains(&format!("admits only {}", id(2))), "{said}");
    assert!(said.contains(&id(3).to_text()), "{said}");
    assert!(said.contains("`admit` of `greet`"), "{said}");
    assert!(seen(&log).is_empty());
    // The same opener is let through where it is listed.
    let opened = open_greet::<B>(&b, &cell, "ask", TEXT).await.unwrap();
    opened.connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn an_input_with_no_list<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = two_lists(body, &log, &[], &[3]).await;
    let b = plain(body, 3, Settings::new()).await;
    let err = open_greet::<B>(&b, &cell, "greet", TEXT).await.unwrap_err();
    let Error::Refused { reason, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, Reason::Admit);
    assert!(err.to_string().contains("admits nobody"), "{err}");
    assert!(seen(&log).is_empty());
    stop::<B>(&cell, life).await;
}

pub async fn admitted_while_running<B: Body>(body: &B) {
    let log = Log::default();
    let (cell, life) = two_lists(body, &log, &[], &[3]).await;
    let b = plain(body, 3, Settings::new()).await;
    let Err(Error::Refused { reason, .. }) = open_greet::<B>(&b, &cell, "greet", TEXT).await else {
        panic!("the stream was not refused");
    };
    assert_eq!(reason, Reason::Admit);
    conky_port::admit(&*cell, "greet", &[id(3)]).unwrap();
    let mut opened = open_greet::<B>(&b, &cell, "greet", TEXT).await.unwrap();
    opened.stream.write(b"a").await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"hi");
    assert_eq!(seen(&log).len(), 1);
    opened.connection.close().await;
    stop::<B>(&cell, life).await;
}

pub async fn a_refusal_reported<B: Body>(body: &B) {
    let log = Log::default();
    let cell = made::<B>(1, "ada");
    conky_port::admit(&*cell, "greet", &[id(2)]).unwrap();
    conky_port::admit(&*cell, "ask", &[id(3)]).unwrap();
    let reported = Arc::new(std::sync::Mutex::new(Vec::new()));
    let report: conky_port::Report = {
        let reported = reported.clone();
        Arc::new(move |refusal| reported.lock().unwrap().push(refusal.clone()))
    };
    let life = conky_port::start_with(
        &*cell,
        Settings::new(),
        async |secret: &conky_link::Secret, settings: Settings| body.open(secret, settings).await,
        answering::<B>(&["greet", "ask"], &log, b"hi"),
        Some(report),
        Arc::new(|_, list| list),
    )
    .await
    .unwrap();
    let life = tokio::spawn(life);
    let b = plain(body, 3, Settings::new()).await;
    assert!(open_greet::<B>(&b, &cell, "greet", TEXT).await.is_err());
    assert_eq!(
        *reported.lock().unwrap(),
        [conky_port::Refusal {
            port: "greet".into(),
            opener: id(3),
            reason: Reason::Admit
        }]
    );
    stop::<B>(&cell, life).await;
}
