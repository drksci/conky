//! The link's own errors. Each message says what was wrong and what to do next, in one line.

use core::fmt;

use crate::Identity;

/// What went wrong, in the link's own words. No dependency's error text is passed on by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Text read as an identity is not one.
    BadIdentity {
        /// What is wrong with the text.
        why: &'static str,
    },
    /// Text read as an address is not one this body reads.
    BadAddress {
        /// The text as given.
        text: String,
    },
    /// A dial was given no address.
    NoAddress,
    /// Nothing answered the dial in the time allowed.
    NothingAnswered {
        /// The identity that was dialled.
        identity: Identity,
        /// The addresses tried, as text.
        addresses: String,
    },
    /// An endpoint answered at the address, but it is not the one named.
    WrongEndpoint {
        /// The identity that was dialled.
        identity: Identity,
        /// The address that was dialled.
        address: String,
    },
    /// The endpoint dialled does not admit this one.
    Refused {
        /// The identity that refused.
        by: Identity,
    },
    /// This endpoint was opened to dial only the identities its caller listed, and this is not one.
    NotDialable {
        /// The identity that was to be dialled.
        identity: Identity,
    },
    /// The endpoint dialled does not accept the protocol label.
    ProtocolRefused {
        /// The label that was refused.
        label: String,
    },
    /// This endpoint, connection or stream is closed.
    Closed,
    /// The other end closed before the stream was finished.
    PeerClosed,
    /// The link was cut or dropped before the stream was finished.
    LinkLost,
    /// No bytes arrived in the time the caller allowed.
    TimedOut,
    /// The network body could not start.
    Unavailable {
        /// What could not be done.
        what: String,
    },
}

/// The link's result type.
pub type Result<T> = core::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadIdentity { why } => write!(
                f,
                "not an identity ({why}): an identity is 64 lowercase hexadecimal characters that spell a public key, so copy it again from the endpoint that owns it"
            ),
            Self::BadAddress { text } => write!(
                f,
                "`{text}` is not an address this body reads: pass an address exactly as the other endpoint reports it, such as 127.0.0.1:4000"
            ),
            Self::NoAddress => write!(
                f,
                "no address was given: this layer does not find peers, so pass an address with the identity"
            ),
            Self::NothingAnswered {
                identity,
                addresses,
            } => write!(
                f,
                "nothing answered for {identity} at {addresses}: either nothing listens there or the endpoint there is not the one named, so check the address and the identity"
            ),
            Self::WrongEndpoint { identity, address } => write!(
                f,
                "the endpoint at {address} is not the one named ({identity}): ask the other side for its current identity and address"
            ),
            Self::Refused { by } => write!(
                f,
                "{by} refused this endpoint: ask its owner to admit this identity, or dial another endpoint"
            ),
            Self::NotDialable { identity } => write!(
                f,
                "{identity} is not one this endpoint may dial: it was opened to dial only the identities its caller listed, so list this identity when opening it or dial another"
            ),
            Self::ProtocolRefused { label } => write!(
                f,
                "the protocol `{label}` was refused: the other endpoint does not accept that label, so dial it with a label it accepts"
            ),
            Self::Closed => write!(f, "this endpoint is closed: open a new one to go on"),
            Self::PeerClosed => write!(
                f,
                "the other end closed before the stream was finished: dial again if more is needed"
            ),
            Self::LinkLost => write!(
                f,
                "the link was lost before the stream was finished and bytes may be missing: dial again and start over"
            ),
            Self::TimedOut => write!(
                f,
                "no bytes arrived in the time allowed: the link may have stalled, so read again or close it and dial again"
            ),
            Self::Unavailable { what } => write!(
                f,
                "the network body could not start ({what}): check that the address to listen on is free and belongs to this machine"
            ),
        }
    }
}

impl core::error::Error for Error {}
