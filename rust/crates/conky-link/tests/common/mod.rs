//! The one suite. Each function is a scenario of `specs/link/spec.md`, written once over the
//! traits and run against the memory body and the network body, each from its own test file.
//! The name of a test is the name of its scenario.
#![allow(dead_code, async_fn_in_trait)]

use std::time::{Duration, Instant};

use conky_link::{
    Address, Connection, Endpoint, Error, Identity, Secret, Settings, Stream, StreamReader,
    StreamWriter,
    memory::{MemoryEndpoint, Mesh},
};

pub const LABEL: &str = "conky/test/0";
pub const OTHER: &str = "conky/other/0";

pub fn secret(seed: u8) -> Secret {
    Secret::from_bytes([seed; 32])
}

pub fn id(seed: u8) -> Identity {
    secret(seed).identity()
}

/// The settings every scenario starts from: the test protocol accepted, nobody admitted.
pub fn base() -> Settings {
    Settings::new().accept_protocol(LABEL)
}

/// What differs between the bodies: how an endpoint is opened and where nothing listens.
pub trait Body {
    type E: Endpoint;
    async fn open(&self, seed: u8, settings: Settings) -> Self::E;
    fn nowhere(&self) -> Address;
}

/// The memory body, each test on a mesh of its own.
pub struct Memory(pub Mesh);

impl Body for Memory {
    type E = MemoryEndpoint;
    async fn open(&self, seed: u8, settings: Settings) -> MemoryEndpoint {
        MemoryEndpoint::open(&self.0, &secret(seed), settings)
    }
    fn nowhere(&self) -> Address {
        Address::from_text("memory:999999")
    }
}

/// The network body on loopback.
#[cfg(feature = "iroh")]
pub struct Network;

#[cfg(feature = "iroh")]
impl Body for Network {
    type E = conky_link::network::NetworkEndpoint;
    async fn open(&self, seed: u8, settings: Settings) -> Self::E {
        Self::E::open(&secret(seed), settings).await.unwrap()
    }
    fn nowhere(&self) -> Address {
        // The discard port: nothing listens there on a test machine.
        Address::from_text("127.0.0.1:9")
    }
}

const SHORT: Duration = Duration::from_millis(300);

fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i * 31 + 7) as u8).collect()
}

/// Two endpoints, `a` (seed 1) admitted by `b` (seed 2), and a connection from a to b.
async fn pair<B: Body>(
    body: &B,
) -> (
    B::E,
    B::E,
    <B::E as Endpoint>::Connection,
    <B::E as Endpoint>::Connection,
) {
    let b = body.open(2, base().admit(id(1))).await;
    let a = body.open(1, base()).await;
    let addrs = b.addresses();
    let (from_a, at_b) = tokio::join!(a.dial(b.identity(), &addrs, LABEL, SHORT), b.accept());
    (a, b, from_a.unwrap(), at_b.unwrap())
}

pub async fn each_end_knows_the_other<B: Body>(body: &B) {
    let (a, b, from_a, at_b) = pair(body).await;
    assert_eq!(from_a.remote_identity(), b.identity());
    assert_eq!(at_b.remote_identity(), a.identity());
    assert_eq!(from_a.protocol(), LABEL);
    assert_eq!(at_b.protocol(), LABEL);
}

pub async fn the_wrong_endpoint_answers<B: Body>(body: &B) {
    let b = body.open(2, base().admit(id(1))).await;
    let c = body.open(3, base().admit(id(1))).await;
    let a = body.open(1, base()).await;
    let started = Instant::now();
    let err = a
        .dial(b.identity(), &c.addresses(), LABEL, Duration::from_secs(1))
        .await
        .unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(
        matches!(&err, Error::WrongEndpoint { identity, .. } if *identity == b.identity()),
        "{err:?}"
    );
    // No connection was made at either endpoint.
    let waiting = tokio::time::timeout(Duration::from_millis(50), c.accept()).await;
    assert!(waiting.is_err(), "c was handed a connection");
}

