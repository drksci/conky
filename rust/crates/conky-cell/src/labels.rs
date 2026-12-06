//! The further protocol labels a layer above registers with a cell, each with what answers it.

use core::future::Future;
use std::sync::Arc;

use conky_link::Endpoint;

use crate::{Error, LABEL, Result, life::Answer};

/// Protocol labels beyond the cell's own, each with an answerer: work handed every admitted
/// connection made for that label. It is driven within the cell's life, so a layer above starts
/// no thread and no runtime. A label is registered once, and `conky/cell/1` is the cell's own.
pub struct Labels<E: Endpoint> {
    answering: Vec<(String, Answer<E::Connection>)>,
}

impl<E: Endpoint> Labels<E> {
    /// No further label.
    pub fn new() -> Self {
        Self {
            answering: Vec::new(),
        }
    }

    /// Registers a label and what answers its connections. A label that cannot be registered is
    /// refused when the cell is started.
    #[must_use]
    pub fn at<F>(
        mut self,
        label: impl Into<String>,
        answer: impl Fn(E::Connection) -> F + Send + Sync + 'static,
    ) -> Self
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.answering
            .push((label.into(), Arc::new(move |c| Box::pin(answer(c)))));
        self
    }

    /// The labels, each once and none of them the cell's own, or the first that is not.
    pub(crate) fn checked(self) -> Result<Vec<(String, Answer<E::Connection>)>> {
        for (i, (label, _)) in self.answering.iter().enumerate() {
            if label == LABEL || self.answering[..i].iter().any(|(other, _)| other == label) {
                return Err(Error::BadLabel {
                    label: label.clone(),
                });
            }
        }
        Ok(self.answering)
    }
}

impl<E: Endpoint> Default for Labels<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: Endpoint> core::fmt::Debug for Labels<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list()
            .entries(self.answering.iter().map(|(label, _)| label))
            .finish()
    }
}
