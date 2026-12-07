use conky_link::{Connection, Error as LinkError, StreamReader, StreamWriter};
use conky_port::{Error as PortError, Reason as PortReason};
use conky_wall::{Error, Refusal, Why, hold};
use conky_wire::{Hop, Reason};

use super::*;

type Node<B> = Arc<Cell<<B as Body>::E>>;

/// The shape most scenarios share: `out` and `other` outside; `hall` holds `room`; `out.news` and
/// `other.news` are plugged to `hall.door`, which admits `out` and leads in to `room.take`;
/// `hall.greet` admits `other`; `room.take` admits `hall` and takes its streams as wires. Every
/// cell is started through the wall, `room` held by `hall`, unless the scenario says `room` is not
/// running.
struct Gate<'a, B: Body> {
    world: World<'a, B>,
    out: Node<B>,
    hall: Node<B>,
    room: Node<B>,
    other: Node<B>,
    events: Events,
    hall_reports: Reports,
}

impl<'a, B: Body> Gate<'a, B> {
    async fn new(body: &'a B) -> Self {
        Self::with(body, true).await
    }

    async fn with(body: &'a B, room_running: bool) -> Self {
        Self::beyond(body, Duration::from_secs(10), |room, to| {
            room_running.then(|| taker("take", room.identity(), to))
        })
        .await
    }

    /// The same shape, with the wall waiting `wait` for each open and finish on, and `room`
    /// answered as `answers` says, or not running when it gives none.
    async fn beyond(
        body: &'a B,
        wait: Duration,
        answers: impl FnOnce(&Node<B>, &UnboundedSender<Event>) -> Option<Answerers<B::E>>,
    ) -> Self {
        let mut world = World::new(body);
        world.wait = wait;
        let (to, events) = channel();
        let (out, hall, room, other) = (
            made::<B>(OUT, "out"),
            made::<B>(HALL, "hall"),
            made::<B>(ROOM, "room"),
            made::<B>(OTHER, "other"),
        );
        hold(&*hall, room.identity()).unwrap();
        plug(&*out, "news", HALL, "door");
        plug(&*other, "news", HALL, "door");
        plug(&*hall, "door", ROOM, "take");
        admit(&*hall, "door", &[OUT]);
        admit(&*hall, "greet", &[OTHER]);
        admit(&*room, "take", &[HALL]);
        world.run(&out, None, Answerers::new()).await;
        world.run(&other, None, Answerers::new()).await;
        let hall_reports = world.run(&hall, None, Answerers::new()).await;
        if let Some(answerers) = answers(&room, &to) {
            world.run(&room, Some(&hall), answerers).await;
        }
        Self {
            world,
            out,
            hall,
            room,
            other,
            events,
            hall_reports,
        }
    }

    /// Sends from `from` through its `news`, which is plugged to a socket of `hall`.
    async fn send(
        &self,
        from: &Node<B>,
        bodies: &[&[u8]],
    ) -> Result<Result<(), conky_wire::Error>, conky_plug::Defaulted> {
        self.world.send(from, "news", bodies).await
    }

    async fn stop(self) {
        self.world.stop().await;
    }
}

fn hop(from: (u8, &str), to: (u8, &str)) -> Hop {
    Hop {
        from: plug_to(from.0, from.1),
        to: plug_to(to.0, to.1),
    }
}

/// The refusal by the link of the cell with this seed.
fn link_refusal(seed: u8) -> PortError {
    PortError::NotAdmitted { by: id(seed) }
}

// A holder admits the cells it holds, and a cell inside cannot be reached except through it.

pub async fn a_cell_outside_cannot_open_a_held_cells_port<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    // `take` names `out`, so only the narrowing at the link keeps it out.
    admit(&*gate.room, "take", &[HALL, OUT]);
    let addresses = gate.world.dial_of(ROOM);
    let err = conky_port::open_from(
        &*gate.out,
        "news",
        dial_to(ROOM, &addresses),
        "take",
        patience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, link_refusal(ROOM));
    assert!(nothing(&mut gate.events));
    gate.stop().await;
}

