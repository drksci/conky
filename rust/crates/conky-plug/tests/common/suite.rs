use std::sync::{Arc, Mutex};

use conky_cell::Cell;
use conky_link::{Connection, Endpoint, Error as LinkError, StreamReader, StreamWriter};
use conky_plug::{Defaulted, Error, Filled, Plug, Plugs, Settings, Why, open_slot, plug, unplug};
use conky_port::{Answerers, Error as PortError, Incoming, Kind, Reason};

use super::*;

type Life = tokio::task::JoinHandle<()>;

fn lookups() -> Arc<Mutex<usize>> {
    Arc::new(Mutex::new(0))
}

fn plug_to(seed: u8, port: &str) -> Plug {
    Plug::new(id(seed), port).unwrap()
}

/// Writes `bytes` on the stream a plugged slot opened, finishes, reads the reply and closes.
/// Gives the plug that answered.
async fn send<C: Connection>(filled: Filled<C>, bytes: &[u8]) -> Plug {
    let Filled::Plugged { mut opened, plug } = filled else {
        panic!("the slot gave its default: {filled:?}");
    };
    opened.stream.write(bytes).await.unwrap();
    opened.stream.finish().await.unwrap();
    assert_eq!(opened.stream.read_to_end().await.unwrap(), b"ok");
    opened.connection.close().await;
    plug
}

fn defaulted<C: Connection>(filled: Filled<C>) -> Defaulted {
    match filled {
        Filled::Default(defaulted) => defaulted,
        Filled::Plugged { plug, .. } => panic!("the slot was filled by {plug}"),
    }
}

fn seen(log: &Log) -> Vec<Seen> {
    log.lock().unwrap().clone()
}

fn said(port: &str, opener: u8, bytes: &[u8]) -> Seen {
    Seen {
        port: port.into(),
        opener: id(opener),
        read: Ok(bytes.to_vec()),
    }
}

/// Opens `slot` of `cell` with a deadline a working test never reaches.
async fn open<E: Endpoint>(
    cell: &Cell<E>,
    slot: &str,
    settings: &Settings,
) -> conky_plug::Result<Filled<E::Connection>> {
    open_slot(cell, slot, settings, patience()).await
}

/// A source (seed 1, slot `next`) that admits nobody, and a consumer (seed 2, input `take`) that
/// admits the source, both running and noted in the directory.
async fn pair<B: Body>(
    body: &B,
    directory: &Directory,
    log: &Log,
) -> ((Arc<Cell<B::E>>, Life), (Arc<Cell<B::E>>, Life)) {
    let src = sender::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(body, &dst, &[1], recording::<B>("take", log)).await;
    directory.note(&*dst);
    ((src, src_life), (dst, dst_life))
}

pub async fn a_plugged_slot_is_opened<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    plug(&src, "next", &plug_to(2, "take")).unwrap();
    let settings = directory.settings(lookups());
    let answered = send(open(&src, "next", &settings).await.unwrap(), b"a").await;
    assert_eq!(answered.to_text(), format!("{}/take", id(2)));
    assert_eq!(seen(&log), [said("take", 1, b"a")]);
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn a_port_that_is_not_a_slot<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    // A cell with an input as well as a slot, so that an input can be named as a slot.
    let both = made::<B>(
        3,
        "both",
        &board(&[("greet", Kind::In, TEXT), ("next", Kind::Slot, TEXT)]),
    );
    let both_life = serving(body, &both, &[], Answerers::new()).await;
    plug(&both, "next", &plug_to(2, "take")).unwrap();
    let looked = lookups();
    let settings = directory.settings(looked.clone());
    for wrong in ["greet", "nxt"] {
        let err = open(&both, wrong, &settings).await.unwrap_err();
        assert_eq!(
            err,
            Error::NotASlot {
                port: wrong.into(),
                slots: vec!["slot0 next".into()]
            }
        );
    }
    // No dial was made, so no address was even asked for.
    assert_eq!(*looked.lock().unwrap(), 0);
    assert!(seen(&log).is_empty());
    stop::<B>(&both, both_life).await;
    stop::<B>(&dst, dst_life).await;
    stop::<B>(&src, src_life).await;
}

