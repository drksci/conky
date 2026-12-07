//! The scenarios of `specs/room/spec.md` that need a link, each written once over the link's
//! `Endpoint`.

use conky_port::{Error as PortError, Reason};
use conky_room::{Error, Kind as RoomKind, Program, Rooms, Said, name};
use conky_wire::Error as WireError;

use super::*;

/// The program named by these bytes, written into the description of `cell`.
fn named<E: Endpoint>(cell: &Cell<E>, bytes: &[u8]) -> String {
    let digest = Program::digest_of(bytes);
    name(cell, Some(&Program::new(&digest).unwrap())).unwrap();
    digest
}

/// What an opener of `take` is told when nothing answers there: the output gave its default,
/// because the port layer refused the stream with the reason `unanswered`.
fn unanswered(sent: Result<Result<(), WireError>, conky_plug::Defaulted>) {
    let Err(defaulted) = sent else {
        panic!("not refused at the port: {sent:?}");
    };
    let conky_plug::Why::Failed(PortError::Refused { reason, .. }) = defaulted.why else {
        panic!("not refused at the port: {defaulted:?}");
    };
    assert_eq!(reason, Reason::Unanswered);
}

fn said_room(world: &World<'_, impl Body>) -> Vec<RoomKind> {
    world
        .said
        .lock()
        .unwrap()
        .iter()
        .filter_map(|said| match said {
            Said::Room(room) => Some(room.kind),
            _ => None,
        })
        .collect()
}

pub async fn the_starter_s_own_code<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, mut events) = channel();
    let out = source_cell::<B>(OUT, "out");
    let echo = echo_cell::<B>(ECHO, "echo");
    plug(&*out, "news", ECHO, "take");
    admit(&*echo, "take", &[OUT]);
    let answerers = taker::<B::E>("take", id(ECHO), &to);
    let room = world.run(&echo, answerers, &Rooms::default(), None).await;
    world
        .run(&out, Answerers::new(), &Rooms::default(), None)
        .await;
    assert_eq!(room.kind, RoomKind::Unconfined);
    assert!(room.line.contains("`echo`") && room.line.contains("nothing holds it"));
    assert_eq!(
        said_room(&world),
        [RoomKind::Unconfined, RoomKind::Unconfined]
    );
    // The answerer is handed each stream at `take`.
    assert_eq!(world.send(&out, "news", &[b"a"]).await, Ok(Ok(())));
    let got = message(&mut events).await;
    assert_eq!(got.body(), b"a");
    assert_eq!(next(&mut events).await, Event::End);
    world.stop().await;
}

pub async fn answerers_for_a_cell_in_a_room<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, _events) = channel();
    let echo = echo_cell::<B>(ECHO, "echo");
    named(&*echo, b"");
    let answerers = taker::<B::E>("take", id(ECHO), &to);
    let err = world
        .try_run(&echo, None, answerers, &Rooms::default(), Some(b""))
        .await
        .unwrap_err();
    let Error::AnswererForProgram { port, ports } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(port, "take");
    assert_eq!(ports, &["in0 take".to_owned()]);
    let line = err.to_string();
    assert!(!line.contains('\n'));
    assert!(
        line.contains("`take`")
            && line.contains("the program half answers the inputs of a cell that names one")
    );
    assert!(line.contains("in0 take"));
    assert!(!echo.is_running());
    assert!(world.said.lock().unwrap().is_empty());
    world.stop().await;
}

pub async fn no_bytes_handed_in<B: Body>(body: &B) {
    let mut world = World::new(body);
    let out = source_cell::<B>(OUT, "out");
    let echo = echo_cell::<B>(ECHO, "echo");
    plug(&*out, "news", ECHO, "take");
    admit(&*echo, "take", &[OUT]);
    let digest = named(&*echo, b"the program");
    let room = world
        .run(&echo, Answerers::new(), &Rooms::default(), None)
        .await;
    world
        .run(&out, Answerers::new(), &Rooms::default(), None)
        .await;
    assert!(echo.is_running());
    assert_eq!(room.kind, RoomKind::None);
    assert!(
        room.line.contains(&digest) && room.line.contains("were not handed in"),
        "{}",
        room.line
    );
    assert_eq!(said_room(&world), [RoomKind::None, RoomKind::Unconfined]);
    unanswered(world.send(&out, "news", &[b"a"]).await);
    world.stop().await;
}

pub async fn a_machine_that_offers_no_component_room<B: Body>(body: &B) {
    let mut world = World::new(body);
    let out = source_cell::<B>(OUT, "out");
    let echo = echo_cell::<B>(ECHO, "echo");
    plug(&*out, "news", ECHO, "take");
    admit(&*echo, "take", &[OUT]);
    named(&*echo, b"");
    let rooms = Rooms::of("---\nrooms:\n- kind: sandbox\n---\n").unwrap();
    let room = world.run(&echo, Answerers::new(), &rooms, Some(b"")).await;
    world
        .run(&out, Answerers::new(), &Rooms::default(), None)
        .await;
    assert!(echo.is_running());
    assert_eq!(room.kind, RoomKind::None);
    // A build with no engine says so before it reads the machine's document.
    let said = if cfg!(feature = "wasmtime") {
        "the machine offers no room that runs a component"
    } else {
        "this build has no engine for components"
    };
    assert!(room.line.contains(said), "{}", room.line);
    assert!(!room.line.contains('\n'));
    unanswered(world.send(&out, "news", &[b"a"]).await);
    world.stop().await;
}
