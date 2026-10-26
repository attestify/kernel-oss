//! Deterministic test-only substitution using the actual Kernel contract.
//!
//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: implementation
//! Verification targets: NI-T08, NI-T09, NI-T13
//! Layout: NI-F33
//!
//! Configured outcomes belong only to this fixture, never a production Driver.

use super::super::{
    AsyncNewIdentityGW, AsyncVoidGateway, Error, NewIdentityResponse, ResponseFuture,
};

#[cfg(test)]
mod tests;

/// Test-owned substitution; ordinary construction accepts one finalized outcome.
pub(crate) struct AsyncStaticNewIdentityGateway {
    outcome: Result<NewIdentityResponse, Error>,
}

impl AsyncStaticNewIdentityGateway {
    /// Stores the typed test outcome without validation or external effects.
    pub(crate) fn new(outcome: Result<NewIdentityResponse, Error>) -> Self {
        Self { outcome }
    }
}

impl AsyncVoidGateway for AsyncStaticNewIdentityGateway {
    type Response = NewIdentityResponse;

    /// Returns an owned, ready Send future with the configured complete outcome.
    fn execute<'a>(&'a self) -> ResponseFuture<'a, Self::Response> {
        let outcome = self.outcome.clone();
        Box::pin(async move { outcome })
    }
}

impl AsyncNewIdentityGW for AsyncStaticNewIdentityGateway {}
