//! Declaration-only New Identity markers over the existing no-input roles.

use super::NewIdentityResponse;
use crate::gateway::{AsyncVoidGateway, VoidGateway};

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: software-seam
/// Verification targets: NI-T07, NI-T09, NI-T13, NI-T15
/// Layout: NI-F02
///
/// Synchronous no-input identity capability returning a finalized Response.
///
/// Implement the shared [`VoidGateway`] role, then this empty marker. A Driver
/// finalizes its Response before committing successful sequence state. Existing
/// bounded errors, including provenance, retain their meaning across the seam.
pub trait NewIdentityGW: VoidGateway<Response = NewIdentityResponse> {}

/// Blueprint: kernel-new-identity-gw@0.1.0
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