pub async fn a_listed_caller_is_admitted<B: Body>(body: &B) {
    let (_a, _b, from_a, at_b) = pair(body).await;
    assert_eq!(from_a.remote_identity(), id(2));
    assert_eq!(at_b.remote_identity(), id(1));
}

pub async fn a_decided_caller_is_admitted<B: Body>(body: &B) {
    let wanted = id(4);
    let b = body.open(2, base().decide(move |who| *who == wanted)).await;
    let d = body.open(4, base()).await;
    let e = body.open(5, base()).await;
    let addrs = b.addresses();
    let (admitted, _) = tokio::join!(d.dial(b.identity(), &addrs, LABEL, SHORT), b.accept());
    assert!(admitted.is_ok());
    let refused = e.dial(b.identity(), &b.addresses(), LABEL, SHORT).await;
    assert!(matches!(refused, Err(Error::Refused { .. })));
}

pub async fn an_unlisted_caller_is_refused<B: Body>(body: &B) {
    let b = body.open(2, base().admit(id(1))).await;
    let d = body.open(4, base()).await;
    let addrs = b.addresses();
    let (refused, seen) = tokio::join!(
        d.dial(b.identity(), &addrs, LABEL, SHORT),
        tokio::time::timeout(Duration::from_millis(200), b.accept()),
    );
    let err = refused.unwrap_err();
    assert!(
        matches!(err, Error::Refused { by } if by == b.identity()),
        "{err}"
    );
    assert!(err.to_string().contains("refused"));
    assert!(seen.is_err(), "b was handed a connection from d");
}

pub async fn nobody_is_admitted_by_default<B: Body>(body: &B) {
    let b = body.open(2, Settings::new().accept_protocol(LABEL)).await;
    let a = body.open(1, base()).await;
    let err = a
        .dial(b.identity(), &b.addresses(), LABEL, SHORT)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Refused { .. }), "{err}");
}

pub async fn a_protocol_the_endpoint_does_not_speak<B: Body>(body: &B) {
    let b = body.open(2, base().admit(id(1))).await;
    let a = body.open(1, base()).await;
    let err = a
        .dial(b.identity(), &b.addresses(), OTHER, SHORT)
        .await
        .unwrap_err();
    assert!(
        matches!(&err, Error::ProtocolRefused { label } if label == OTHER),
        "{err}"
    );
    assert!(err.to_string().contains(OTHER));
}

pub async fn a_megabyte_arrives_unchanged<B: Body>(body: &B) {
    let (_a, _b, from_a, at_b) = pair(body).await;
    let data = pattern(1_048_576);
    let write = async {
        let mut s = from_a.open_stream().await.unwrap();
        for chunk in data.chunks(64 * 1024) {
            s.write(chunk).await.unwrap();
        }
        s.finish().await.unwrap();
        s
    };
    let read = async {
        let mut s = at_b.accept_stream().await.unwrap();
        let got = s.read_to_end().await.unwrap();
        // The end of the stream is stable.
        let mut one = [0u8; 1];
        assert_eq!(s.read(&mut one).await.unwrap(), None);
        got
    };
    let (_keep, got) = tokio::join!(write, read);
    assert_eq!(got.len(), data.len());
    assert!(got == data, "the bytes changed on the way");
}

pub async fn both_directions<B: Body>(body: &B) {
    let (_a, _b, from_a, at_b) = pair(body).await;
    let opener = async {
        let mut s = from_a.open_stream().await.unwrap();
        s.write(b"ping").await.unwrap();
        s.finish().await.unwrap();
        s.read_to_end().await.unwrap()
    };
    let accepter = async {
        let mut s = at_b.accept_stream().await.unwrap();
        let mut got = [0u8; 4];
        let mut n = 0;
        while n < 4 {
            n += s.read(&mut got[n..]).await.unwrap().unwrap();
        }
        assert_eq!(&got, b"ping");
        s.write(b"pong").await.unwrap();
        s.finish().await.unwrap();
        s
    };
    let (echoed, _keep) = tokio::join!(opener, accepter);
    assert_eq!(echoed, b"pong");
}

