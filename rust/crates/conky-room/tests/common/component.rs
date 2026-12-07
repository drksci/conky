//! The scenarios of `specs/room/spec.md` that need the engine: a program half run as a component,
//! each written once over the link's `Endpoint`. The name of a test is the name of its scenario.

use std::time::Duration;

use conky_cell::MemoryHome;
use conky_port::{Answerers, Board, Kind, Port};
use conky_room::{Error, Kind as RoomKind, Program, Rooms, Said, name};
use conky_wire::{Error as WireError, Reason};

use super::guest;
use super::*;

/// The inputs of a cell whose program half is a test guest, and its one output.
const INPUTS: [&str; 8] = [
    "take", "file", "net", "fail", "spin", "hops", "describe", "wrong",
];

fn text(name: &str, kind: Kind) -> Port {
    Port::new(name, kind, TEXT).unwrap()
}

/// A cell with the inputs of a test guest and the output `news`, in a memory home, stopped.
fn program_cell<B: Body>(seed: u8, cell: &str) -> Arc<Cell<B::E>> {
    let mut ports: Vec<Port> = INPUTS.iter().map(|port| text(port, Kind::In)).collect();
    ports.push(text("news", Kind::Out));
    let board = Board::new(ports).unwrap();
    Arc::new(conky_port::make(MemoryHome::new(), cell, secret(seed), &board, "").unwrap())
}

/// `src`: a cell that gives text at `out`.
fn src_cell<B: Body>(seed: u8) -> Arc<Cell<B::E>> {
    let board = Board::new([text("out", Kind::Out)]).unwrap();
    Arc::new(conky_port::make(MemoryHome::new(), "src", secret(seed), &board, "").unwrap())
}

/// Names the program of `cell` by these bytes, and gives the digest.
fn named<E: Endpoint>(cell: &Cell<E>, bytes: &[u8]) -> String {
    let digest = Program::digest_of(bytes);
    name(cell, Some(&Program::new(&digest).unwrap())).unwrap();
    digest
}

/// `src`, `echo` and `dst`, started: `src.out` is plugged to `echo.<port>`, `echo.news` to
/// `dst.take`, and `dst` takes what reaches it as wires.
struct Rig<'a, B: Body> {
    world: World<'a, B>,
    src: Arc<Cell<B::E>>,
    echo: Arc<Cell<B::E>>,
    events: Events,
    room: conky_room::Room,
    bytes: Vec<u8>,
}

impl<'a, B: Body> Rig<'a, B> {
    async fn new(body: &'a B, port: &str, bytes: Vec<u8>) -> Self {
        let mut world = World::new(body);
        let (to, events) = channel();
        let (src, echo, dst) = (
            src_cell::<B>(OUT),
            program_cell::<B>(ECHO, "echo"),
            echo_cell::<B>(DST, "dst"),
        );
        plug(&*src, "out", ECHO, port);
        plug(&*echo, "news", DST, "take");
        for input in INPUTS {
            admit(&*echo, input, &[OUT]);
        }
        admit(&*dst, "take", &[ECHO]);
        named(&*echo, &bytes);
        world
            .run(
                &dst,
                taker::<B::E>("take", id(DST), &to),
                &Rooms::default(),
                None,
            )
            .await;
        world
            .run(&src, Answerers::new(), &Rooms::default(), None)
            .await;
        let room = world
            .run(&echo, Answerers::new(), &Rooms::default(), Some(&bytes))
            .await;
        Self {
            world,
            src,
            echo,
            events,
            room,
            bytes,
        }
    }

    /// Opens a wire from `src`, sends each body and finishes.
    async fn send(&self, bodies: &[&[u8]]) -> Sent {
        self.world.send(&self.src, "out", bodies).await
    }

    /// Starts `echo` again, as the same cell with a fresh instance. `src` is started again too,
    /// so that its endpoint holds nothing of the one `echo` had, which the network body keeps by
    /// identity.
    async fn restart(&mut self) {
        self.src.stop().await;
        self.world
            .run(&self.src, Answerers::new(), &Rooms::default(), None)
            .await;
        let again = self
            .world
            .run(
                &self.echo,
                Answerers::new(),
                &Rooms::default(),
                Some(&self.bytes),
            )
            .await;
        assert_eq!(again.kind, RoomKind::Component);
    }
}

type Sent = Result<Result<(), WireError>, conky_plug::Defaulted>;

