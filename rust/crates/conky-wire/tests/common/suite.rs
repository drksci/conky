use std::sync::{Arc, Mutex};

use conky_cell::{Cell, Home, MemoryHome};
use conky_link::{Connection, Error as LinkError, StreamReader, StreamWriter};
use conky_plug::{Defaulted, Settings, Why, plug, unplug};
use conky_port::{Error as PortError, Kind, Reason as PortReason};
use conky_wire::{Error, Hop, MAX_BODY, Message, Reason, Wired, open};

use super::*;

type Life = tokio::task::JoinHandle<()>;

pub const SRC_SECRET: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
pub const DST_SECRET: &str = "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb";
pub const SRC_IDENTITY: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
pub const DST_IDENTITY: &str = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";

fn lookups() -> Arc<Mutex<usize>> {
    Arc::new(Mutex::new(0))
}

pub fn hex(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

/// The hop of a message sent from `src` (seed 1) to `take` of the cell with this seed.
fn hop_to(seed: u8) -> Hop {
    Hop {
        from: plug_to(1, "news"),
        to: plug_to(seed, "take"),
    }
}

fn defaulted<C: Connection>(wired: Wired<C>) -> Defaulted {
    match wired {
        Wired::Default(defaulted) => defaulted,
        Wired::Open(_, plug) => panic!("the wire was opened to {plug}"),
    }
}

/// A source (seed 1, output `news`) that admits nobody, plugged to a consumer (seed 2, input
/// `take`) that admits the source and takes its streams as wires. Both are running and the
/// consumer is noted in the directory.
struct Rig<B: Body> {
    src: Arc<Cell<B::E>>,
    src_life: Life,
    dst: Arc<Cell<B::E>>,
    dst_life: Life,
    events: Events,
    directory: Directory,
    settings: Settings,
}

impl<B: Body> Rig<B> {
    async fn new(body: &B) -> Self {
        let directory = Directory::new();
        let (to, events) = channel();
        let src = source::<B>(1, "src");
        let src_life = serving(body, &src, &[], Answerers::new()).await;
        let dst = taker::<B>(2, "dst");
        let dst_life = serving(body, &dst, &[1, 9], wire_taker::<B>("take", id(2), &to)).await;
        directory.note(&*dst);
        plug(&*src, "news", &plug_to(2, "take")).unwrap();
        let settings = directory.settings(lookups());
        Self {
            src,
            src_life,
            dst,
            dst_life,
            events,
            directory,
            settings,
        }
    }

    async fn stop(self) {
        stop::<B>(&self.src, self.src_life).await;
        stop::<B>(&self.dst, self.dst_life).await;
    }
}

pub async fn a_wire_is_opened<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, answered) = wire_of(&*rig.src, &rig.settings).await;
    assert_eq!(answered.to_text(), format!("{}/take", id(2)));
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    // The cell checked the first line `take text/plain` against its board before it said `ok`,
    // so a message that arrives came on a stream opened to that port with that type.
    let Event::Got(message) = next(&mut rig.events).await else {
        panic!("no message");
    };
    assert_eq!(message.body(), b"a");
    sender.finish(patience()).await.unwrap();
    rig.stop().await;
}

pub async fn a_port_that_is_not_an_output<B: Body>(body: &B) {
    let directory = Directory::new();
    let both = made::<B>(
        3,
        "both",
        &board(&[
            ("greet", Kind::In, TEXT),
            ("news", Kind::Out, TEXT),
            ("clock", Kind::Slot, "conky/instant/1"),
        ]),
    );
    let life = serving(body, &both, &[], Answerers::new()).await;
    plug(&*both, "news", &plug_to(2, "take")).unwrap();
    let looked = lookups();
    let settings = directory.settings(looked.clone());
    for wrong in ["greet", "clock", "nws"] {
        let err = open(&*both, wrong, &settings, patience())
            .await
            .unwrap_err();
        assert_eq!(
            err,
            Error::NotAnOutput {
                port: wrong.into(),
                outputs: vec!["out0 news".into()]
            }
        );
    }
    // No dial was made, so no address was even asked for.
    assert_eq!(*looked.lock().unwrap(), 0);
    stop::<B>(&both, life).await;
}