pub async fn two_streams_at_once<B: Body>(body: &B) {
    let (_a, _b, from_a, at_b) = pair(body).await;
    let writer = async {
        let mut one = from_a.open_stream().await.unwrap();
        let mut two = from_a.open_stream().await.unwrap();
        for i in 0..20u8 {
            one.write(&[b'a', i]).await.unwrap();
            two.write(&[b'b', i]).await.unwrap();
        }
        one.finish().await.unwrap();
        two.finish().await.unwrap();
        (one, two)
    };
    let reader = async {
        let mut first = at_b.accept_stream().await.unwrap();
        let mut second = at_b.accept_stream().await.unwrap();
        let (x, y) = (
            first.read_to_end().await.unwrap(),
            second.read_to_end().await.unwrap(),
        );
        // The order the two arrive in is not promised; each holds only its own bytes.
        let mut both = [x, y];
        both.sort();
        both
    };
    let (_keep, [x, y]) = tokio::join!(writer, reader);
    let expect = |tag: u8| (0..20u8).flat_map(|i| [tag, i]).collect::<Vec<_>>();
    assert_eq!(x, expect(b'a'));
    assert_eq!(y, expect(b'b'));
}

pub async fn the_other_end_closes_without_finishing<B: Body>(body: &B) {
    let (_a, b, from_a, at_b) = pair(body).await;
    let mut opened = from_a.open_stream().await.unwrap();
    opened.write(b"unfinished").await.unwrap();
    let mut accepted = at_b.accept_stream().await.unwrap();
    let mut buf = [0u8; 64];
    let n = accepted.read(&mut buf).await.unwrap().unwrap();
    assert_eq!(&buf[..n], b"unfinished");
    let (_, err) = tokio::join!(b.close(), accepted_read_fails(&mut opened));
    assert!(matches!(err, Error::PeerClosed), "{err}");
    assert!(err.to_string().contains("other end closed"));
}

async fn accepted_read_fails<S: Stream>(s: &mut S) -> Error {
    let mut buf = [0u8; 8];
    s.read(&mut buf).await.unwrap_err()
}

pub async fn nobody_there<B: Body>(body: &B) {
    let a = body.open(1, base()).await;
    let started = Instant::now();
    let err = a
        .dial(id(2), &[body.nowhere()], LABEL, Duration::from_secs(1))
        .await
        .unwrap_err();
    let took = started.elapsed();
    assert!(took < Duration::from_secs(3), "took {took:?}");
    assert!(matches!(err, Error::NothingAnswered { .. }), "{err}");
    let said = err.to_string();
    assert!(
        said.contains("nothing answered") && said.contains("check the address"),
        "{said}"
    );
}

pub async fn closed_and_dialled_again<B: Body>(body: &B) {
    let b = body.open(2, base().admit(id(1))).await;
    let a = body.open(1, base()).await;
    let old = b.addresses();
    b.close().await;
    let err = a
        .dial(b.identity(), &old, LABEL, Duration::from_secs(1))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::NothingAnswered { .. }), "{err}");
}

