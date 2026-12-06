//! One test that holds the two bodies side by side.
mod common;

use common::*;
use conky_link::{Connection, Endpoint, StreamReader, StreamWriter, memory::Mesh};
use std::time::Duration;

/// Dials, exchanges bytes both ways, closes, and says what the caller saw, in order.
async fn exchange<B: Body>(body: &B) -> Vec<String> {
    let mut seen = Vec::new();
    let b = body.open(2, base().admit(id(1))).await;
    let a = body.open(1, base()).await;
    let addrs = b.addresses();
    let (from_a, at_b) = tokio::join!(
        a.dial(b.identity(), &addrs, LABEL, Duration::from_secs(1)),
        b.accept()
    );
    let (from_a, at_b) = (from_a.unwrap(), at_b.unwrap());
    seen.push(format!(
        "a sees {}",
        from_a.remote_identity() == b.identity()
    ));
    seen.push(format!("b sees {}", at_b.remote_identity() == a.identity()));
    let opener = async {
        let mut s = from_a.open_stream().await.unwrap();
        s.write(b"ask").await.unwrap();
        s.finish().await.unwrap();
        let answer = s.read_to_end().await.unwrap();
        (s, answer)
    };
    let accepter = async {
        let mut s = at_b.accept_stream().await.unwrap();
        let asked = s.read_to_end().await.unwrap();
        s.write(b"answer").await.unwrap();
        s.finish().await.unwrap();
        (s, asked)
    };
    let ((_s1, answer), (_s2, asked)) = tokio::join!(opener, accepter);
    seen.push(format!("b read {}", String::from_utf8(asked).unwrap()));
    seen.push(format!("a read {}", String::from_utf8(answer).unwrap()));
    b.close().await;
    let gone = a
        .dial(b.identity(), &addrs, LABEL, Duration::from_millis(300))
        .await;
    seen.push(format!(
        "after close: nothing answered {}",
        matches!(gone, Err(conky_link::Error::NothingAnswered { .. }))
    ));
    seen
}

#[tokio::test]
async fn the_same_exchange_over_both_bodies() {
    let memory = exchange(&Memory(Mesh::new())).await;
    if std::net::UdpSocket::bind("127.0.0.1:0").is_err() {
        eprintln!("skipped: loopback cannot be bound here; the network body is not tested");
        return;
    }
    let network = exchange(&Network).await;
    assert_eq!(memory, network);
}
