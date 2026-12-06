//! The suite against the memory body, and the scenarios only the memory body can hold.
mod common;

use common::*;
use conky_link::{
    Address, Connection, Endpoint, Error, StreamReader, StreamWriter,
    memory::{MemoryEndpoint, Mesh},
};
use std::time::Duration;

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            common::$name(&Memory(Mesh::new())).await;
        }
    )*};
}

suite!(
    each_end_knows_the_other,
    the_wrong_endpoint_answers,
    a_listed_caller_is_admitted,
    a_listed_identity_is_dialled,
    an_unlisted_identity_is_not_dialled,
    any_identity_by_default,
    a_decided_caller_is_admitted,
    an_unlisted_caller_is_refused,
    nobody_is_admitted_by_default,
    a_protocol_the_endpoint_does_not_speak,
    a_megabyte_arrives_unchanged,
    both_directions,
    two_streams_at_once,
    the_other_end_closes_without_finishing,
    nobody_there,
    closed_and_dialled_again,
    closing_one_leaves_the_others,
    a_dial_with_no_address,
    using_a_closed_endpoint_is_an_error,
    an_endpoint_is_printed,
);

macro_rules! spawning {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
        async fn $name() {
            common::$name(&Memory(Mesh::new())).await;
        }
    )*};
}

spawning!(a_stream_splits_into_halves, the_futures_can_be_spawned);

async fn linked() -> (
    <MemoryEndpoint as Endpoint>::Connection,
    <MemoryEndpoint as Endpoint>::Connection,
    (MemoryEndpoint, MemoryEndpoint),
) {
    let body = Memory(Mesh::new());
    let b = body.open(2, base().admit(id(1))).await;
    let a = body.open(1, base()).await;
    let addrs = b.addresses();
    let (from_a, at_b) = tokio::join!(
        a.dial(b.identity(), &addrs, LABEL, Duration::from_secs(1)),
        b.accept()
    );
    (from_a.unwrap(), at_b.unwrap(), (a, b))
}

#[tokio::test]
async fn cut_in_the_middle() {
    let (from_a, at_b, _keep) = linked().await;
    from_a.link().cut_after(500);
    let mut writer = from_a.open_stream().await.unwrap();
    writer.write(&[1u8; 500]).await.unwrap();
    // The cut falls half way through the stream's bytes.
    assert_eq!(
        writer.write(&[2u8; 500]).await.unwrap_err(),
        Error::LinkLost
    );
    let mut reader = at_b.accept_stream().await.unwrap();
    let err = reader.read_to_end().await.unwrap_err();
    assert_eq!(err, Error::LinkLost);
    assert!(err.to_string().contains("link was lost"));
    // Once failed, a read never turns into an end.
    let mut one = [0u8; 1];
    assert_eq!(reader.read(&mut one).await.unwrap_err(), Error::LinkLost);
}

#[tokio::test]
async fn cut_at_once() {
    let (from_a, at_b, _keep) = linked().await;
    let mut writer = from_a.open_stream().await.unwrap();
    writer.write(b"before").await.unwrap();
    let mut reader = at_b.accept_stream().await.unwrap();
    from_a.link().cut();
    assert_eq!(reader.read_to_end().await.unwrap_err(), Error::LinkLost);
    assert_eq!(writer.write(b"after").await.unwrap_err(), Error::LinkLost);
    assert_eq!(at_b.accept_stream().await.unwrap_err(), Error::LinkLost);
}

#[tokio::test(start_paused = true)]
async fn a_stalled_link() {
    let (from_a, at_b, _keep) = linked().await;
    let mut writer = from_a.open_stream().await.unwrap();
    writer.write(b"before").await.unwrap();
    let mut reader = at_b.accept_stream().await.unwrap();
    let mut buf = [0u8; 16];
    assert_eq!(reader.read(&mut buf).await.unwrap(), Some(6));
    from_a.link().stall();
    writer.write(b"held").await.unwrap();
    let wait = || tokio::time::sleep(Duration::from_millis(500));
    let err = reader.read_within(&mut buf, wait()).await.unwrap_err();
    assert_eq!(err, Error::TimedOut);
    assert!(
        err.to_string()
            .contains("no bytes arrived in the time allowed")
    );
    // What a stall holds arrives, in order, when it is let go.
    from_a.link().resume();
    assert_eq!(reader.read_within(&mut buf, wait()).await.unwrap(), Some(4));
    assert_eq!(&buf[..4], b"held");
}

#[tokio::test(start_paused = true)]
async fn dropped_bytes_leave_silence_and_no_end() {
    let (from_a, at_b, _keep) = linked().await;
    from_a.link().drop_after(4);
    let mut writer = from_a.open_stream().await.unwrap();
    writer.write(b"abcdefgh").await.unwrap();
    writer.finish().await.unwrap();
    let mut reader = at_b.accept_stream().await.unwrap();
    let mut buf = [0u8; 16];
    let wait = || tokio::time::sleep(Duration::from_millis(500));
    assert_eq!(reader.read_within(&mut buf, wait()).await.unwrap(), Some(4));
    assert_eq!(&buf[..4], b"abcd");
    let err = reader.read_within(&mut buf, wait()).await.unwrap_err();
    assert_eq!(err, Error::TimedOut);
}

#[tokio::test]
async fn a_connection_closed_by_the_caller_is_seen_at_the_other_end() {
    let (from_a, at_b, _keep) = linked().await;
    let mut writer = from_a.open_stream().await.unwrap();
    writer.write(b"x").await.unwrap();
    let mut reader = at_b.accept_stream().await.unwrap();
    from_a.close().await;
    let mut buf = [0u8; 4];
    // What was written before the close is still read, then the close is said.
    assert_eq!(reader.read(&mut buf).await.unwrap(), Some(1));
    assert_eq!(reader.read(&mut buf).await.unwrap_err(), Error::PeerClosed);
    assert_eq!(writer.write(b"y").await.unwrap_err(), Error::Closed);
}

#[tokio::test]
async fn a_dial_names_an_address_the_memory_body_reads() {
    let body = Memory(Mesh::new());
    let a = body.open(1, base()).await;
    let err = a
        .dial(
            id(2),
            &[Address::from_text("127.0.0.1:1")],
            LABEL,
            Duration::from_secs(1),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, Error::BadAddress { .. }), "{err}");
}

#[tokio::test]
async fn two_meshes_know_nothing_of_each_other() {
    let one = Memory(Mesh::new());
    let two = Memory(Mesh::new());
    let b = one.open(2, base().admit(id(1))).await;
    let a = two.open(1, base()).await;
    let err = a
        .dial(b.identity(), &b.addresses(), LABEL, Duration::from_secs(1))
        .await
        .unwrap_err();
    // Addresses are places in one mesh: the same text in another names another endpoint.
    assert!(
        matches!(
            err,
            Error::NothingAnswered { .. } | Error::WrongEndpoint { .. }
        ),
        "{err}"
    );
}