pub async fn a_stopped_cell<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    let stopped = sender::<B>(3, "sam");
    plug(&stopped, "next", &plug_to(2, "take")).unwrap();
    let looked = lookups();
    let err = open(&stopped, "next", &directory.settings(looked.clone()))
        .await
        .unwrap_err();
    assert_eq!(err, Error::Cell(conky_cell::Error::NotRunning));
    assert!(err.to_string().contains("start it"));
    assert_eq!(*looked.lock().unwrap(), 0);
    stop::<B>(&dst, dst_life).await;
    stop::<B>(&src, src_life).await;
}

pub async fn re_pointed_while_running<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    let other_log = Log::default();
    let other = taker::<B>(3, "other");
    let other_life = serving(body, &other, &[1], recording::<B>("take", &other_log)).await;
    directory.note(&*other);
    let settings = directory.settings(lookups());
    plug(&src, "next", &plug_to(2, "take")).unwrap();
    let Filled::Plugged {
        opened: mut first, ..
    } = open(&src, "next", &settings).await.unwrap()
    else {
        panic!("not plugged");
    };
    first.stream.write(b"x").await.unwrap();
    // Re-plugged with the first stream still open: the next open goes to the new cell.
    plug(&src, "next", &plug_to(3, "take")).unwrap();
    let answered = send(open(&src, "next", &settings).await.unwrap(), b"y").await;
    assert_eq!(answered, plug_to(3, "take"));
    assert_eq!(seen(&other_log), [said("take", 1, b"y")]);
    // The first stream still carries bytes to the cell it reached, until it is finished.
    first.stream.write(b"z").await.unwrap();
    first.stream.finish().await.unwrap();
    assert_eq!(first.stream.read_to_end().await.unwrap(), b"ok");
    assert_eq!(seen(&log), [said("take", 1, b"xz")]);
    first.connection.close().await;
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
    stop::<B>(&other, other_life).await;
}

pub async fn an_empty_slot_is_opened<B: Body>(body: &B) {
    let log = Log::default();
    let cell = made::<B>(1, "ada", &ada_board());
    let life = serving(body, &cell, &[], recording::<B>("greet", &log)).await;
    let looked = lookups();
    let settings = Directory::new().settings(looked.clone());
    let got = defaulted(open(&cell, "store", &settings).await.unwrap());
    assert_eq!(got.port, "store");
    assert_eq!(got.kind, Kind::Slot);
    assert_eq!(got.default, conky_plug::SlotDefault::None);
    assert_eq!((got.tried, got.why), (None, Why::Empty));
    assert_eq!(*looked.lock().unwrap(), 0);
    stop::<B>(&cell, life).await;
}

pub async fn a_plugged_cell_that_is_not_running<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    // The addresses of a cell that has stopped, where nothing listens now.
    let old = dst.addresses();
    stop::<B>(&dst, dst_life).await;
    plug(&src, "next", &plug_to(2, "take")).unwrap();
    let quick = std::time::Duration::from_millis(300);
    let asker = plain(body, 9, conky_link::Settings::new()).await;
    let link = asker
        .dial(id(2), &old, conky_port::LABEL, quick)
        .await
        .unwrap_err();
    assert!(
        matches!(link, LinkError::NothingAnswered { .. }),
        "{link:?}"
    );
    let settings = directory.settings_within(lookups(), quick);
    let got = defaulted(open(&src, "next", &settings).await.unwrap());
    assert_eq!(got.tried, Some(plug_to(2, "take")));
    let Why::Failed(PortError::Link(error)) = got.why else {
        panic!("not a link error: {:?}", got.why);
    };
    assert!(
        matches!(error, LinkError::NothingAnswered { .. }),
        "{error:?}"
    );
    stop::<B>(&src, src_life).await;
}