pub async fn closing_one_leaves_the_others<B: Body>(body: &B) {
    // Three endpoints, each connected to both of the others.
    let a = body.open(1, base().admit(id(3))).await;
    let b = body.open(2, base().admit(id(1)).admit(id(3))).await;
    let third = body.open(3, base()).await;
    let (a_addrs, b_addrs) = (a.addresses(), b.addresses());
    let (a_to_b, at_b) = tokio::join!(a.dial(b.identity(), &b_addrs, LABEL, SHORT), b.accept());
    let (a_to_b, at_b) = (a_to_b.unwrap(), at_b.unwrap());
    let (third_to_a, at_a) =
        tokio::join!(third.dial(a.identity(), &a_addrs, LABEL, SHORT), a.accept());
    let (third_to_a, _at_a) = (third_to_a.unwrap(), at_a.unwrap());
    let (third_to_b, at_b_from_third) =
        tokio::join!(third.dial(b.identity(), &b_addrs, LABEL, SHORT), b.accept());
    let (_third_to_b, at_b_from_third) = (third_to_b.unwrap(), at_b_from_third.unwrap());
    assert_eq!(at_b_from_third.remote_identity(), third.identity());
    assert_eq!(third_to_a.remote_identity(), a.identity());

    // Bytes cross a to b before the close, and the close is seen on the connection it ended.
    let before = exchange_once(&a_to_b, &at_b, b"before").await;
    assert_eq!(before, b"before");
    third.close().await;
    let seen = tokio::time::timeout(Duration::from_secs(2), at_b_from_third.accept_stream())
        .await
        .expect("b did not see the close of the third endpoint");
    assert!(seen.is_err());

    // The connection between the other two still carries bytes, both ways, after the close.
    let after = exchange_once(&a_to_b, &at_b, b"still here").await;
    assert_eq!(after, b"still here");
    let back = exchange_once(&at_b, &a_to_b, b"and back").await;
    assert_eq!(back, b"and back");
}

/// Opens a stream on `from`, writes `bytes` and finishes it, and returns what `to` reads.
async fn exchange_once<C: Connection>(from: &C, to: &C, bytes: &[u8]) -> Vec<u8> {
    let opener = async {
        let mut s = from.open_stream().await.unwrap();
        s.write(bytes).await.unwrap();
        s.finish().await.unwrap();
        s
    };
    let accepter = async {
        to.accept_stream()
            .await
            .unwrap()
            .read_to_end()
            .await
            .unwrap()
    };
    let (_keep, got) = tokio::join!(opener, accepter);
    got
}

fn send_all<W: StreamWriter>(mut w: W, data: Vec<u8>) -> tokio::task::JoinHandle<W> {
    tokio::spawn(async move {
        for chunk in data.chunks(32 * 1024) {
            w.write(chunk).await.unwrap();
        }
        w.finish().await.unwrap();
        w
    })
}

/// Both ends of one stream read and write at the same moment, each half in its own task on a
/// multi-thread runtime. One megabyte each way is more than a transport buffers, so a body that
/// could not read while it writes would stop here.
pub async fn a_stream_splits_into_halves<B: Body>(body: &B) {
    let (_a, _b, from_a, at_b) = pair(body).await;
    let (ours, theirs) = (pattern(1_048_576), pattern(1_048_576 + 5));
    let mut opened = from_a.open_stream().await.unwrap();
    // The network body announces a stream with its first bytes.
    opened.write(b"hi").await.unwrap();
    let accepted = at_b.accept_stream().await.unwrap();
    let (mut read_here, write_here) = opened.split();
    let (mut read_there, write_there) = accepted.split();

    let w1 = send_all(write_here, ours.clone());
    let w2 = send_all(write_there, theirs.clone());
    let r1 = tokio::spawn(async move { (read_here.read_to_end().await.unwrap(), read_here) });
    let r2 = tokio::spawn(async move { (read_there.read_to_end().await.unwrap(), read_there) });
    let (got_here, got_there) = (r1.await.unwrap().0, r2.await.unwrap().0);
    let (_w1, _w2) = (w1.await.unwrap(), w2.await.unwrap());
    // `hi` came first on the opened stream.
    assert_eq!(&got_there[..2], b"hi");
    assert!(got_there[2..] == ours[..], "the bytes changed on the way");
    assert!(got_here == theirs, "the bytes changed on the way");
}

