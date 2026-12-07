//! The scenario of a build with no engine. Compiled only without the feature `wasmtime`.
#![cfg(not(feature = "wasmtime"))]
mod common;

use common::*;
use conky_port::{Error as PortError, Reason};
use conky_room::{Kind as RoomKind, Program, Rooms, name};

#[tokio::test]
async fn a_build_with_no_engine() {
    let body = Memory::new();
    let mut world = World::new(&body);
    let out = source_cell::<Memory>(OUT, "out");
    let echo = echo_cell::<Memory>(ECHO, "echo");
    plug(&*out, "news", ECHO, "take");
    admit(&*echo, "take", &[OUT]);
    admit_asking(&*echo, &[OUT]);
    let digest = Program::digest_of(b"");
    name(&*echo, Some(&Program::new(&digest).unwrap())).unwrap();
    let room = world
        .run(
            &echo,
            conky_port::Answerers::new(),
            &Rooms::default(),
            Some(b""),
        )
        .await;
    world
        .run(&out, conky_port::Answerers::new(), &Rooms::default(), None)
        .await;
    // The cell is running and describes itself.
    assert!(echo.is_running());
    let addresses = echo.addresses();
    let described = out
        .ask(
            conky_cell::Dial {
                identity: id(ECHO),
                addresses: &addresses,
                within: DIAL,
            },
            patience(),
        )
        .await
        .unwrap();
    assert_eq!(described.to_text(), echo.description().to_text());
    assert_eq!(room.kind, RoomKind::None);
    assert!(
        room.line.contains("build with the feature `wasmtime`"),
        "{}",
        room.line
    );
    let Err(defaulted) = world.send(&out, "news", &[b"a"]).await else {
        panic!("not refused at the port");
    };
    let conky_plug::Why::Failed(PortError::Refused { reason, .. }) = defaulted.why else {
        panic!("not refused at the port: {defaulted:?}");
    };
    assert_eq!(reason, Reason::Unanswered);
    world.stop().await;
}
