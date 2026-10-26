//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T10, NI-T16
//! Layout: NI-F13
//! Test size: SM
//! Intentionally rejected at the named public contract boundary.

use kernel_oss::gateway::new_identity::NewIdentityResponse;
use kernel_oss::ulid::ULID;
fn main() {
    let response = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid mutation setup");
    *response.identity() = ULID::nil();
}