pub async fn a_cell_outside_cannot_ask_a_held_cell<B: Body>(body: &B) {
    let gate = Gate::new(body).await;
    admit_asking(&*gate.room, &[OUT]);
    let addresses = gate.world.dial_of(ROOM);
    let err = gate
        .out
        .ask(dial_to(ROOM, &addresses), patience())
        .await
        .unwrap_err();
    assert_eq!(err, conky_cell::Error::NotAdmitted { by: id(ROOM) });
    gate.stop().await;
}

pub async fn a_held_cell_reaches_its_holder_and_the_cells_beside_it<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (hall, room, nook) = (
        made::<B>(HALL, "hall"),
        made::<B>(ROOM, "room"),
        made::<B>(NOOK, "nook"),
    );
    hold(&*hall, room.identity()).unwrap();
    hold(&*hall, nook.identity()).unwrap();
    world.run(&hall, None, Answerers::new()).await;
    world.run(&room, Some(&hall), Answerers::new()).await;
    world.run(&nook, Some(&hall), Answerers::new()).await;
    let addresses = world.dial_of(HALL);
    let said = room
        .ask(dial_to(HALL, &addresses), patience())
        .await
        .unwrap();
    assert_eq!(said.identity(), id(HALL));
    let addresses = world.dial_of(NOOK);
    let said = room
        .ask(dial_to(NOOK, &addresses), patience())
        .await
        .unwrap();
    assert_eq!(said.identity(), id(NOOK));
    world.stop().await;
}

pub async fn a_held_cell_cannot_wire_straight_out<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, mut events) = channel();
    let (out, hall, room) = (
        made::<B>(OUT, "out"),
        made::<B>(HALL, "hall"),
        made::<B>(ROOM, "room"),
    );
    hold(&*hall, room.identity()).unwrap();
    plug(&*room, "news", OUT, "take");
    admit(&*out, "take", &[ROOM]);
    world.run(&out, None, taker("take", id(OUT), &to)).await;
    world.run(&hall, None, Answerers::new()).await;
    world.run(&room, Some(&hall), Answerers::new()).await;
    let defaulted = world.send(&room, "news", &[b"a"]).await.unwrap_err();
    assert_eq!(defaulted.tried, Some(plug_to(OUT, "take")));
    assert_eq!(
        defaulted.why,
        conky_plug::Why::Failed(PortError::Link(LinkError::NotDialable {
            identity: id(OUT)
        }))
    );
    assert!(nothing(&mut events));
    world.stop().await;
}

pub async fn a_cell_its_holder_does_not_hold<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (hall, room) = (made::<B>(HALL, "hall"), made::<B>(ROOM, "room"));
    world.run(&hall, None, Answerers::new()).await;
    let err = world
        .try_run(&room, Some(&hall), Answerers::new())
        .await
        .unwrap_err();
    assert_eq!(
        err,
        Error::NotHeldBy {
            cell: id(ROOM),
            holder: id(HALL)
        }
    );
    let line = err.to_string();
    assert!(!line.contains('\n'));
    assert!(line.contains(&id(ROOM).to_string()) && line.contains(&id(HALL).to_string()));
    assert!(line.contains("hold it there first"));
    assert!(!room.is_running());
    world.stop().await;
}

pub async fn a_held_cell_opens_a_wall_port_of_its_holder<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, mut events) = channel();
    let (out, hall, room) = (
        made::<B>(OUT, "out"),
        made::<B>(HALL, "hall"),
        made::<B>(ROOM, "room"),
    );
    // The only list on `hall` is on `post`, and it names `room`.
    hold(&*hall, room.identity()).unwrap();
    admit(&*hall, "post", &[ROOM]);
    plug(&*hall, "post", OUT, "take");
    admit(&*out, "take", &[HALL]);
    plug(&*room, "news", HALL, "post");
    world.run(&out, None, taker("take", id(OUT), &to)).await;
    world.run(&hall, None, Answerers::new()).await;
    world.run(&room, Some(&hall), Answerers::new()).await;
    let sent = world.send(&room, "news", &[b"a"]).await.unwrap();
    assert_eq!(sent, Ok(()));
    assert_eq!(message(&mut events).await.body(), b"a");
    world.stop().await;
}

