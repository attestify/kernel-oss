//! One prepared entry; only its dictionary ancestor constructs it.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T08, EC-T14
//! Role: implementation

use kernel_oss::error::{Classification, ErrorDefinition};

/// Owns a complete prepared pair; ordinary callers obtain it through dictionary getters.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08, EC-T14
/// Role: implementation
pub(crate) struct FindUserPreparedErrorDefinition {
    classification: Classification,
}

impl FindUserPreparedErrorDefinition {
    /// Accepts an already valid pair only from the runtime-dictionary owner.
    pub(in crate::value::find_user_runtime_error_dictionary) fn new(
        classification: Classification,
    ) -> Self {
        Self { classification }
    }
}

impl ErrorDefinition for FindUserPreparedErrorDefinition {
    fn error(&self) -> Classification {
        self.classification.clone()
    }
}

#[cfg(test)]
mod tests;
