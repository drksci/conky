//! Identity and the secret, which are the same on every body and every target.
use conky_link::{Error, Identity, Secret};

#[test]
fn the_same_secret_gives_the_same_identity() {
    let one = Secret::from_bytes([5; 32]).identity();
    let two = Secret::from_bytes([5; 32]).identity();
    assert_eq!(one, two);
    assert_eq!(Identity::from_text(&one.to_text()).unwrap(), two);
    assert_ne!(one, Secret::from_bytes([6; 32]).identity());
}

#[test]
fn the_identity_of_a_known_secret_is_the_published_public_key() {
    // RFC 8032, section 7.1, test 1.
    let secret = [
        0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c,
        0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae,
        0x7f, 0x60,
    ];
    assert_eq!(
        Secret::from_bytes(secret).identity().to_text(),
        "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
    );
}

#[test]
fn an_identity_that_is_not_one() {
    let valid = Secret::from_bytes([5; 32]).identity().to_text();
    let cases = [
        String::new(),
        valid[..63].to_owned(),
        format!("{valid}0"),
        valid.to_uppercase(),
        format!("g{}", &valid[1..]),
        // 64 hexadecimal characters that do not decompress to a point on the curve.
        "02".repeat(32),
    ];
    for text in cases {
        let err = Identity::from_text(&text).unwrap_err();
        assert!(matches!(err, Error::BadIdentity { .. }), "{text}");
        let said = err.to_string();
        assert!(
            said.contains("64 lowercase hexadecimal characters"),
            "{said}"
        );
    }
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn a_fresh_key_on_a_native_target() {
    let one = Secret::generate().unwrap();
    let two = Secret::generate().unwrap();
    assert_ne!(one.identity(), two.identity());
}

#[test]
fn a_secret_is_never_printed() {
    let bytes = [7u8; 32];
    let secret = Secret::from_bytes(bytes);
    let shown = format!("{secret:?} {secret:#?}");
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    assert!(!shown.contains(&hex));
    assert!(!shown.contains("[7, 7, 7"));
    assert!(shown.contains(&secret.identity().to_text()));
}