/// What the finish of a stream said, when the program half refused it.
fn refused_by_the_room(sent: &Sent) {
    assert!(
        matches!(
            sent,
            Ok(Err(WireError::Refused {
                reason: Reason::Room,
                ..
            }))
        ),
        "not refused with `room`: {sent:?}"
    );
}

/// What the program half's errors were, as the report was handed them: the input, the opener and
/// the text.
fn refusals(world: &World<'_, impl Body>) -> Vec<(String, Identity, String)> {
    world
        .said
        .lock()
        .unwrap()
        .iter()
        .filter_map(|said| match said {
            Said::Message { port, opener, text } => Some((port.clone(), *opener, text.clone())),
            _ => None,
        })
        .collect()
}

/// Why the program half was stopped, as the report was handed it.
fn stops(world: &World<'_, impl Body>) -> Vec<String> {
    world
        .said
        .lock()
        .unwrap()
        .iter()
        .filter_map(|said| match said {
            Said::Stopped { reason } => Some(reason.clone()),
            _ => None,
        })
        .collect()
}

/// Waits until `cell` is stopped, which follows the refusal the opener was told of.
async fn stopped<E: Endpoint>(cell: &Cell<E>) {
    for _ in 0..1000 {
        if !cell.is_running() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the cell was not stopped in ten seconds");
}

pub async fn a_component_that_does_not_answer_the_interface<B: Body>(body: &B) {
    let mut world = World::new(body);
    let echo = program_cell::<B>(ECHO, "echo");
    let bytes = guest::empty();
    named(&*echo, &bytes);
    let err = world
        .try_run(
            &echo,
            None,
            Answerers::new(),
            &Rooms::default(),
            Some(&bytes),
        )
        .await
        .unwrap_err();
    let Error::NotAProgram { digest, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(digest, &Program::digest_of(&bytes));
    let line = err.to_string();
    assert!(!line.contains('\n'));
    assert!(
        line.contains("take") && line.contains("conky:room/cell@0.1.0"),
        "{line}"
    );
    assert!(!echo.is_running());
    world.stop().await;
}

pub async fn bytes_that_are_not_the_program<B: Body>(body: &B) {
    let mut world = World::new(body);
    let echo = program_cell::<B>(ECHO, "echo");
    let named_digest = named(&*echo, &guest::guest());
    let other = guest::empty();
    let err = world
        .try_run(
            &echo,
            None,
            Answerers::new(),
            &Rooms::default(),
            Some(&other),
        )
        .await
        .unwrap_err();
    assert_eq!(
        err,
        Error::WrongBytes {
            named: named_digest,
            given: Program::digest_of(&other),
        }
    );
    assert!(!echo.is_running());
    world.stop().await;
}

pub async fn an_error_about_the_program_s_bytes<B: Body>(body: &B) {
    let mut world = World::new(body);
    let echo = program_cell::<B>(ECHO, "echo");
    let named_digest = named(&*echo, &guest::guest());
    let other = guest::empty();
    let err = world
        .try_run(
            &echo,
            None,
            Answerers::new(),
            &Rooms::default(),
            Some(&other),
        )
        .await
        .unwrap_err();
    let line = err.to_string();
    assert!(!line.contains('\n'));
    assert!(line.contains(&named_digest) && line.contains(&Program::digest_of(&other)));
    assert!(line.contains("hand in the bytes the description names, or name the program again"));
    world.stop().await;
}

pub async fn a_component_room<B: Body>(body: &B) {
    let rig = Rig::new(body, "take", guest::guest()).await;
    assert_eq!(rig.room.kind, RoomKind::Component);
    assert!(
        rig.room.line.contains("`echo`") && rig.room.line.contains("confined to its board"),
        "{}",
        rig.room.line
    );
    let said = rig.world.said.lock().unwrap().clone();
    assert!(said.contains(&Said::Room(rig.room.clone())));
    rig.world.stop().await;
}

pub async fn a_message_taken_and_sent_on<B: Body>(body: &B) {
    let mut rig = Rig::new(body, "take", guest::guest()).await;
    assert_eq!(rig.send(&[b"a"]).await, Ok(Ok(())));
    let got = message(&mut rig.events).await;
    assert_eq!(got.body(), b"a");
    let hops: Vec<String> = got
        .hops()
        .iter()
        .map(|hop| format!("{} {}", hop.from, hop.to))
        .collect();
    assert_eq!(hops, [format!("{}/news {}/take", id(ECHO), id(DST))]);
    assert_eq!(next(&mut rig.events).await, Event::End);
    rig.world.stop().await;
}

pub async fn messages_taken_in_order<B: Body>(body: &B) {
    let mut rig = Rig::new(body, "take", guest::guest()).await;
    assert_eq!(rig.send(&[b"a", b"", b"c"]).await, Ok(Ok(())));
    for expected in [&b"a"[..], b"", b"c"] {
        // Each message is sent on as a wire of its own, and `send` returns after `done`, so the
        // order the program half took them in is the order `dst` sees.
        assert_eq!(message(&mut rig.events).await.body(), expected);
        assert_eq!(next(&mut rig.events).await, Event::End);
    }
    assert!(refusals(&rig.world).is_empty());
    rig.world.stop().await;
}

pub async fn the_hops_a_message_took_are_handed_in<B: Body>(body: &B) {
    let mut rig = Rig::new(body, "hops", guest::guest()).await;
    assert_eq!(rig.send(&[b"a"]).await, Ok(Ok(())));
    let got = message(&mut rig.events).await;
    assert_eq!(
        String::from_utf8(got.body().to_vec()).unwrap(),
        format!("{}/out {}/hops\n", id(OUT), id(ECHO))
    );
    rig.world.stop().await;
}

pub async fn a_send_on_an_empty_output<B: Body>(body: &B) {
    let rig = Rig::new(body, "take", guest::guest()).await;
    conky_plug::unplug(&*rig.echo, "news").unwrap();
    refused_by_the_room(&rig.send(&[b"a"]).await);
    let [(port, opener, text)] = &refusals(&rig.world)[..] else {
        panic!("{:?}", refusals(&rig.world));
    };
    assert_eq!((port.as_str(), *opener), ("take", id(OUT)));
    assert!(
        text.contains("`news` is empty") && text.contains("default `none`"),
        "{text}"
    );
    assert!(rig.echo.is_running());
    rig.world.stop().await;
}

pub async fn a_send_on_a_port_that_is_not_an_output<B: Body>(body: &B) {
    let rig = Rig::new(body, "wrong", guest::guest()).await;
    refused_by_the_room(&rig.send(&[b"a"]).await);
    let refusals = refusals(&rig.world);
    let [(_, _, text)] = &refusals[..] else {
        panic!("{refusals:?}");
    };
    assert!(
        text.contains("`take` is not an output") && text.contains("out0 news"),
        "{text}"
    );
    rig.world.stop().await;
}

pub async fn a_send_to_its_own_cell<B: Body>(body: &B) {
    let rig = Rig::new(body, "take", guest::guest()).await;
    plug(&*rig.echo, "news", ECHO, "take");
    refused_by_the_room(&rig.send(&[b"a"]).await);
    let refusals = refusals(&rig.world);
    let [(_, _, text)] = &refusals[..] else {
        panic!("{refusals:?}");
    };
    assert!(
        text.contains("a program half cannot send to its own cell"),
        "{text}"
    );
    rig.world.stop().await;
}

pub async fn a_program_half_that_describes_itself<B: Body>(body: &B) {
    let mut rig = Rig::new(body, "describe", guest::guest()).await;
    admit(&*rig.echo, "take", &[OUT, DST]);
    assert_eq!(rig.send(&[b"a"]).await, Ok(Ok(())));
    let got = message(&mut rig.events).await;
    assert_eq!(
        String::from_utf8(got.body().to_vec()).unwrap(),
        rig.echo.description().to_text()
    );
    assert!(got.body().len() > 100);
    rig.world.stop().await;
}

pub async fn a_component_that_tries_to_read_a_file<B: Body>(body: &B) {
    let rig = Rig::new(body, "file", guest::guest()).await;
    refused_by_the_room(&rig.send(&[b"a"]).await);
    stopped(&rig.echo).await;
    let stops = stops(&rig.world);
    let [reason] = &stops[..] else {
        panic!("{stops:?}");
    };
    assert!(
        reason.contains("wasi:filesystem/preopens@0.2.0") && reason.contains("get-directories"),
        "{reason}"
    );
    assert!(!reason.contains('\n'));
    rig.world.stop().await;
}

pub async fn a_component_that_tries_to_open_a_socket<B: Body>(body: &B) {
    let rig = Rig::new(body, "net", guest::guest()).await;
    refused_by_the_room(&rig.send(&[b"a"]).await);
    stopped(&rig.echo).await;
    let stops = stops(&rig.world);
    let [reason] = &stops[..] else {
        panic!("{stops:?}");
    };
    assert!(
        reason.contains("wasi:sockets/tcp-create-socket@0.2.0")
            && reason.contains("create-tcp-socket"),
        "{reason}"
    );
    rig.world.stop().await;
}

pub async fn a_component_that_imports_what_it_never_calls<B: Body>(body: &B) {
    // The test guest imports `wasi:cli/stderr@0.2.0`, the filesystem and the sockets, and this
    // scenario calls none of them.
    let mut rig = Rig::new(body, "take", guest::guest()).await;
    assert_eq!(rig.send(&[b"a"]).await, Ok(Ok(())));
    assert_eq!(message(&mut rig.events).await.body(), b"a");
    assert!(stops(&rig.world).is_empty());
    rig.world.stop().await;
}

pub async fn a_message_refused_by_the_program_half<B: Body>(body: &B) {
    let mut rig = Rig::new(body, "take", guest::guest()).await;
    refused_by_the_room(&rig.send(&[b"x"]).await);
    assert_eq!(
        refusals(&rig.world),
        [("take".to_owned(), id(OUT), "no".to_owned())]
    );
    assert!(rig.echo.is_running());
    assert_eq!(rig.send(&[b"a"]).await, Ok(Ok(())));
    assert_eq!(message(&mut rig.events).await.body(), b"a");
    rig.world.stop().await;
}

pub async fn a_trap<B: Body>(body: &B) {
    let mut rig = Rig::new(body, "fail", guest::guest()).await;
    refused_by_the_room(&rig.send(&[b"a"]).await);
    stopped(&rig.echo).await;
    let stops = stops(&rig.world);
    let [reason] = &stops[..] else {
        panic!("{stops:?}");
    };
    assert!(reason.contains("trapped"), "{reason}");
    // Started again, the same cell takes `a` at `take`, with a fresh instance.
    rig.restart().await;
    plug(&*rig.src, "out", ECHO, "take");
    assert_eq!(rig.send(&[b"a"]).await, Ok(Ok(())));
    assert_eq!(message(&mut rig.events).await.body(), b"a");
    rig.world.stop().await;
}

pub async fn a_program_half_in_a_loop<B: Body>(body: &B) {
    let rig = Rig::new(body, "spin", guest::guest()).await;
    let sending = rig.send(&[b"a"]);
    let stopping = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        rig.echo.stop().await;
    };
    let (sent, ()) = tokio::join!(sending, stopping);
    assert!(
        matches!(sent, Ok(Err(WireError::Link(_)))),
        "the stream did not end with the link's error: {sent:?}"
    );
    assert!(!rig.echo.is_running());
    // The life of the cell ended with the call, so stopping the world returns.
    rig.world.stop().await;
}

pub async fn a_guest_written_in_c<B: Body>(body: &B) {
    let mut rig = Rig::new(body, "take", guest::echo_c().to_vec()).await;
    assert_eq!(rig.room.kind, RoomKind::Component);
    assert_eq!(rig.send(&[b"a"]).await, Ok(Ok(())));
    assert_eq!(message(&mut rig.events).await.body(), b"a");
    plug(&*rig.src, "out", ECHO, "file");
    refused_by_the_room(&rig.send(&[b"b"]).await);
    stopped(&rig.echo).await;
    let stops = stops(&rig.world);
    let [reason] = &stops[..] else {
        panic!("{stops:?}");
    };
    assert!(reason.contains("wasi:filesystem"), "{reason}");
    rig.world.stop().await;
}

/// `hall` holds `echo`: `out.news` and `out.news2` are plugged to the sockets `door` and `door2`
/// of `hall`, which lead to `echo.take` and `echo.file`; `echo.news` is plugged to `hall.post`,
/// which leads to `out.back`, or straight to `out.back` when `straight` is set.
struct Held<'a, B: Body> {
    world: World<'a, B>,
    out: Arc<Cell<B::E>>,
    echo: Arc<Cell<B::E>>,
    events: Events,
    room: conky_room::Room,
}

