//! What a caller says when it opens an endpoint. Every value has a default; the defaults admit
//! nobody, dial anyone, accept no protocol and listen on loopback.

use core::fmt;
use std::{net::SocketAddr, sync::Arc};

use crate::Identity;

type Decision = dyn Fn(&Identity) -> bool + Send + Sync;

/// How an endpoint is opened.
#[derive(Clone, Default)]
pub struct Settings {
    pub(crate) admitted: Vec<Identity>,
    pub(crate) decision: Option<Arc<Decision>>,
    pub(crate) dialable: Vec<Identity>,
    pub(crate) protocols: Vec<String>,
    pub(crate) listen: Option<SocketAddr>,
}

impl Settings {
    /// Settings with every default: nobody admitted, no protocol accepted, loopback.
    pub fn new() -> Self {
        Self::default()
    }

    /// Admits one identity.
    #[must_use]
    pub fn admit(mut self, identity: Identity) -> Self {
        self.admitted.push(identity);
        self
    }

    /// Admits every identity the function says yes to, as well as those listed.
    #[must_use]
    pub fn decide(mut self, decision: impl Fn(&Identity) -> bool + Send + Sync + 'static) -> Self {
        self.decision = Some(Arc::new(decision));
        self
    }

    /// Lets the endpoint dial one identity. Once any is listed, the endpoint dials only the
    /// identities listed; with none listed it dials any.
    #[must_use]
    pub fn dial(mut self, identity: Identity) -> Self {
        self.dialable.push(identity);
        self
    }

    /// Whether these settings admit any identity or carry a decision, so a caller that keeps
    /// admission somewhere else can refuse them.
    pub fn admits_anyone(&self) -> bool {
        !self.admitted.is_empty() || self.decision.is_some()
    }

    /// Accepts connections for one protocol label.
    #[must_use]
    pub fn accept_protocol(mut self, label: impl Into<String>) -> Self {
        self.protocols.push(label.into());
        self
    }

    /// The address the network body listens on. The memory body ignores it. Without it the
    /// network body listens on the loopback address only, on a port the system chooses.
    #[must_use]
    pub fn listen_on(mut self, address: SocketAddr) -> Self {
        self.listen = Some(address);
        self
    }

    /// The check made before any dial, shared by both bodies so that they refuse alike.
    pub(crate) fn dialling(&self) -> Dialling {
        Dialling(self.dialable.clone())
    }

    pub(crate) fn admission(&self) -> Admission {
        Admission {
            admitted: self.admitted.clone(),
            decision: self.decision.clone(),
        }
    }
}

impl fmt::Debug for Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settings")
            .field("admitted", &self.admitted)
            .field("decision", &self.decision.as_ref().map(|_| "a function"))
            .field("dialable", &self.dialable)
            .field("protocols", &self.protocols)
            .field("listen", &self.listen)
            .finish()
    }
}

/// Who an endpoint lets in. Shared by both bodies so that they decide alike.
#[derive(Clone)]
pub(crate) struct Admission {
    admitted: Vec<Identity>,
    decision: Option<Arc<Decision>>,
}

impl Admission {
    pub(crate) fn admits(&self, identity: &Identity) -> bool {
        self.admitted.contains(identity) || self.decision.as_ref().is_some_and(|d| d(identity))
    }
}

impl fmt::Debug for Admission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Admission")
            .field("admitted", &self.admitted)
            .finish_non_exhaustive()
    }
}

/// Whom an endpoint may dial. Shared by both bodies. Empty means any.
#[derive(Clone, Debug)]
pub(crate) struct Dialling(Vec<Identity>);

impl Dialling {
    pub(crate) fn check(&self, identity: &Identity) -> crate::Result<()> {
        if self.0.is_empty() || self.0.contains(identity) {
            Ok(())
        } else {
            Err(crate::Error::NotDialable {
                identity: *identity,
            })
        }
    }
}