pub async fn a_stopped_cell<B: Body>(body: &B) {
    let _ = body;
    let looked = lookups();
    let stopped = source::<B>(3, "sam");
    plug(&*stopped, "news", &plug_to(2, "take")).unwrap();
    let settings = Directory::new().settings(looked.clone());
    let err = open(&*stopped, "news", &settings, patience())
        .await
        .unwrap_err();
    assert_eq!(err, Error::Cell(conky_cell::Error::NotRunning));
    assert!(err.to_string().contains("start it"));
    assert_eq!(*looked.lock().unwrap(), 0);
}

pub async fn an_empty_output<B: Body>(body: &B) {
    let looked = lookups();
    let cell = source::<B>(1, "src");
    let life = serving(body, &cell, &[], Answerers::new()).await;
    let settings = Directory::new().settings(looked.clone());
    let got = defaulted(open(&*cell, "news", &settings, patience()).await.unwrap());
    assert_eq!((got.port.as_str(), got.kind), ("news", Kind::Out));
    assert_eq!(got.default, conky_plug::SlotDefault::None);
    assert_eq!((got.tried, got.why), (None, Why::Empty));
    assert_eq!(*looked.lock().unwrap(), 0);
    stop::<B>(&cell, life).await;
}

pub async fn a_plugged_port_of_another_type<B: Body>(body: &B) {
    let directory = Directory::new();
    let log = Log::default();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let looks = board(&[("look", Kind::In, "image/png")]);
    let other = made::<B>(3, "other", &looks);
    let other_life = serving(body, &other, &[1], replying::<B>("look", &log, b"done\n")).await;
    directory.note(&*other);
    plug(&*src, "news", &plug_to(3, "look")).unwrap();
    let settings = directory.settings(lookups());
    let got = defaulted(open(&*src, "news", &settings, patience()).await.unwrap());
    assert_eq!(got.tried, Some(plug_to(3, "look")));
    let Why::Failed(PortError::Refused {
        reason,
        board: given,
        ..
    }) = got.why
    else {
        panic!("not refused: {:?}", got.why);
    };
    assert_eq!((reason, given), (PortReason::Type, looks));
    assert!(log.lock().unwrap().is_empty());
    stop::<B>(&src, src_life).await;
    stop::<B>(&other, other_life).await;
}

pub async fn the_default_settings<B: Body>(body: &B) {
    let rig = Rig::new(body).await;
    let settings = Settings::default();
    assert_eq!(settings.within(), std::time::Duration::from_secs(5));
    let got = defaulted(
        open(&*rig.src, "news", &settings, patience())
            .await
            .unwrap(),
    );
    assert_eq!(got.tried, Some(plug_to(2, "take")));
    assert_eq!(got.why, Why::Failed(PortError::Link(LinkError::NoAddress)));
    rig.stop().await;
}

pub async fn a_wire_writes_nothing<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let (src_home, dst_home) = (MemoryHome::new(), MemoryHome::new());
    let src = made_in::<B>(
        src_home.clone(),
        1,
        "src",
        &board(&[("news", Kind::Out, TEXT)]),
    );
    let dst = made_in::<B>(
        dst_home.clone(),
        2,
        "dst",
        &board(&[("take", Kind::In, TEXT)]),
    );
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst_life = serving(body, &dst, &[1], wire_taker::<B>("take", id(2), &to)).await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let held = |cell: &Cell<B::E>, home: &MemoryHome| {
        (
            cell.description().to_text(),
            home.give().unwrap().1.to_text(),
        )
    };
    let before = (held(&src, &src_home), held(&dst, &dst_home));
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    for body in [b"a".as_slice(), b"b", b"c"] {
        sender.send(Message::new(body.to_vec())).await.unwrap();
    }
    sender.finish(patience()).await.unwrap();
    for _ in 0..3 {
        assert!(matches!(next(&mut events).await, Event::Got(_)));
    }
    assert_eq!(next(&mut events).await, Event::End);
    assert_eq!(before, (held(&src, &src_home), held(&dst, &dst_home)));
    assert_eq!(before.0.0, before.0.1);
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn received_at_an_input<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    let Event::Got(message) = next(&mut rig.events).await else {
        panic!("no message");
    };
    assert_eq!(message.body(), b"a");
    sender.finish(patience()).await.unwrap();
    rig.stop().await;
}