pub async fn a_held_cell_at_a_port_that_does_not_admit_it<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (hall, room) = (made::<B>(HALL, "hall"), made::<B>(ROOM, "room"));
    hold(&*hall, room.identity()).unwrap();
    admit(&*hall, "greet", &[OTHER]);
    world.run(&hall, None, Answerers::new()).await;
    world.run(&room, Some(&hall), Answerers::new()).await;
    let addresses = world.dial_of(HALL);
    let err = conky_port::open_from(
        &*room,
        "news",
        dial_to(HALL, &addresses),
        "greet",
        patience(),
    )
    .await
    .unwrap_err();
    let PortError::Refused { reason, .. } = err else {
        panic!("{err:?}");
    };
    assert_eq!(reason, PortReason::Admit);
    world.stop().await;
}

pub async fn held_after_the_start<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, mut events) = channel();
    let (out, hall, nook) = (
        made::<B>(OUT, "out"),
        made::<B>(HALL, "hall"),
        made::<B>(NOOK, "nook"),
    );
    admit(&*hall, "post", &[NOOK]);
    plug(&*hall, "post", OUT, "take");
    admit(&*out, "take", &[HALL]);
    plug(&*nook, "news", HALL, "post");
    world.run(&out, None, taker("take", id(OUT), &to)).await;
    world.run(&hall, None, Answerers::new()).await;
    // The holder comes to hold `nook` while it runs, and is not started again.
    hold(&*hall, nook.identity()).unwrap();
    world.run(&nook, Some(&hall), Answerers::new()).await;
    let sent = world.send(&nook, "news", &[b"a"]).await.unwrap();
    assert_eq!(sent, Ok(()));
    assert_eq!(message(&mut events).await.body(), b"a");
    world.stop().await;
}

// A crossing ends at a socket on the holder's board and goes on from it.

pub async fn through_the_wall_inward<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    assert_eq!(gate.send(&gate.out, &[b"a"]).await, Ok(Ok(())));
    let got = message(&mut gate.events).await;
    assert_eq!(got.body(), b"a");
    assert_eq!(
        got.hops(),
        [
            hop((OUT, "news"), (HALL, "door")),
            hop((HALL, "door"), (ROOM, "take"))
        ]
    );
    gate.stop().await;
}

pub async fn through_the_wall_outward<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, mut events) = channel();
    let (out, hall, room) = (
        made::<B>(OUT, "out"),
        made::<B>(HALL, "hall"),
        made::<B>(ROOM, "room"),
    );
    hold(&*hall, room.identity()).unwrap();
    plug(&*room, "news", HALL, "post");
    admit(&*hall, "post", &[ROOM]);
    plug(&*hall, "post", OUT, "take");
    admit(&*out, "take", &[HALL]);
    world.run(&out, None, taker("take", id(OUT), &to)).await;
    world.run(&hall, None, Answerers::new()).await;
    world.run(&room, Some(&hall), Answerers::new()).await;
    assert_eq!(world.send(&room, "news", &[b"a"]).await, Ok(Ok(())));
    let got = message(&mut events).await;
    assert_eq!(got.body(), b"a");
    assert_eq!(
        got.hops(),
        [
            hop((ROOM, "news"), (HALL, "post")),
            hop((HALL, "post"), (OUT, "take"))
        ]
    );
    world.stop().await;
}

pub async fn messages_cross_in_order<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    let sent = gate.send(&gate.out, &[b"a", b"", b"c"]).await;
    assert_eq!(sent, Ok(Ok(())));
    for want in [&b"a"[..], b"", b"c"] {
        assert_eq!(message(&mut gate.events).await.body(), want);
    }
    assert_eq!(next(&mut gate.events).await, Event::End);
    gate.stop().await;
}

