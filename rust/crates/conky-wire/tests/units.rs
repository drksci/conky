//! A message, and the limits of this layer: what needs no link.
use conky_wire::{MAX_BODY, MAX_HOPS, Message};

#[test]
fn a_message_is_made() {
    let message = Message::new(b"hello".to_vec());
    assert_eq!(message.body(), b"hello");
    assert!(message.hops().is_empty());
    assert_eq!(message.clone().into_body(), b"hello");
    // A string or a slice of bytes makes one as well, and an empty body is allowed.
    assert_eq!(Message::new("hello"), message);
    assert!(Message::new(Vec::new()).body().is_empty());
}

#[test]
fn the_limits_are_constants() {
    assert_eq!((MAX_BODY, MAX_HOPS), (1_048_576, 16));
}
