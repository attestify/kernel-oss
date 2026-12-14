//! Compiled teaching definitions; names and namespace are illustrative, not product assignments.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T04, EC-T08, EC-T14
//! Role: implementation

use kernel_oss::error::{Classification, ErrorDefinition, Origin, OriginCode, OriginNamespace};

const LOOKUP_FAILED: Classification = Classification::new(
    OriginNamespace::try_new_static("user-application", Origin::Gateway("find-user-gw"))
        .expect("valid fixed teaching namespace"),
    OriginCode::try_new_static("lookup_failed").expect("valid fixed teaching code"),
);
const STORED_IDENTITY_MISMATCH: Classification = Classification::new(
    OriginNamespace::try_new_static("user-application", Origin::Gateway("find-user-gw"))
        .expect("valid fixed teaching namespace"),
    OriginCode::try_new_static("stored_identity_mismatch").expect("valid fixed teaching code"),
);

/// Selects one already compiled failure definition; occurrence fields remain caller-owned.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T04, EC-T08, EC-T14
/// Role: implementation
pub(crate) enum FindUserErrorDictionary {
    /// Lookup did not complete successfully.
    LookupFailed,
    /// The stored identity differs from the requested identity.
    StoredIdentityMismatch,
}

impl ErrorDefinition for FindUserErrorDictionary {
    fn error(&self) -> Classification {
        match self {
            Self::LookupFailed => LOOKUP_FAILED.clone(),
            Self::StoredIdentityMismatch => STORED_IDENTITY_MISMATCH.clone(),
        }
    }
}

#[cfg(test)]
mod tests;