pub async fn an_answerer_offered_for_a_wall_port<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, _events) = channel();
    let hall = made::<B>(HALL, "hall");
    let err = world
        .try_run(&hall, None, taker("door", id(HALL), &to))
        .await
        .unwrap_err();
    let Error::AnswererForWallPort { port, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(port, "door");
    let line = err.to_string();
    assert!(!line.contains('\n') && line.contains("`door`"));
    assert!(line.contains("a wall port is answered by the wall"));
    assert!(!hall.is_running());
    world.stop().await;
}

// A crossing is judged at the socket by its list.

/// The refusal an opener's wire gave: its default, with the port layer's reason `admit`.
fn refused_for_admit(defaulted: &conky_plug::Defaulted, opener: u8, admitted: &[u8]) {
    let conky_plug::Why::Failed(PortError::Refused { reason, listed, .. }) = &defaulted.why else {
        panic!("{:?}", defaulted.why);
    };
    assert_eq!(*reason, PortReason::Admit);
    assert_eq!(listed.opener, id(opener));
    let admitted: Vec<Identity> = admitted.iter().map(|seed| id(*seed)).collect();
    assert_eq!(listed.admitted, admitted);
}

pub async fn an_opener_the_wall_does_not_admit<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    let defaulted = gate.send(&gate.other, &[b"a"]).await.unwrap_err();
    assert_eq!(defaulted.tried, Some(plug_to(HALL, "door")));
    refused_for_admit(&defaulted, OTHER, &[OUT]);
    // `room` was handed no stream and nothing was dialled on from `door`.
    assert!(nothing(&mut gate.events));
    gate.stop().await;
}

pub async fn admitted_at_one_socket_only<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    plug(&*gate.hall, "back", ROOM, "take");
    plug(&*gate.out, "news", HALL, "back");
    let defaulted = gate.send(&gate.out, &[b"a"]).await.unwrap_err();
    refused_for_admit(&defaulted, OUT, &[]);
    assert!(nothing(&mut gate.events));
    gate.stop().await;
}

pub async fn admitted_while_running<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    assert!(gate.send(&gate.other, &[b"a"]).await.is_err());
    admit(&*gate.hall, "door", &[OUT, OTHER]);
    assert_eq!(gate.send(&gate.other, &[b"b"]).await, Ok(Ok(())));
    assert_eq!(message(&mut gate.events).await.body(), b"b");
    gate.stop().await;
}

// A crossing that cannot go on is refused at the socket.

pub async fn a_wall_port_with_no_plug<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    conky_plug::unplug(&*gate.hall, "door").unwrap();
    let sent = gate.send(&gate.out, &[b"a"]).await.unwrap();
    let Err(conky_wire::Error::Refused { reason, .. }) = sent else {
        panic!("{sent:?}");
    };
    assert_eq!(reason, Reason::Wall);
    assert!(nothing(&mut gate.events));
    gate.stop().await;
}

pub async fn a_held_cell_that_is_not_running<B: Body>(body: &B) {
    let gate = Gate::with(body, false).await;
    let sent = gate.send(&gate.out, &[b"a"]).await.unwrap();
    let Err(conky_wire::Error::Refused { reason, .. }) = sent else {
        panic!("{sent:?}");
    };
    assert_eq!(reason, Reason::Wall);
    gate.stop().await;
}

// A refused crossing is reported at the wall that refused it.

pub async fn the_report_of_an_opener_not_admitted<B: Body>(body: &B) {
    let gate = Gate::new(body).await;
    assert!(gate.send(&gate.other, &[b"a"]).await.is_err());
    let reports = gate.hall_reports.lock().unwrap().clone();
    assert_eq!(
        reports,
        [Refusal {
            port: "door".into(),
            opener: id(OTHER),
            tried: None,
            why: Why::NotAdmitted,
        }]
    );
    let line = reports[0].to_string();
    assert!(!line.contains('\n') && line.contains("`door`") && line.contains("`admit`"));
    assert!(line.contains(&format!("add {} to the `admit` of `door`", id(OTHER))));
    gate.stop().await;
}

