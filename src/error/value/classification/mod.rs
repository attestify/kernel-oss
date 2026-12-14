//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T03, EC-T08
//! Role: implementation

use crate::error::{ErrorDefinition, OriginCode, OriginNamespace};
use std::fmt;

#[cfg(test)]
mod tests;

/// One already validated namespace/code identity; it contains no occurrence fields or history.
///
/// # Examples
///
/// ```
/// use kernel_oss::error::{Origin, Classification, OriginCode, OriginNamespace};
/// let classification = Classification::new(
///     OriginNamespace::try_new("example", Origin::Kernel("error")).expect("fixed namespace"),
///     OriginCode::try_new("lookup_failed").expect("fixed code"),
/// );
/// assert_eq!(classification.code().as_str(), "lookup_failed");
/// ```
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: implementation
pub struct Classification {
    namespace: OriginNamespace,
    code: OriginCode,
}

impl Classification {
    /// Owns the two valid bounded values without additional cross-field validation.
    ///
    /// # Arguments
    ///
    /// * `namespace` - The already validated namespace.
    /// * `code` - The already validated owned or static-borrowed code.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Classification, OriginCode, OriginNamespace};
    /// const FIXED: Classification = Classification::new(
    ///     OriginNamespace::try_new_static("example", Origin::Kernel("error"))
    ///         .expect("the fixed namespace is valid"),
    ///     OriginCode::try_new_static("operation_failed")
    ///         .expect("the fixed code is valid"),
    /// );
    /// assert_eq!(FIXED.code().as_str(), "operation_failed");
    /// ```
    pub const fn new(namespace: OriginNamespace, code: OriginCode) -> Self {
        Self { namespace, code }
    }

    /// Borrows the complete validated semantic-owner namespace.
    pub fn namespace(&self) -> &OriginNamespace {
        &self.namespace
    }

    /// Borrows the code governed by this namespace.
    pub fn code(&self) -> &OriginCode {
        &self.code
    }
}

impl Clone for Classification {
    fn clone(&self) -> Self {
        Self::new(self.namespace.clone(), self.code.clone())
    }
}

impl fmt::Debug for Classification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Classification")
            .field("namespace", &self.namespace)
            .field("code", &self.code)
            .finish()
    }
}

impl PartialEq for Classification {
    fn eq(&self, other: &Self) -> bool {
        self.namespace == other.namespace && self.code == other.code
    }
}

impl Eq for Classification {}

impl ErrorDefinition for Classification {
    fn error(&self) -> Classification {
        self.clone()
    }
}
