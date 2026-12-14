//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T08
//! Role: implementation

use crate::error::{Classification, ErrorDefinition};

#[cfg(test)]
mod tests;

impl<T: ErrorDefinition + ?Sized> ErrorDefinition for &T {
    fn error(&self) -> Classification {
        <T as ErrorDefinition>::error(*self)
    }
}