pub async fn the_report_of_a_crossing_that_cannot_go_on<B: Body>(body: &B) {
    let gate = Gate::with(body, false).await;
    let sent = gate.send(&gate.out, &[b"a"]).await.unwrap();
    assert!(sent.is_err());
    let reports = gate.hall_reports.lock().unwrap().clone();
    assert_eq!(reports.len(), 1);
    let [refusal] = &reports[..] else {
        panic!("{reports:?}");
    };
    assert_eq!(refusal.port, "door");
    assert_eq!(refusal.opener, id(OUT));
    assert_eq!(refusal.tried, Some(plug_to(ROOM, "take")));
    let Why::NotOpened(error) = &refusal.why else {
        panic!("{:?}", refusal.why);
    };
    let line = refusal.to_string();
    assert!(!line.contains('\n') && line.contains("`door`"));
    assert!(line.contains(&id(OUT).to_string()));
    assert!(line.contains(&plug_to(ROOM, "take").to_string()));
    assert!(line.contains(&error.to_string()));
    gate.stop().await;
}

// A cell two walls deep is reached through each wall in turn.

/// `out` outside; `hall` holds `wing`, which holds `room`; `hall.door` admits `out` and leads to
/// `wing.door`, which leads to `room.take`.
struct Deep<'a, B: Body> {
    world: World<'a, B>,
    out: Node<B>,
    hall: Node<B>,
    events: Events,
    hall_reports: Reports,
    wing_reports: Reports,
}

impl<'a, B: Body> Deep<'a, B> {
    async fn new(body: &'a B, wing_admits: &[u8]) -> Self {
        let mut world = World::new(body);
        let (to, events) = channel();
        let (out, hall, wing, room) = (
            made::<B>(OUT, "out"),
            made::<B>(HALL, "hall"),
            made::<B>(WING, "wing"),
            made::<B>(ROOM, "room"),
        );
        hold(&*hall, wing.identity()).unwrap();
        hold(&*wing, room.identity()).unwrap();
        plug(&*out, "news", HALL, "door");
        plug(&*hall, "door", WING, "door");
        plug(&*wing, "door", ROOM, "take");
        admit(&*hall, "door", &[OUT]);
        admit(&*wing, "door", wing_admits);
        admit(&*room, "take", &[WING]);
        world.run(&out, None, Answerers::new()).await;
        let hall_reports = world.run(&hall, None, Answerers::new()).await;
        let wing_reports = world.run(&wing, Some(&hall), Answerers::new()).await;
        let answerers = taker("take", room.identity(), &to);
        world.run(&room, Some(&wing), answerers).await;
        Self {
            world,
            out,
            hall,
            events,
            hall_reports,
            wing_reports,
        }
    }
}

pub async fn two_walls_deep<B: Body>(body: &B) {
    let mut deep = Deep::new(body, &[HALL]).await;
    let sent = deep.world.send(&deep.out, "news", &[b"a"]).await;
    assert_eq!(sent, Ok(Ok(())));
    let got = message(&mut deep.events).await;
    assert_eq!(got.body(), b"a");
    assert_eq!(
        got.hops(),
        [
            hop((OUT, "news"), (HALL, "door")),
            hop((HALL, "door"), (WING, "door")),
            hop((WING, "door"), (ROOM, "take"))
        ]
    );
    deep.world.stop().await;
}

pub async fn refused_at_the_inner_wall<B: Body>(body: &B) {
    let mut deep = Deep::new(body, &[]).await;
    let sent = deep.world.send(&deep.out, "news", &[b"a"]).await.unwrap();
    let Err(conky_wire::Error::Refused { reason, .. }) = sent else {
        panic!("{sent:?}");
    };
    assert_eq!(reason, Reason::Wall);
    assert!(nothing(&mut deep.events));
    // The inner holder reports its own list, the outer one the refusal by the inner.
    assert_eq!(
        *deep.wing_reports.lock().unwrap(),
        [Refusal {
            port: "door".into(),
            opener: id(HALL),
            tried: None,
            why: Why::NotAdmitted,
        }]
    );
    let reports = deep.hall_reports.lock().unwrap().clone();
    let [refusal] = &reports[..] else {
        panic!("{reports:?}");
    };
    assert_eq!((refusal.port.as_str(), refusal.opener), ("door", id(OUT)));
    assert_eq!(refusal.tried, Some(plug_to(WING, "door")));
    let Why::NotOpened(PortError::Refused { reason, .. }) = &refusal.why else {
        panic!("{:?}", refusal.why);
    };
    assert_eq!(*reason, PortReason::Admit);
    deep.world.stop().await;
}

