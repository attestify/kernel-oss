//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T10
//! Layout: NI-F11
//! Test size: SM
//! Intentionally rejected at the named public contract boundary.

use kernel_oss::gateway::new_identity::NewIdentityResponse;
use kernel_oss::ulid::ULID;
fn main() {
    let _ = NewIdentityResponse {
        identity: ULID::nil(),
    };
}