/// The cells of the spec, made with the secrets that give them these identities: a source with
/// the output `news` and a destination with the input `take`, which admits the source.
async fn spec_cells<B: Body>(
    body: &B,
    answerers: Answerers<B::E>,
) -> (Arc<Cell<B::E>>, Life, Arc<Cell<B::E>>, Life, Settings) {
    let directory = Directory::new();
    let make = |name, secret, port, kind| {
        Arc::new(
            conky_port::make(
                MemoryHome::new(),
                name,
                hex(secret),
                &board(&[(port, kind, TEXT)]),
                "",
            )
            .unwrap(),
        )
    };
    let src = make("ada", SRC_SECRET, "news", Kind::Out);
    let dst = make("dst", DST_SECRET, "take", Kind::In);
    assert_eq!(src.identity().to_text(), SRC_IDENTITY);
    assert_eq!(dst.identity().to_text(), DST_IDENTITY);
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst_life = serving_admitting(body, &dst, &[src.identity()], answerers).await;
    directory.note(&*dst);
    plug(
        &*src,
        "news",
        &conky_plug::Plug::new(dst.identity(), "take").unwrap(),
    )
    .unwrap();
    let settings = directory.settings(lookups());
    (src, src_life, dst, dst_life, settings)
}

/// The bytes the answerer at `take` reads after the first line, from a wire that sends `bodies`.
async fn on_the_stream<B: Body>(body: &B, bodies: &[Vec<u8>]) -> Vec<u8> {
    let log = Log::default();
    let (src, src_life, dst, dst_life, settings) =
        spec_cells(body, replying::<B>("take", &log, b"done\n")).await;
    let (mut sender, _) = wire_of(&*src, &settings).await;
    for body in bodies {
        sender.send(Message::new(body.clone())).await.unwrap();
    }
    sender.finish(patience()).await.unwrap();
    let seen = log.lock().unwrap().clone();
    let [one] = seen.as_slice() else {
        panic!("{seen:?}");
    };
    assert_eq!(one.port, "take");
    assert_eq!(one.opener, src.identity());
    let bytes = one.read.clone().unwrap();
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
    bytes
}

pub async fn a_message_on_the_stream<B: Body>(body: &B) {
    let bytes = on_the_stream(body, &[b"hello".to_vec()]).await;
    let expected = format!("message 1 5\n{SRC_IDENTITY}/news {DST_IDENTITY}/take\nhello");
    assert_eq!(String::from_utf8(bytes).unwrap(), expected);
}

pub async fn an_empty_body<B: Body>(body: &B) {
    let bytes = on_the_stream(body, &[Vec::new()]).await;
    let expected = format!("message 1 0\n{SRC_IDENTITY}/news {DST_IDENTITY}/take\n");
    assert_eq!(String::from_utf8(bytes).unwrap(), expected);
}

pub async fn a_body_that_is_too_long<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    let err = sender
        .send(Message::new(vec![0u8; MAX_BODY + 1]))
        .await
        .unwrap_err();
    assert_eq!(
        err,
        Error::TooLong {
            given: MAX_BODY + 1
        }
    );
    let line = err.to_string();
    assert!(!line.contains('\n') && line.contains("1,048,576"));
    assert!(line.contains("send the body in parts, or open a slot"));
    // Nothing was written and the wire is open: the next message is the first the other end gets.
    sender.send(Message::new(b"ok".to_vec())).await.unwrap();
    sender.finish(patience()).await.unwrap();
    let Event::Got(message) = next(&mut rig.events).await else {
        panic!("no message");
    };
    assert_eq!(message.body(), b"ok");
    assert_eq!(next(&mut rig.events).await, Event::End);
    rig.stop().await;
}

