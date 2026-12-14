//! Instrument fidelity only; these effects are test-only, not production definition behavior.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T19
//! Role: implementation

use kernel_oss::error::{Classification, ErrorDefinition};
use std::cell::Cell;

/// Observes each actual trait retrieval through an externally owned counter.
/// It deliberately implements none of Clone/Debug/Default/Send/Sync as input bounds.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T19
/// Role: implementation
pub(crate) struct RetrievalProbe<'counter> {
    classification: Classification,
    count: &'counter Cell<usize>,
}

impl<'counter> RetrievalProbe<'counter> {
    /// Owns the prepared pair and borrows the counter without observing or changing it.
    pub(crate) fn new(classification: Classification, count: &'counter Cell<usize>) -> Self {
        Self {
            classification,
            count,
        }
    }
}

impl ErrorDefinition for RetrievalProbe<'_> {
    fn error(&self) -> Classification {
        self.count.set(self.count.get() + 1);
        self.classification.clone()
    }
}

#[cfg(test)]
mod tests;
