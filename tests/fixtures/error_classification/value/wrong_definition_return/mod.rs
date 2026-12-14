//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T08
//! Role: test
//! Test size: MD
//! Intentionally ill-typed local definition is loaded only by its single matching root; no executable companion or false passing unit test. Compiler rejection is owned by the corresponding root.

use kernel_oss::error::{Error, ErrorDefinition, Kind};

pub(crate) struct WrongDefinitionReturn;

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08
/// Role: test
/// Test size: MD
/// Intentionally ill-typed local definition is loaded only by its single matching root; no executable companion or false passing unit test. Compiler rejection is owned by the corresponding root.
impl ErrorDefinition for WrongDefinitionReturn {
    fn error(&self) -> Error {
        Error::for_system(Kind::Unknown, "wrong signature")
    }
}