pub async fn an_error_about_an_output<B: Body>(body: &B) {
    let directory = Directory::new();
    let log = Log::default();
    let cell = made::<B>(
        1,
        "ada",
        &board(&[
            ("greet", Kind::In, TEXT),
            ("news", Kind::Out, TEXT),
            ("olds", Kind::Out, TEXT),
        ]),
    );
    let life = serving(body, &cell, &[], Answerers::new()).await;
    let settings = directory.settings(lookups());
    let err = open(&*cell, "nws", &settings, patience())
        .await
        .unwrap_err();
    let line = err.to_string();
    assert!(!line.contains('\n') && line.contains("`nws`"));
    assert!(line.contains("out0 news") && line.contains("out1 olds"));
    assert!(!line.contains("greet"));
    assert!(line.contains("open a wire on one of the outputs"));
    // A default given in place of a wire is one line too.
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(body, &dst, &[1], replying::<B>("take", &log, b"done\n")).await;
    directory.note(&*dst);
    plug(&*cell, "news", &plug_to(2, "tik")).unwrap();
    let got = defaulted(open(&*cell, "news", &settings, patience()).await.unwrap());
    let line = got.to_string();
    assert!(!line.contains('\n') && line.contains("`news`"));
    assert!(line.contains(&format!("{}/tik", id(2))) && line.contains("`unknown`"));
    assert!(line.contains("re-plug the output to a port the other cell's board lists"));
    let empty = defaulted(open(&*cell, "olds", &settings, patience()).await.unwrap()).to_string();
    assert!(!empty.contains('\n') && empty.contains("the output `olds` is empty"));
    stop::<B>(&cell, life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn one_hop<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    let Event::Got(message) = next(&mut rig.events).await else {
        panic!("no message");
    };
    assert_eq!(message.hops(), [hop_to(2)]);
    sender.finish(patience()).await.unwrap();
    rig.stop().await;
}

pub async fn hops_through_a_middle_cell<B: Body>(body: &B) {
    let directory = Directory::new();
    let settings = directory.settings(lookups());
    let (mid_to, mut mid_events) = channel();
    let (to, mut events) = channel();
    let src = source::<B>(1, "src");
    let mid = middle::<B>(2, "mid");
    let dst = taker::<B>(3, "dst");
    let lives = [
        serving(body, &src, &[], Answerers::new()).await,
        serving(body, &mid, &[1], passing(&mid, &settings, &mid_to)).await,
        serving(body, &dst, &[2], wire_taker::<B>("take", id(3), &to)).await,
    ];
    for cell in [&src, &mid, &dst] {
        directory.note(&**cell);
    }
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    plug(&*mid, "news", &plug_to(3, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &settings).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    sender.finish(patience()).await.unwrap();
    let Event::Got(message) = next(&mut events).await else {
        panic!("no message");
    };
    assert_eq!(message.body(), b"a");
    assert_eq!(
        message.hops(),
        [
            hop_to(2),
            Hop {
                from: plug_to(2, "news"),
                to: plug_to(3, "take")
            }
        ]
    );
    // The middle cell saw it with the one hop it arrived with.
    let Event::Got(seen) = next(&mut mid_events).await else {
        panic!("no message");
    };
    assert_eq!(seen.hops(), [hop_to(2)]);
    assert_eq!(next(&mut events).await, Event::End);
    for (cell, life) in [&src, &mid, &dst].into_iter().zip(lives) {
        stop::<B>(cell, life).await;
    }
}

/// An admitted bare endpoint opens `take` of the consumer and writes `bytes`; the answer to the
/// end is given with the event the answerer saw.
async fn written<B: Body>(
    body: &B,
    rig: &mut Rig<B>,
    bytes: &[u8],
    finish: bool,
) -> (String, Event) {
    let (endpoint, mut opened) = raw(body, 9, &*rig.dst).await;
    opened.stream.write(bytes).await.unwrap();
    if finish {
        opened.stream.finish().await.unwrap();
    }
    let said = String::from_utf8(opened.stream.read_to_end().await.unwrap()).unwrap();
    let event = next(&mut rig.events).await;
    opened.connection.close().await;
    drop(endpoint);
    (said, event)
}

fn refusal(event: &Event, reason: Reason) -> String {
    let Event::Failed(Error::Refused { reason: got, .. }) = event else {
        panic!("not refused: {event:?}");
    };
    assert_eq!(*got, reason);
    let Event::Failed(err) = event else {
        unreachable!()
    };
    let line = err.to_string();
    assert!(!line.contains('\n'));
    line
}

pub async fn a_last_hop_from_someone_else<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let hop = (plug_to(5, "news"), plug_to(2, "take"));
    let (said, event) = written(body, &mut rig, &framed(&[hop], b"x"), true).await;
    assert_eq!(said, "refused: route\n");
    let line = refusal(&event, Reason::Route);
    assert!(line.contains("the last hop does not run from the opener to `take`"));
    rig.stop().await;
}

pub async fn a_last_hop_to_another_port<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let hop = (plug_to(9, "news"), plug_to(2, "other"));
    let (said, event) = written(body, &mut rig, &framed(&[hop], b"x"), true).await;
    assert_eq!(said, "refused: route\n");
    refusal(&event, Reason::Route);
    // A last hop to another cell is refused the same way.
    let hop = (plug_to(9, "news"), plug_to(3, "take"));
    let (said, event) = written(body, &mut rig, &framed(&[hop], b"x"), true).await;
    assert_eq!(said, "refused: route\n");
    refusal(&event, Reason::Route);
    rig.stop().await;
}