pub async fn a_plugged_port_of_another_type<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    let looks = board(&[("look", Kind::In, "image/png")]);
    let other = made::<B>(3, "other", &looks);
    let other_life = serving(body, &other, &[1], recording::<B>("look", &log)).await;
    directory.note(&*other);
    plug(&src, "next", &plug_to(3, "look")).unwrap();
    let got = defaulted(
        open(&src, "next", &directory.settings(lookups()))
            .await
            .unwrap(),
    );
    assert_eq!(got.tried, Some(plug_to(3, "look")));
    let Why::Failed(PortError::Refused {
        reason,
        board: given,
        ..
    }) = got.why
    else {
        panic!("not refused: {:?}", got.why);
    };
    assert_eq!((reason, given), (Reason::Type, looks));
    assert!(seen(&log).is_empty());
    stop::<B>(&src, src_life).await;
    stop::<B>(&other, other_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn a_plugged_cell_that_does_not_answer_in_time<B: Body>(body: &B) {
    let log = Log::default();
    let directory = Directory::new();
    let src = sender::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    // Started, and its life is not driven: nobody accepts.
    let dst = taker::<B>(2, "dst");
    admit_ports(&*dst, &[1]);
    let _undriven = conky_port::start(
        &dst,
        conky_link::Settings::new(),
        async |secret: &conky_link::Secret, settings: conky_link::Settings| {
            body.open(secret, settings).await
        },
        recording::<B>("take", &log),
    )
    .await
    .unwrap();
    directory.note(&*dst);
    plug(&src, "next", &plug_to(2, "take")).unwrap();
    let got = defaulted(
        open_slot(&src, "next", &directory.settings(lookups()), impatience())
            .await
            .unwrap(),
    );
    assert_eq!(got.tried, Some(plug_to(2, "take")));
    assert_eq!(got.why, Why::Failed(PortError::Link(LinkError::TimedOut)));
    stop::<B>(&src, src_life).await;
    dst.stop().await;
}

pub async fn the_default_settings<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    plug(&src, "next", &plug_to(2, "take")).unwrap();
    let settings = Settings::default();
    assert_eq!(settings.within(), std::time::Duration::from_secs(5));
    assert!(settings.addresses(id(2)).is_empty());
    let got = defaulted(open(&src, "next", &settings).await.unwrap());
    assert_eq!(got.tried, Some(plug_to(2, "take")));
    assert_eq!(got.why, Why::Failed(PortError::Link(LinkError::NoAddress)));
    assert!(seen(&log).is_empty());
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn known_over_a_link<B: Body>(body: &B) {
    let cell = made::<B>(1, "ada", &ada_board());
    let life = serving(body, &cell, &[2], Answerers::new()).await;
    plug(&cell, "clock", &plug_to(3, "tick")).unwrap();
    plug(&cell, "news", &plug_to(3, "take")).unwrap();
    let asker = plain(body, 2, conky_link::Settings::new()).await;
    let told = conky_cell::ask(
        &asker,
        conky_cell::Dial {
            identity: cell.identity(),
            addresses: &cell.addresses(),
            within: DIAL,
        },
        patience(),
    )
    .await
    .unwrap();
    let plugs = Plugs::of(&told).unwrap();
    assert_eq!(
        plugs.get("clock").unwrap().plug(),
        Some(&plug_to(3, "tick"))
    );
    assert_eq!(plugs.get("store").unwrap().plug(), None);
    assert_eq!(plugs.get("news").unwrap().plug(), Some(&plug_to(3, "take")));
    stop::<B>(&cell, life).await;
}

pub async fn an_error_about_a_slot<B: Body>(body: &B) {
    let _ = body;
    let mut ports = vec![("door", Kind::Wall, TEXT)];
    ports.extend([
        ("greet", Kind::In, TEXT),
        ("news", Kind::Out, TEXT),
        ("clock", Kind::Slot, "conky/instant/1"),
        ("store", Kind::Slot, TEXT),
    ]);
    let cell = made::<B>(1, "ada", &board(&ports));
    let err = plug(&cell, "clok", &plug_to(3, "tick")).unwrap_err();
    let line = err.to_string();
    assert!(!line.contains('\n'));
    assert!(line.contains("`clok`"));
    assert!(
        line.contains("out0 news")
            && line.contains("slot0 clock")
            && line.contains("slot1 store")
            && line.contains("wall0 door")
    );
    assert!(line.contains("plug one of the ports listed"));
    let looked = lookups();
    let err = open(&cell, "clok", &Directory::new().settings(looked))
        .await
        .unwrap_err();
    let line = err.to_string();
    assert!(line.contains("slot0 clock") && !line.contains("out0 news"));
    assert!(line.contains("plug or open one of the slots"));
}

pub async fn a_default_said_in_one_line<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    plug(&src, "next", &plug_to(2, "tik")).unwrap();
    let got = defaulted(
        open(&src, "next", &directory.settings(lookups()))
            .await
            .unwrap(),
    );
    let line = got.to_string();
    assert!(!line.contains('\n'));
    assert!(line.contains("`next`"));
    assert!(line.contains(&format!("{}/tik", id(2))));
    assert!(line.contains("`unknown`"));
    assert!(line.contains("re-plug the slot to a port the other cell's board lists"));
    assert!(line.contains("in0 take in text/plain"));
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn no_address_in_the_description<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let ((src, src_life), (dst, dst_life)) = pair(body, &directory, &log).await;
    plug(&src, "next", &plug_to(2, "take")).unwrap();
    let text = src.description().to_text();
    for address in dst.addresses() {
        assert!(
            !text.contains(&address.to_string()),
            "{address} is in {text}"
        );
    }
    assert!(text.contains(&id(2).to_string()));
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

/// Reads what arrives at `take`, and passes it on through the cell's own slot `next`.
async fn pass_on<E: Endpoint>(
    incoming: Incoming<<E::Connection as Connection>::Stream>,
    cell: Arc<Cell<E>>,
    settings: Settings,
) {
    let Incoming { stream, .. } = incoming;
    let (mut reader, mut writer) = stream.split();
    let Ok(bytes) = reader.read_to_end().await else {
        return;
    };
    let said = if let Ok(Filled::Plugged { mut opened, .. }) =
        open_slot(&*cell, "next", &settings, patience()).await
    {
        opened.stream.write(&bytes).await.unwrap();
        opened.stream.finish().await.unwrap();
        let said = opened.stream.read_to_end().await.unwrap();
        opened.connection.close().await;
        said
    } else {
        b"lost".to_vec()
    };
    let _ = writer.write(&said).await;
    let _ = writer.finish().await;
}

/// The middleman: put between a source and a consumer by two plugs, and taken out again by a
/// replug and an unplug, with the consumer's description the same bytes throughout.
pub async fn the_middleman<B: Body>(body: &B) {
    let (directory, log) = (Directory::new(), Log::default());
    let settings = directory.settings(lookups());
    let src = sender::<B>(1, "src");
    let dst = taker::<B>(3, "dst");
    let mid = made::<B>(
        2,
        "mid",
        &board(&[("take", Kind::In, TEXT), ("next", Kind::Slot, TEXT)]),
    );
    let passing = {
        let (cell, settings) = (mid.clone(), settings.clone());
        Answerers::new().at("take", move |incoming| {
            pass_on(incoming, cell.clone(), settings.clone())
        })
    };
    let lives = [
        serving(body, &src, &[2, 3], Answerers::new()).await,
        serving(body, &mid, &[1, 3], passing).await,
        serving(body, &dst, &[1, 2], recording::<B>("take", &log)).await,
    ];
    for cell in [&src, &mid, &dst] {
        directory.note(&**cell);
    }
    let (dst_start, src_start) = (dst.description().to_text(), src.description().to_text());

    plug(&src, "next", &plug_to(3, "take")).unwrap();
    let src_plugged = src.description().to_text();
    send(open(&src, "next", &settings).await.unwrap(), b"a").await;

    plug(&mid, "next", &plug_to(3, "take")).unwrap();
    plug(&src, "next", &plug_to(2, "take")).unwrap();
    send(open(&src, "next", &settings).await.unwrap(), b"b").await;

    plug(&src, "next", &plug_to(3, "take")).unwrap();
    unplug(&mid, "next").unwrap();
    send(open(&src, "next", &settings).await.unwrap(), b"c").await;

    assert_eq!(
        seen(&log),
        [
            said("take", 1, b"a"),
            said("take", 2, b"b"),
            said("take", 1, b"c")
        ]
    );
    assert_eq!(dst.description().to_text(), dst_start);
    let line = format!(
        "  plug: {}\n",
        conky_cell::frontmatter::write_value(&format!("{}/take", id(3)))
    );
    assert_eq!(
        src_plugged,
        format!("{}{line}---\n", src_start.strip_suffix("---\n").unwrap())
    );
    assert_eq!(src.description().to_text(), src_plugged);
    for (cell, life) in [&src, &mid, &dst].into_iter().zip(lives) {
        stop::<B>(cell, life).await;
    }
}
