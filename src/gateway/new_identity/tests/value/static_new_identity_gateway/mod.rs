//! Deterministic test-only substitution using the actual Kernel contract.
//!
//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: implementation
//! Verification targets: NI-T07, NI-T09, NI-T13
//! Layout: NI-F31
//!
//! Configured outcomes belong only to this fixture, never a production Driver.

use super::super::{Error, NewIdentityGW, NewIdentityResponse, VoidGateway};

#[cfg(test)]
mod tests;

/// Test-owned substitution; ordinary construction accepts one finalized outcome.
pub(crate) struct StaticNewIdentityGateway {
    outcome: Result<NewIdentityResponse, Error>,
}

impl StaticNewIdentityGateway {
    /// Stores the typed test outcome without validation or external effects.
    pub(crate) fn new(outcome: Result<NewIdentityResponse, Error>) -> Self {
        Self { outcome }
    }
}

impl VoidGateway for StaticNewIdentityGateway {
    type Response = NewIdentityResponse;

    /// Returns the configured complete outcome without retaining invocation state.
    fn execute(&self) -> Result<Self::Response, Error> {
        self.outcome.clone()
    }
}

impl NewIdentityGW for StaticNewIdentityGateway {}
