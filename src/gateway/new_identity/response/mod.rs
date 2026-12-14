//! Parent-owned New Identity success payload and consuming finalization.
//!
//! Blueprint: kernel-new-identity-gw@0.2.0
//! Blueprint type: gateway
//! Role: response
//! Verification targets: NI-T01, NI-T02, NI-T03, NI-T04, NI-T05, NI-T06, NI-T10, NI-T11, NI-T12, NI-T13, NI-T16
//! Layout: NI-F03
//!
//! The payload contains exactly the supplied non-nil Kernel ULID. Construction
//! performs no generation, parsing, clock observation, entropy acquisition or I/O.

use crate::error::{Error, Kind};
use crate::ulid::ULID;
use std::fmt;

#[cfg(test)]
mod tests;

/// Finalized New Identity result containing exactly one non-nil Kernel ULID.
///
/// Construction does not prove uniqueness, freshness, persistence, association
/// with a resource or delivery. Debug is redacted; explicit access borrows the
/// stored value. There is no unchecked constructor, Default or mutable accessor.
///
/// # Examples
///
/// ```
/// use kernel_oss::gateway::new_identity::NewIdentityResponse;
/// use kernel_oss::ulid::ULID;
///
/// let candidate = ULID::from_parts(1, 42);
/// let response = NewIdentityResponse::builder()
///     .identity(candidate)
///     .try_build()
///     .expect("nonzero identity finalizes");
/// assert_eq!(*response.identity(), candidate);
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct NewIdentityResponse {
    identity: ULID,
}

impl NewIdentityResponse {
    /// Starts an empty builder through [`NewIdentityResponseBuilder::new`].
    pub fn builder() -> NewIdentityResponseBuilder {
        NewIdentityResponseBuilder::new()
    }

    /// Borrows the exact finalized, non-nil ULID without exposing mutation.
    pub fn identity(&self) -> &ULID {
        &self.identity
    }
}

impl fmt::Debug for NewIdentityResponse {
    /// Emits the fixed redaction without inspecting the identity's formatting.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("NewIdentityResponse([REDACTED])")
    }
}

/// Pending construction state; Default and new both leave the candidate absent.
///
/// Setters only collect input. Each cloned builder finalizes independently.
#[derive(Clone, Default)]
pub struct NewIdentityResponseBuilder {
    identity: Option<ULID>,
}

impl NewIdentityResponseBuilder {
    /// Creates an empty builder by delegating to [`Default`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the pending candidate without validation or defaulting.
    ///
    /// The consuming setter accepts an already constructed Kernel ULID; the last
    /// supplied candidate governs finalization, including a supplied nil value.
    pub fn identity(mut self, identity: ULID) -> Self {
        self.identity = Some(identity);
        self
    }

    /// Consumes pending state, checking presence before non-nil, then finalizes.
    ///
    /// # Errors
    ///
    /// Returns System/InvalidInput with initially absent Classification and
    /// exactly "A new identity response requires an identity." when absent, or
    /// "A new identity response cannot contain a nil identity." when nil.
    /// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
    /// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
    /// Kernel contract targets: EC-T16
    /// Role: implementation
    pub fn try_build(mut self) -> Result<NewIdentityResponse, Error> {
        let identity = self.validate_identity()?;
        Ok(NewIdentityResponse { identity })
    }

    /// Takes the sole required field and enforces the Response's non-nil rule.
    fn validate_identity(&mut self) -> Result<ULID, Error> {
        let identity = self.identity.take().ok_or_else(|| {
            Error::for_system(
                Kind::InvalidInput,
                "A new identity response requires an identity.",
            )
        })?;
        if identity.value() == 0 {
            return Err(Error::for_system(
                Kind::InvalidInput,
                "A new identity response cannot contain a nil identity.",
            ));
        }
        Ok(identity)
    }
}

impl fmt::Debug for NewIdentityResponseBuilder {
    /// Emits the same fixed redaction for absent, nil and valid candidates.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("NewIdentityResponseBuilder([REDACTED])")
    }
}
