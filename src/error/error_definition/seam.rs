use crate::error::Classification;

/// Pure access to one already prepared semantic identity, with no input supertraits.
///
/// Implementers return an owned prepared pair without validation, registration,
/// dictionary construction or I/O. This is an implementer obligation, not an
/// effect guarantee enforced for arbitrary implementations by the compiler.
///
/// # Examples
///
/// ```
/// use kernel_oss::error::{Origin, Classification, ErrorDefinition, OriginCode, OriginNamespace};
/// let prepared = Classification::new(
///     OriginNamespace::try_new("example", Origin::Kernel("error")).expect("fixed namespace"),
///     OriginCode::try_new("lookup_failed").expect("fixed code"),
/// );
/// let definition: &dyn ErrorDefinition = &prepared;
/// assert_eq!(definition.error(), prepared);
/// ```
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08
/// Role: software-seam
pub trait ErrorDefinition {
    /// Returns one complete owned Classification from this prepared definition.
    fn error(&self) -> Classification;
}