pub async fn the_inner_holder_cannot_be_skipped<B: Body>(body: &B) {
    let mut deep = Deep::new(body, &[HALL]).await;
    // `hall` plugs a wall port straight to `room`, which admits only `wing` at the link.
    plug(&*deep.hall, "post", ROOM, "take");
    let defaulted = deep
        .world
        .send(&deep.hall, "post", &[b"a"])
        .await
        .unwrap_err();
    assert_eq!(defaulted.tried, Some(plug_to(ROOM, "take")));
    assert_eq!(defaulted.why, conky_plug::Why::Failed(link_refusal(ROOM)));
    assert!(nothing(&mut deep.events));
    deep.world.stop().await;
}

// Every error says what to do next.

pub async fn an_error_about_a_wall_port<B: Body>(body: &B) {
    let mut world = World::new(body);
    let (to, _events) = channel();
    let hall = made::<B>(HALL, "hall");
    let err = world
        .try_run(&hall, None, taker("dor", id(HALL), &to))
        .await
        .unwrap_err();
    let Error::NotAnInput { port, .. } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(port, "dor");
    let line = err.to_string();
    assert!(!line.contains('\n') && line.contains("`dor`"));
    for listed in [
        "in0 take",
        "in1 greet",
        "wall0 door",
        "wall1 post",
        "wall2 back",
    ] {
        assert!(line.contains(listed), "{line}");
    }
    assert!(!line.contains("news"));
    assert!(line.contains("the wall answers its wall ports"));
    assert!(line.contains("an answerer is given only for an input"));
    assert!(!hall.is_running());
    world.stop().await;
}

// The same wall in one process and across a link.

pub async fn the_exit_test<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    admit(&*gate.room, "take", &[HALL, OUT]);
    // `out` opens `room.take` directly: refused by `room` at the link.
    let addresses = gate.world.dial_of(ROOM);
    let err = conky_port::open_from(
        &*gate.out,
        "news",
        dial_to(ROOM, &addresses),
        "take",
        patience(),
    )
    .await
    .unwrap_err();
    assert_eq!(err, link_refusal(ROOM));
    // `out` sends `a` through `hall.door`: `room` receives it with the two hops.
    assert_eq!(gate.send(&gate.out, &[b"a"]).await, Ok(Ok(())));
    let got = message(&mut gate.events).await;
    assert_eq!(got.body(), b"a");
    assert_eq!(
        got.hops(),
        [
            hop((OUT, "news"), (HALL, "door")),
            hop((HALL, "door"), (ROOM, "take"))
        ]
    );
    assert_eq!(next(&mut gate.events).await, Event::End);
    // `other` opens a wire through `hall.door`: the default, with the refusal `admit`.
    let defaulted = gate.send(&gate.other, &[b"b"]).await.unwrap_err();
    refused_for_admit(&defaulted, OTHER, &[OUT]);
    assert!(nothing(&mut gate.events));
    // `hall`'s report holds one refusal, of `other` at `door`.
    let reports = gate.hall_reports.lock().unwrap().clone();
    assert_eq!(reports.len(), 1);
    assert_eq!(
        (reports[0].port.as_str(), reports[0].opener, &reports[0].why),
        ("door", id(OTHER), &Why::NotAdmitted)
    );
    gate.stop().await;
}

// A finish says what lies beyond every wall, and where it cannot say so, the wall reports.