/// Everything a caller does with an endpoint is a future that can be spawned: the work runs as
/// tasks on a multi-thread runtime, which only compiles if every future is `Send`.
pub async fn the_futures_can_be_spawned<B: Body>(body: &B) {
    let b = std::sync::Arc::new(body.open(2, base().admit(id(1))).await);
    let a = std::sync::Arc::new(body.open(1, base()).await);
    let addrs = b.addresses();
    let accepting = tokio::spawn({
        let b = b.clone();
        async move {
            let conn = b.accept().await.unwrap();
            let mut s = conn.accept_stream().await.unwrap();
            let got = s.read_to_end().await.unwrap();
            (got, conn, s)
        }
    });
    let dialling = tokio::spawn({
        let (a, identity) = (a.clone(), b.identity());
        async move {
            let conn = a.dial(identity, &addrs, LABEL, SHORT).await.unwrap();
            let mut s = conn.open_stream().await.unwrap();
            s.write(b"from a task").await.unwrap();
            s.finish().await.unwrap();
            (conn, s)
        }
    });
    let (got, _, _) = accepting.await.unwrap();
    let _keep = dialling.await.unwrap();
    assert_eq!(got, b"from a task");
    let (a, b) = (a.clone(), b.clone());
    tokio::spawn(async move {
        a.close().await;
        b.close().await;
    })
    .await
    .unwrap();
}

pub async fn a_dial_with_no_address<B: Body>(body: &B) {
    let a = body.open(1, base()).await;
    let err = a.dial(id(2), &[], LABEL, SHORT).await.unwrap_err();
    assert_eq!(err, Error::NoAddress);
    let said = err.to_string();
    assert!(
        said.contains("does not find peers") && said.contains("address"),
        "{said}"
    );
}

pub async fn using_a_closed_endpoint_is_an_error<B: Body>(body: &B) {
    let b = body.open(2, base()).await;
    b.close().await;
    assert_eq!(b.accept().await.unwrap_err(), Error::Closed);
    let err = b
        .dial(id(1), &[body.nowhere()], LABEL, SHORT)
        .await
        .unwrap_err();
    assert_eq!(err, Error::Closed);
    assert!(err.to_string().contains("closed"));
}

pub async fn an_endpoint_is_printed<B: Body>(body: &B) {
    let bytes = [7u8; 32];
    let e = body.open(7, base()).await;
    let shown = format!("{e:?} {e:#?}");
    assert!(shown.contains(&e.identity().to_text()));
    let secret_hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    assert!(!shown.contains(&secret_hex));
    assert!(!shown.contains("[7, 7, 7"));
}

pub async fn a_listed_identity_is_dialled<B: Body>(body: &B) {
    let b = body.open(2, base().admit(id(1))).await;
    let a = body.open(1, base().dial(id(2))).await;
    let addrs = b.addresses();
    let (dialled, _) = tokio::join!(a.dial(b.identity(), &addrs, LABEL, SHORT), b.accept());
    assert_eq!(dialled.unwrap().remote_identity(), id(2));
}

pub async fn an_unlisted_identity_is_not_dialled<B: Body>(body: &B) {
    let b = body.open(2, base().admit(id(1))).await;
    let c = body.open(3, base().admit(id(1))).await;
    let a = body.open(1, base().dial(id(2))).await;
    let addrs = c.addresses();
    let (err, seen) = tokio::join!(
        a.dial(c.identity(), &addrs, LABEL, SHORT),
        tokio::time::timeout(Duration::from_millis(200), c.accept()),
    );
    let err = err.unwrap_err();
    assert!(
        matches!(&err, Error::NotDialable { identity } if *identity == id(3)),
        "{err:?}"
    );
    assert!(
        err.to_string()
            .contains("only the identities its caller listed")
    );
    assert!(seen.is_err(), "c saw a connection");
    drop(b);
}

pub async fn any_identity_by_default<B: Body>(body: &B) {
    let c = body.open(3, base().admit(id(1))).await;
    let a = body.open(1, base()).await;
    let addrs = c.addresses();
    let (dialled, _) = tokio::join!(a.dial(c.identity(), &addrs, LABEL, SHORT), c.accept());
    assert!(dialled.is_ok());
}
