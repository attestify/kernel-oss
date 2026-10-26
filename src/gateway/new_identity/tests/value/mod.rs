//! Shared test-owned fixture declarations; no production implementation or state.

mod async_static_new_identity_gateway;
mod static_new_identity_gateway;

pub(super) use async_static_new_identity_gateway::AsyncStaticNewIdentityGateway;
pub(super) use static_new_identity_gateway::StaticNewIdentityGateway;
