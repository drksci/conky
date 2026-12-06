//! The suite against the network body on loopback, and the scenarios only it can hold.
mod common;

use common::*;
use conky_link::{
    Address, Connection, Endpoint, Identity, Secret, StreamReader, StreamWriter,
    network::NetworkEndpoint,
};
use std::{net::SocketAddr, process::Command, time::Duration};

/// Where loopback cannot be bound, the network body's tests say so and stop, and the memory
/// body's still run.
fn loopback() -> bool {
    match std::net::UdpSocket::bind("127.0.0.1:0") {
        Ok(_) => true,
        Err(e) => {
            eprintln!(
                "skipped: loopback cannot be bound here ({e}); the network body is not tested"
            );
            false
        }
    }
}

macro_rules! suite {
    ($($name:ident),* $(,)?) => {$(
        #[tokio::test]
        async fn $name() {
            if loopback() {
                common::$name(&Network).await;
            }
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
            if loopback() {
                common::$name(&Network).await;
            }
        }
    )*};
}

spawning!(a_stream_splits_into_halves, the_futures_can_be_spawned);

#[tokio::test]
async fn default_settings() {
    if !loopback() {
        return;
    }
    let e = Network.open(1, base()).await;
    let addresses = e.addresses();
    assert!(!addresses.is_empty());
    for a in addresses {
        let socket: SocketAddr = a.as_str().parse().unwrap();
        assert!(socket.ip().is_loopback(), "{socket} is not loopback");
    }
}

#[tokio::test]
async fn a_caller_opens_it_up() {
    if !loopback() {
        return;
    }
    let listen: SocketAddr = "127.0.0.2:0".parse().unwrap();
    let Ok(e) = NetworkEndpoint::open(&secret(1), base().listen_on(listen)).await else {
        eprintln!("skipped: 127.0.0.2 cannot be bound here");
        return;
    };
    let reported: Vec<SocketAddr> = e
        .addresses()
        .iter()
        .map(|a| a.as_str().parse().unwrap())
        .collect();
    assert!(!reported.is_empty());
    assert!(
        reported.iter().all(|a| a.ip() == listen.ip()),
        "{reported:?}"
    );
}

/// The child half of `addresses_are_handed_to_a_second_process`: it does nothing unless the
/// parent started it with the identity and addresses of the endpoint to dial.
#[tokio::test]
async fn second_process_child() {
    let Ok(target) = std::env::var("CONKY_LINK_DIAL") else {
        return;
    };
    let (identity, addresses) = target.split_once(' ').unwrap();
    let identity = Identity::from_text(identity).unwrap();
    let addresses: Vec<Address> = addresses.split(' ').map(Address::from_text).collect();
    let me = NetworkEndpoint::open(&Secret::from_bytes([9; 32]), base())
        .await
        .unwrap();
    let conn = me
        .dial(identity, &addresses, LABEL, Duration::from_secs(5))
        .await
        .unwrap();
    let mut s = conn.open_stream().await.unwrap();
    s.write(me.identity().to_text().as_bytes()).await.unwrap();
    s.finish().await.unwrap();
    // Stay until the parent has read, so that the close is not mistaken for a loss.
    let mut gone = [0u8; 1];
    let _ = s.read(&mut gone).await;
    me.close().await;
}

#[tokio::test]
async fn addresses_are_handed_to_a_second_process() {
    if !loopback() {
        return;
    }
    let parent = Network.open(2, base().admit(id(9))).await;
    let addresses = parent
        .addresses()
        .iter()
        .map(Address::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["second_process_child", "--exact", "--nocapture"])
        .env(
            "CONKY_LINK_DIAL",
            format!("{} {addresses}", parent.identity()),
        )
        .spawn()
        .unwrap();
    let conn = tokio::time::timeout(Duration::from_secs(10), parent.accept())
        .await
        .expect("the second process did not dial in time")
        .unwrap();
    // The same 32 bytes give the same identity in both processes.
    assert_eq!(conn.remote_identity(), id(9));
    let mut s = conn.accept_stream().await.unwrap();
    let said = s.read_to_end().await.unwrap();
    assert_eq!(
        Identity::from_text(std::str::from_utf8(&said).unwrap()).unwrap(),
        id(9)
    );
    s.write(b"ok").await.unwrap();
    s.finish().await.unwrap();
    let status = tokio::task::spawn_blocking(move || child.wait())
        .await
        .unwrap()
        .unwrap();
    assert!(status.success());
}