pub async fn a_message_with_no_hops<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (said, event) = written(body, &mut rig, b"message 0 1\nx", true).await;
    assert_eq!(said, "refused: route\n");
    refusal(&event, Reason::Route);
    rig.stop().await;
}

pub async fn a_loop_is_stopped<B: Body>(body: &B) {
    let directory = Directory::new();
    let settings = directory.settings(lookups());
    let (to, mut events) = channel();
    let ping = middle::<B>(1, "ping");
    let pong = middle::<B>(2, "pong");
    let lives = [
        serving(body, &ping, &[2], passing(&ping, &settings, &to)).await,
        serving(body, &pong, &[1], passing(&pong, &settings, &to)).await,
    ];
    directory.note(&*ping);
    directory.note(&*pong);
    plug(&*ping, "news", &plug_to(2, "take")).unwrap();
    plug(&*pong, "news", &plug_to(1, "take")).unwrap();
    let (mut sender, _) = wire_of(&*ping, &settings).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    for crossed in 1..=16 {
        let Event::Got(message) = next(&mut events).await else {
            panic!("no message at hop {crossed}");
        };
        assert_eq!(message.body(), b"a");
        assert_eq!(message.hops().len(), crossed);
    }
    let Event::NotPassed(err) = next(&mut events).await else {
        panic!("the 17th crossing was not refused");
    };
    assert_eq!(
        err,
        Error::TooManyHops {
            output: "news".into()
        }
    );
    let line = err.to_string();
    assert!(!line.contains('\n') && line.contains("16 hops") && line.contains("`news`"));
    sender.finish(patience()).await.unwrap();
    for (cell, life) in [&ping, &pong].into_iter().zip(lives) {
        stop::<B>(cell, life).await;
    }
}

pub async fn a_head_that_is_not_one<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    for bytes in [
        b"message 01 5\n".to_vec(),
        b"msg 1 5\n".to_vec(),
        "x".repeat(33).into_bytes(),
        b"message 1 5\nnot plugs\nhello".to_vec(),
    ] {
        let (said, event) = written(body, &mut rig, &bytes, false).await;
        assert_eq!(said, "refused: malformed\n", "{bytes:?}");
        refusal(&event, Reason::Malformed);
    }
    rig.stop().await;
}

pub async fn too_many_hops_declared<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (said, event) = written(body, &mut rig, b"message 17 1\n", false).await;
    assert_eq!(said, "refused: hops\n");
    refusal(&event, Reason::Hops);
    rig.stop().await;
}

pub async fn too_large_a_body_declared<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (said, event) = written(body, &mut rig, b"message 1 1048577\n", false).await;
    assert_eq!(said, "refused: size\n");
    refusal(&event, Reason::Size);
    rig.stop().await;
}