impl<'a, B: Body> Held<'a, B> {
    async fn new(body: &'a B, straight: bool) -> Self {
        let mut world = World::new(body);
        let (to, events) = channel();
        let board = |ports: &[(&str, Kind)]| {
            Board::new(ports.iter().map(|(name, kind)| text(name, *kind))).unwrap()
        };
        let made = |seed, cell: &str, board: &Board| {
            Arc::new(conky_port::make(MemoryHome::new(), cell, secret(seed), board, "").unwrap())
        };
        let out = made(
            OUT,
            "out",
            &board(&[
                ("news", Kind::Out),
                ("news2", Kind::Out),
                ("back", Kind::In),
            ]),
        );
        let hall = made(
            HALL,
            "hall",
            &board(&[
                ("door", Kind::Wall),
                ("door2", Kind::Wall),
                ("post", Kind::Wall),
            ]),
        );
        let echo = program_cell::<B>(ECHO, "echo");
        conky_wall::hold(&*hall, echo.identity()).unwrap();
        plug(&*out, "news", HALL, "door");
        plug(&*out, "news2", HALL, "door2");
        plug(&*hall, "door", ECHO, "take");
        plug(&*hall, "door2", ECHO, "file");
        admit(&*hall, "door", &[OUT]);
        admit(&*hall, "door2", &[OUT]);
        admit(&*echo, "take", &[HALL]);
        admit(&*echo, "file", &[HALL]);
        if straight {
            plug(&*echo, "news", OUT, "back");
            admit(&*out, "back", &[ECHO]);
        } else {
            plug(&*echo, "news", HALL, "post");
            plug(&*hall, "post", OUT, "back");
            admit(&*hall, "post", &[ECHO]);
            admit(&*out, "back", &[HALL]);
        }
        let bytes = guest::guest();
        named(&*echo, &bytes);
        world
            .run(
                &out,
                taker::<B::E>("back", id(OUT), &to),
                &Rooms::default(),
                None,
            )
            .await;
        world
            .run(&hall, Answerers::new(), &Rooms::default(), None)
            .await;
        let room = world
            .try_run(
                &echo,
                Some(&hall),
                Answerers::new(),
                &Rooms::default(),
                Some(&bytes),
            )
            .await
            .unwrap();
        Self {
            world,
            out,
            echo,
            events,
            room,
        }
    }
}