pub async fn a_finish_through_two_walls<B: Body>(body: &B) {
    let mut deep = Deep::new(body, &[HALL]).await;
    let sent = deep.world.send(&deep.out, "news", &[b"a"]).await;
    assert_eq!(sent, Ok(Ok(())));
    let got = message(&mut deep.events).await;
    assert_eq!((got.body(), got.hops().len()), (&b"a"[..], 3));
    assert_eq!(next(&mut deep.events).await, Event::End);
    assert!(deep.hall_reports.lock().unwrap().is_empty());
    assert!(deep.wing_reports.lock().unwrap().is_empty());
    deep.world.stop().await;
}

pub async fn a_finish_refused_further_in<B: Body>(body: &B) {
    let deep = Deep::new(body, &[]).await;
    let sent = deep.world.send(&deep.out, "news", &[b"a"]).await.unwrap();
    let Err(conky_wire::Error::Refused { reason, .. }) = sent else {
        panic!("{sent:?}");
    };
    assert_eq!(reason, Reason::Wall);
    let reports = deep.hall_reports.lock().unwrap().clone();
    let [refusal] = &reports[..] else {
        panic!("{reports:?}");
    };
    let Why::NotOpened(PortError::Refused { reason, .. }) = &refusal.why else {
        panic!("{:?}", refusal.why);
    };
    assert_eq!(*reason, PortReason::Admit);
    assert_eq!(refusal.tried, Some(plug_to(WING, "door")));
    deep.world.stop().await;
}

// Paths the scenarios do not name: what lies beyond fails after it admitted the wall.

/// An answerer for `take` that tells `to` the stream is admitted, and holds it for a while.
fn admitting_only<E: Endpoint>(own: Identity, to: &UnboundedSender<Event>) -> Answerers<E> {
    let to = to.clone();
    Answerers::new().at("take", move |incoming| {
        let to = to.clone();
        async move {
            let _receiver = Receiver::new(incoming, own);
            let _ = to.send(Event::End);
            tokio::time::sleep(Duration::from_millis(700)).await;
        }
    })
}

/// An answerer for `take` that takes one message, and then refuses the stream before the end.
fn refusing_at_the_end<E: Endpoint>(own: Identity, to: &UnboundedSender<Event>) -> Answerers<E> {
    let to = to.clone();
    Answerers::new().at("take", move |incoming| {
        let to = to.clone();
        async move {
            let mut receiver = Receiver::new(incoming, own);
            if let Ok(Some(message)) = receiver.receive().await {
                let _ = to.send(Event::Got(message));
            }
            let _ = receiver
                .refuse_with(Reason::Route, "refused at the end")
                .await;
        }
    })
}

/// An answerer for `take` that reads every message, and then does not answer for a while.
fn stalling<E: Endpoint>(own: Identity, to: &UnboundedSender<Event>) -> Answerers<E> {
    let to = to.clone();
    Answerers::new().at("take", move |incoming| {
        let to = to.clone();
        async move {
            let mut receiver = Receiver::new(incoming, own).holding_done();
            while let Ok(Some(message)) = receiver.receive().await {
                let _ = to.send(Event::Got(message));
            }
            tokio::time::sleep(Duration::from_millis(700)).await;
        }
    })
}

pub async fn a_far_cell_that_closes_after_admission<B: Body>(body: &B) {
    let mut gate = Gate::beyond(body, Duration::from_secs(10), |room, to| {
        Some(admitting_only(room.identity(), to))
    })
    .await;
    let Wired::Open(mut sender, _) =
        conky_wire::open(&*gate.out, "news", &gate.world.settings(), patience())
            .await
            .unwrap()
    else {
        panic!("the wall port was not opened");
    };
    // The wall opened the wire on at once, and the far cell then stops.
    assert_eq!(next(&mut gate.events).await, Event::End);
    gate.room.stop().await;
    let _ = sender.send(Message::new(b"a".to_vec())).await;
    let finished = sender.finish(patience()).await;
    let Err(WireError::Refused { reason, .. }) = finished else {
        panic!("{finished:?}");
    };
    assert_eq!(reason, Reason::Wall);
    let reports = gate.hall_reports.lock().unwrap().clone();
    let [refusal] = &reports[..] else {
        panic!("{reports:?}");
    };
    assert_eq!(refusal.opener, id(OUT));
    assert_eq!(refusal.tried, Some(plug_to(ROOM, "take")));
    let Why::NotSent(_) = &refusal.why else {
        panic!("{:?}", refusal.why);
    };
    let line = refusal.to_string();
    assert!(!line.contains('\n') && line.contains("could not be sent on"));
    gate.stop().await;
}

