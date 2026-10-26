//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T15
//! Layout: NI-F14
//! Test size: SM
//! Intentionally rejected at the named public contract boundary.

use kernel_oss::error::Error;
use kernel_oss::gateway::VoidGateway;
use kernel_oss::gateway::new_identity::NewIdentityGW;
use kernel_oss::ulid::ULID;
fn old(gateway: &dyn NewIdentityGW) -> Result<ULID, Error> {
    VoidGateway::execute(gateway)
}
// Check the associated-type obligation for any potential implementation too;
// no local replacement Gateway type or orphan-rule failure is involved.
fn requires_raw_response<T: VoidGateway<Response = ULID>>() {}
fn old_implementation_binding<T: NewIdentityGW>() {
    requires_raw_response::<T>();
}

fn main() {}