pub async fn a_held_program_half_cannot_send_straight_out<B: Body>(body: &B) {
    let mut held = Held::new(body, true).await;
    // The crossing is refused by the holder's wall, since its program half's error refuses the
    // wire on; what matters is what the program half was told and what `out` was handed.
    let _ = held.world.send(&held.out, "news", &[b"a"]).await;
    let refusals = refusals(&held.world);
    let [(port, _, text)] = &refusals[..] else {
        panic!("{refusals:?}");
    };
    assert_eq!(port, "take");
    assert!(
        text.contains("only the identities its caller listed"),
        "{text}"
    );
    assert!(held.events.try_recv().is_err());
    assert!(held.echo.is_running());
    held.world.stop().await;
}

pub async fn a_held_program_half_through_its_holder_s_wall<B: Body>(body: &B) {
    let mut held = Held::new(body, false).await;
    assert_eq!(
        held.world.send(&held.out, "news", &[b"a"]).await,
        Ok(Ok(()))
    );
    let got = message(&mut held.events).await;
    assert_eq!(got.body(), b"a");
    let hops: Vec<String> = got
        .hops()
        .iter()
        .map(|hop| format!("{} {}", hop.from, hop.to))
        .collect();
    assert_eq!(
        hops,
        [
            format!("{}/news {}/post", id(ECHO), id(HALL)),
            format!("{}/post {}/back", id(HALL), id(OUT)),
        ]
    );
    held.world.stop().await;
}

pub async fn the_exit_test<B: Body>(body: &B) {
    let mut held = Held::new(body, false).await;
    assert_eq!(held.room.kind, RoomKind::Component);
    assert_eq!(
        held.world.send(&held.out, "news", &[b"a"]).await,
        Ok(Ok(()))
    );
    let got = message(&mut held.events).await;
    assert_eq!(got.body(), b"a");
    assert_eq!(got.hops().len(), 2);
    assert_eq!(got.hops()[0].to.to_string(), format!("{}/post", id(HALL)));
    assert_eq!(got.hops()[1].to.to_string(), format!("{}/back", id(OUT)));
    // The second crossing, through a second socket, stops `echo`.
    let second = held.world.send(&held.out, "news2", &[b"b"]).await;
    assert!(
        matches!(second, Ok(Err(_))),
        "the second crossing was not refused: {second:?}"
    );
    stopped(&held.echo).await;
    let stops = stops(&held.world);
    let [reason] = &stops[..] else {
        panic!("{stops:?}");
    };
    assert!(
        reason.contains("wasi:filesystem/preopens@0.2.0") && reason.contains("get-directories"),
        "{reason}"
    );
    held.world.stop().await;
}