pub async fn a_far_cell_that_refuses_at_the_end<B: Body>(body: &B) {
    let mut gate = Gate::beyond(body, Duration::from_secs(10), |room, to| {
        Some(refusing_at_the_end(room.identity(), to))
    })
    .await;
    let sent = gate.send(&gate.out, &[b"a"]).await.unwrap();
    let Err(WireError::Refused { reason, .. }) = sent else {
        panic!("{sent:?}");
    };
    assert_eq!(reason, Reason::Wall);
    assert_eq!(message(&mut gate.events).await.body(), b"a");
    let reports = gate.hall_reports.lock().unwrap().clone();
    let [refusal] = &reports[..] else {
        panic!("{reports:?}");
    };
    assert_eq!(refusal.tried, Some(plug_to(ROOM, "take")));
    let Why::NotFinished(_) = &refusal.why else {
        panic!("{:?}", refusal.why);
    };
    let line = refusal.to_string();
    assert!(!line.contains('\n') && line.contains("could not finish the wire on"));
    gate.stop().await;
}

pub async fn a_message_at_sixteen_hops_at_a_wall<B: Body>(body: &B) {
    let mut gate = Gate::new(body).await;
    let addresses = gate.world.dial_of(HALL);
    let mut opened = conky_port::open_from(
        &*gate.out,
        "news",
        dial_to(HALL, &addresses),
        "door",
        patience(),
    )
    .await
    .unwrap();
    // Fifteen hops of the opener's claim and the one the opener's own wire adds make sixteen.
    let early = format!("{} {}\n", plug_to(OTHER, "news"), plug_to(NOOK, "take")).repeat(15);
    let last = format!("{} {}\n", plug_to(OUT, "news"), plug_to(HALL, "door"));
    let frame = format!("message 16 1\n{early}{last}a");
    opened.stream.write(frame.as_bytes()).await.unwrap();
    opened.stream.finish().await.unwrap();
    let said = String::from_utf8(opened.stream.read_to_end().await.unwrap()).unwrap();
    assert_eq!(said, "refused: hops\n");
    opened.connection.close().await;
    // No message went on.
    while let Ok(event) = gate.events.try_recv() {
        assert!(!matches!(event, Event::Got(_)), "{event:?}");
    }
    let reports = gate.hall_reports.lock().unwrap().clone();
    let [refusal] = &reports[..] else {
        panic!("{reports:?}");
    };
    assert_eq!(refusal.tried, Some(plug_to(ROOM, "take")));
    assert_eq!(refusal.why.reason(), "hops");
    let Why::NotSent(WireError::TooManyHops { output }) = &refusal.why else {
        panic!("{:?}", refusal.why);
    };
    assert_eq!(output, "door");
    gate.stop().await;
}

pub async fn a_deadline_from_onward_ends_a_finish<B: Body>(body: &B) {
    let mut gate = Gate::beyond(body, Duration::from_millis(300), |room, to| {
        Some(stalling(room.identity(), to))
    })
    .await;
    let started = std::time::Instant::now();
    let sent = gate.send(&gate.out, &[b"a"]).await.unwrap();
    let Err(WireError::Refused { reason, .. }) = sent else {
        panic!("{sent:?}");
    };
    assert_eq!(reason, Reason::Wall);
    // The wall gave up at its own deadline, long before the opener's.
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(message(&mut gate.events).await.body(), b"a");
    let reports = gate.hall_reports.lock().unwrap().clone();
    let [refusal] = &reports[..] else {
        panic!("{reports:?}");
    };
    let Why::NotFinished(_) = &refusal.why else {
        panic!("{:?}", refusal.why);
    };
    gate.stop().await;
}
