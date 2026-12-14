//! Declaration-only New Identity markers over the existing no-input roles.

use super::NewIdentityResponse;
use crate::gateway::{AsyncVoidGateway, VoidGateway};

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: software-seam
/// Verification targets: NI-T07, NI-T09, NI-T13, NI-T15
/// Layout: NI-F02
///
/// Synchronous no-input identity capability returning a finalized Response.
///
/// Implement the shared [`VoidGateway`] role, then this empty marker. A Driver
/// finalizes its Response before committing successful sequence state. Existing
/// bounded errors, including optional Classification, retain their meaning across the seam.
pub trait NewIdentityGW: VoidGateway<Response = NewIdentityResponse> {}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: software-seam
/// Verification targets: NI-T08, NI-T09, NI-T13, NI-T15
/// Layout: NI-F02
///
/// Asynchronous no-input identity capability with the same finalized payload.
///
/// The inherited normal method returns the existing boxed Send future. The
/// Gateway is shareable; its returned future has no additional Sync/Clone promise.
pub trait AsyncNewIdentityGW: AsyncVoidGateway<Response = NewIdentityResponse> {}
