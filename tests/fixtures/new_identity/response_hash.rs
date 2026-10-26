//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T11
//! Layout: NI-F16
//! Test size: SM
//! Intentionally rejected at the named public contract boundary.

use kernel_oss::gateway::new_identity::NewIdentityResponse;
fn requires_hash<T: std::hash::Hash>() {}
fn main() {
    requires_hash::<NewIdentityResponse>();
}
