//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T10, NI-T11
//! Layout: NI-F12
//! Test size: SM
//! Intentionally rejected at the named public contract boundary.

use kernel_oss::gateway::new_identity::NewIdentityResponse;
fn main() {
    let _ = <NewIdentityResponse as Default>::default();
}