pub async fn a_refusal_said_in_one_line<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (_, event) = written(body, &mut rig, b"message 1 1048577\n", false).await;
    let line = refusal(&event, Reason::Size);
    assert!(line.contains("`size`") && line.contains("1,048,576"));
    assert!(line.contains("send the body in parts or open a slot"));
    rig.stop().await;
}

pub async fn the_stream_ends_inside_a_message<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let mut bytes = framed(&[(plug_to(9, "news"), plug_to(2, "take"))], b"hello");
    bytes.truncate(bytes.len() - 2);
    assert!(bytes.ends_with(b"hel"));
    let (said, event) = written(body, &mut rig, &bytes, true).await;
    assert_eq!(said, "refused: malformed\n");
    let line = refusal(&event, Reason::Malformed);
    assert!(line.contains("the stream ended inside a message"));
    rig.stop().await;
}

pub async fn three_messages_in_order<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    for body in [b"a".as_slice(), b"", b"c"] {
        sender.send(Message::new(body.to_vec())).await.unwrap();
    }
    sender.finish(patience()).await.unwrap();
    for expected in [b"a".as_slice(), b"", b"c"] {
        let Event::Got(message) = next(&mut rig.events).await else {
            panic!("no message");
        };
        assert_eq!(message.body(), expected);
        assert_eq!(message.hops(), [hop_to(2)]);
    }
    assert_eq!(next(&mut rig.events).await, Event::End);
    rig.stop().await;
}

pub async fn a_megabyte_message<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    sender.send(Message::new(pattern(MAX_BODY))).await.unwrap();
    sender.finish(patience()).await.unwrap();
    let Event::Got(message) = next(&mut rig.events).await else {
        panic!("no message");
    };
    assert!(message.body() == pattern(MAX_BODY).as_slice());
    assert_eq!(next(&mut rig.events).await, Event::End);
    rig.stop().await;
}

pub async fn finished_and_read<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    for body in [b"a", b"b", b"c"] {
        sender.send(Message::new(body.to_vec())).await.unwrap();
    }
    sender.finish(patience()).await.unwrap();
    for _ in 0..3 {
        assert!(matches!(next(&mut rig.events).await, Event::Got(_)));
    }
    assert_eq!(next(&mut rig.events).await, Event::End);
    rig.stop().await;
}

pub async fn finished_and_refused<B: Body>(body: &B) {
    let directory = Directory::new();
    let log = Log::default();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(
        body,
        &dst,
        &[1],
        replying::<B>("take", &log, b"refused: route\n"),
    )
    .await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    let err = sender.finish(patience()).await.unwrap_err();
    let Error::Refused { reason, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, Reason::Route);
    assert!(err.to_string().contains("`route`"));
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn finished_and_not_answered<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(body, &dst, &[1], holding::<B>("take", id(2), &to)).await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    assert!(matches!(next(&mut events).await, Event::Got(_)));
    let err = sender.finish(impatience()).await.unwrap_err();
    assert_eq!(err, Error::Link(LinkError::TimedOut));
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn the_opener_closes_without_finishing<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    let Event::Got(message) = next(&mut rig.events).await else {
        panic!("no message");
    };
    assert_eq!(message.body(), b"a");
    sender.close().await;
    let Event::Failed(Error::Link(_)) = next(&mut rig.events).await else {
        panic!("the end, or no link error, after a close without a finish");
    };
    rig.stop().await;
}

