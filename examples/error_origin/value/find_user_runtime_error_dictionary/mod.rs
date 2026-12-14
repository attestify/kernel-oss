//! Complete fallible runtime teaching dictionary; getters borrow already prepared entries.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T08, EC-T14
//! Role: implementation

use kernel_oss::error::{Classification, Error, Origin, OriginCode, OriginNamespace};

mod value;
pub(crate) use value::FindUserPreparedErrorDefinition;

/// Owns both prepared teaching definitions after complete successful construction.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08, EC-T14
/// Role: implementation
pub(crate) struct FindUserRuntimeErrorDictionary {
    lookup_failed: FindUserPreparedErrorDefinition,
    stored_identity_mismatch: FindUserPreparedErrorDefinition,
}

impl FindUserRuntimeErrorDictionary {
    /// Prepares the complete fixed set, propagating any actual bounded constructor failure.
    /// No partial dictionary escapes and retrieval performs no lazy preparation.
    pub(crate) fn try_new() -> Result<Self, Error> {
        let namespace =
            OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))?;
        let lookup_failed = FindUserPreparedErrorDefinition::new(Classification::new(
            namespace.clone(),
            OriginCode::try_new("lookup_failed")?,
        ));
        let stored_identity_mismatch = FindUserPreparedErrorDefinition::new(Classification::new(
            namespace,
            OriginCode::try_new("stored_identity_mismatch")?,
        ));
        Ok(Self {
            lookup_failed,
            stored_identity_mismatch,
        })
    }

    /// Borrows the already prepared lookup definition, with no validation or I/O.
    pub(crate) fn lookup_failed(&self) -> &FindUserPreparedErrorDefinition {
        &self.lookup_failed
    }
    /// Borrows the already prepared identity-mismatch definition, with no validation or I/O.
    pub(crate) fn stored_identity_mismatch(&self) -> &FindUserPreparedErrorDefinition {
        &self.stored_identity_mismatch
    }
}

#[cfg(test)]
mod tests;