pub async fn re_pointed_while_a_wire_is_open<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let (other_to, mut other_events) = channel();
    let other = taker::<B>(3, "other");
    let other_life = serving(
        body,
        &other,
        &[1],
        wire_taker::<B>("take", id(3), &other_to),
    )
    .await;
    rig.directory.note(&*other);
    let (mut first, answered) = wire_of(&*rig.src, &rig.settings).await;
    assert_eq!(answered, plug_to(2, "take"));
    plug(&*rig.src, "news", &plug_to(3, "take")).unwrap();
    first.send(Message::new(b"a".to_vec())).await.unwrap();
    first.finish(patience()).await.unwrap();
    let (mut second, answered) = wire_of(&*rig.src, &rig.settings).await;
    assert_eq!(answered, plug_to(3, "take"));
    second.send(Message::new(b"b".to_vec())).await.unwrap();
    second.finish(patience()).await.unwrap();
    let Event::Got(a) = next(&mut rig.events).await else {
        panic!("no message");
    };
    assert_eq!(
        (a.body(), a.hops()),
        (b"a".as_slice(), [hop_to(2)].as_slice())
    );
    let Event::Got(b) = next(&mut other_events).await else {
        panic!("no message");
    };
    assert_eq!(
        (b.body(), b.hops()),
        (b"b".as_slice(), [hop_to(3)].as_slice())
    );
    // Unplugged, the next open gives the default.
    unplug(&*rig.src, "news").unwrap();
    let got = defaulted(
        open(&*rig.src, "news", &rig.settings, patience())
            .await
            .unwrap(),
    );
    assert_eq!(got.why, Why::Empty);
    stop::<B>(&other, other_life).await;
    rig.stop().await;
}

pub async fn the_exit_test<B: Body>(body: &B) {
    let mut rig = Rig::new(body).await;
    let big = pattern(MAX_BODY);
    let (mut sender, _) = wire_of(&*rig.src, &rig.settings).await;
    for body in [b"a".to_vec(), Vec::new(), big.clone()] {
        sender.send(Message::new(body)).await.unwrap();
    }
    sender.finish(patience()).await.unwrap();
    for expected in [b"a".to_vec(), Vec::new(), big] {
        let Event::Got(message) = next(&mut rig.events).await else {
            panic!("no message");
        };
        assert!(message.body() == expected.as_slice());
        assert_eq!(message.hops(), [hop_to(2)]);
    }
    assert_eq!(next(&mut rig.events).await, Event::End);
    rig.stop().await;
}

/// A cell with one wall port `door` of text, started and admitting the seeds at it.
async fn gatehouse<B: Body>(
    body: &B,
    seed: u8,
    admit: &[u8],
    answerers: Answerers<B::E>,
) -> (Arc<Cell<B::E>>, Life) {
    let hall = made::<B>(seed, "hall", &board(&[("door", Kind::Wall, TEXT)]));
    let life = serving(body, &hall, admit, answerers).await;
    (hall, life)
}

pub async fn a_wire_from_a_wall_port<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let (hall, hall_life) = gatehouse(body, 1, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(body, &dst, &[1], wire_taker::<B>("take", id(2), &to)).await;
    directory.note(&*dst);
    plug(&*hall, "door", &plug_to(2, "take")).unwrap();
    let settings = directory.settings(lookups());
    let wired = open(&*hall, "door", &settings, patience()).await.unwrap();
    let Wired::Open(mut sender, answered) = wired else {
        panic!("the wall port gave its default");
    };
    assert_eq!(answered, plug_to(2, "take"));
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    let Event::Got(message) = next(&mut events).await else {
        panic!("no message");
    };
    assert_eq!(
        message.hops(),
        [Hop {
            from: plug_to(1, "door"),
            to: plug_to(2, "take"),
        }]
    );
    sender.finish(patience()).await.unwrap();
    stop::<B>(&hall, hall_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn a_wire_to_a_wall_port<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let src = source::<B>(2, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let (hall, hall_life) = gatehouse(body, 1, &[2], wire_taker::<B>("door", id(1), &to)).await;
    directory.note(&*hall);
    plug(&*src, "news", &plug_to(1, "door")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    let Event::Got(message) = next(&mut events).await else {
        panic!("no message");
    };
    assert_eq!(
        message.hops(),
        [Hop {
            from: plug_to(2, "news"),
            to: plug_to(1, "door"),
        }]
    );
    sender.finish(patience()).await.unwrap();
    stop::<B>(&src, src_life).await;
    stop::<B>(&hall, hall_life).await;
}

pub async fn an_empty_wall_port<B: Body>(body: &B) {
    let looked = lookups();
    let (hall, life) = gatehouse(body, 1, &[], Answerers::new()).await;
    let settings = Directory::new().settings(looked.clone());
    let got = defaulted(open(&*hall, "door", &settings, patience()).await.unwrap());
    assert_eq!((got.port.as_str(), got.kind), ("door", Kind::Wall));
    assert_eq!(got.default, conky_plug::SlotDefault::None);
    assert!(got.to_string().contains("the wall port `door` is empty"));
    assert_eq!((got.tried, got.why), (None, Why::Empty));
    assert_eq!(*looked.lock().unwrap(), 0);
    // A wall port is listed in the error about a port that is not one.
    let err = open(&*hall, "dor", &settings, patience())
        .await
        .unwrap_err();
    assert_eq!(
        err,
        Error::NotAnOutput {
            port: "dor".into(),
            outputs: vec!["wall0 door".into()]
        }
    );
    stop::<B>(&hall, life).await;
}

pub async fn refused_at_a_wall<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(
        body,
        &dst,
        &[1],
        refusing::<B>("take", id(2), 0, Reason::Wall, &to),
    )
    .await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    assert!(matches!(next(&mut events).await, Event::Failed(_)));
    let _ = sender.send(Message::new(b"a".to_vec())).await;
    let err = sender.finish(patience()).await.unwrap_err();
    let Error::Refused { reason, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, Reason::Wall);
    let line = err.to_string();
    assert!(!line.contains('\n') && line.contains("`wall`"));
    assert!(line.contains("ask the holder to admit the sender at that socket"));
    assert!(line.contains("what lies beyond it"));
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn refused_by_a_room<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(
        body,
        &dst,
        &[1],
        refusing::<B>("take", id(2), 1, Reason::Room, &to),
    )
    .await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    assert!(matches!(next(&mut events).await, Event::Got(_)));
    let err = sender.finish(patience()).await.unwrap_err();
    let Error::Refused { reason, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, Reason::Room);
    let line = err.to_string();
    assert!(!line.contains('\n') && line.contains("`room`"));
    assert!(
        line.contains("the program half of the receiving cell refused the message or was stopped")
    );
    assert!(line.contains("read the report of the cell that started it"));
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn refused_after_a_message<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(
        body,
        &dst,
        &[1],
        refusing::<B>("take", id(2), 1, Reason::Hops, &to),
    )
    .await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    assert!(matches!(next(&mut events).await, Event::Got(_)));
    let Event::Failed(Error::Refused { reason, .. }) = next(&mut events).await else {
        panic!("not refused");
    };
    assert_eq!(reason, Reason::Hops);
    let _ = sender.send(Message::new(b"b".to_vec())).await;
    let err = sender.finish(patience()).await.unwrap_err();
    let Error::Refused { reason, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, Reason::Hops);
    // Nothing more was read: the second message never reached the answerer.
    assert!(events.try_recv().is_err());
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn done_held_back_then_written<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let dst_life = serving(body, &dst, &[1], ending::<B>("take", id(2), None, &to)).await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    assert!(matches!(next(&mut events).await, Event::Got(_)));
    sender.finish(patience()).await.unwrap();
    assert_eq!(next(&mut events).await, Event::End);
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}

pub async fn done_held_back_then_refused<B: Body>(body: &B) {
    let directory = Directory::new();
    let (to, mut events) = channel();
    let src = source::<B>(1, "src");
    let src_life = serving(body, &src, &[], Answerers::new()).await;
    let dst = taker::<B>(2, "dst");
    let refuse = Some(Reason::Wall);
    let dst_life = serving(body, &dst, &[1], ending::<B>("take", id(2), refuse, &to)).await;
    directory.note(&*dst);
    plug(&*src, "news", &plug_to(2, "take")).unwrap();
    let (mut sender, _) = wire_of(&*src, &directory.settings(lookups())).await;
    sender.send(Message::new(b"a".to_vec())).await.unwrap();
    assert!(matches!(next(&mut events).await, Event::Got(_)));
    let err = sender.finish(patience()).await.unwrap_err();
    let Error::Refused { reason, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, Reason::Wall);
    assert_eq!(next(&mut events).await, Event::End);
    stop::<B>(&src, src_life).await;
    stop::<B>(&dst, dst_life).await;
}
