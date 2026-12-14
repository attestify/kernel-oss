//! Verifies finalized payloads and complete Errors through the actual markers.
//!
//! Blueprint: kernel-new-identity-gw@0.2.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T07, NI-T08, NI-T09, NI-T13, NI-T11, NI-T16
//! Layout: NI-F08
//! Test size: SM
//!
//! Sync/async success and Error paths use real shared roles and typed payloads.
//! Tests retain the original Result; the pinned framework lacks typed classification
//! macros, so public typed accessors check the complete Classification directly.
//! These synthetic substitutes do not establish production generation or state.

use kernel_oss::error::{
    Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};
use kernel_oss::gateway::new_identity::{
    AsyncNewIdentityGW, NewIdentityGW, NewIdentityResponse, NewIdentityResponseBuilder,
};
use kernel_oss::gateway::{AsyncVoidGateway, VoidGateway};
use kernel_oss::response::ResponseFuture;
use kernel_oss::ulid::ULID;
use std::task::{Context, Poll};
use test_framework_oss::{is_ok, kernel_error_eq};

use std::sync::Arc;

#[path = "../src/gateway/new_identity/tests/value/mod.rs"]
mod value;
use value::{AsyncStaticNewIdentityGateway, StaticNewIdentityGateway};

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T07, NI-T13
/// Layout: NI-F08
/// Test size: SM
///
/// Synchronous marker dispatch returns the exact finalized Response.
#[test]
fn public_response_dispatch_success() {
    let expected = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid finalized success setup");
    let gateway: Arc<dyn NewIdentityGW> =
        Arc::new(StaticNewIdentityGateway::new(Ok(expected.clone())));
    let shared = Arc::clone(&gateway);
    let result = VoidGateway::execute(shared.as_ref() as &dyn NewIdentityGW);
    assert_eq!(is_ok!(result), expected);
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T08, NI-T13
/// Layout: NI-F08
/// Test size: SM
///
/// Asynchronous marker completion returns the exact payload through the real Send future.
#[test]
fn public_response_dispatch_success_async() {
    let expected = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid asynchronous success setup");
    let gateway: Arc<dyn AsyncNewIdentityGW> =
        Arc::new(AsyncStaticNewIdentityGateway::new(Ok(expected.clone())));
    let future: ResponseFuture<'_, NewIdentityResponse> =
        AsyncVoidGateway::execute(gateway.as_ref() as &dyn AsyncNewIdentityGW);
    fn requires_send<T: Send>(_: &T) {}
    requires_send(&future);
    let result = try_run_ready(future);
    assert_eq!(is_ok!(result), expected);
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T09, NI-T13
/// Layout: NI-F08
/// Test size: SM
///
/// The original outer Error and complete optional Classification survive this execution model.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn public_error_passthrough_error() {
    let classification = Classification::new(
        OriginNamespace::try_new("example", Origin::Kernel("error"))
            .expect("valid synthetic namespace"),
        OriginCode::try_new("gateway_failure").expect("valid synthetic code"),
    );
    let expected = Error::for_system(Kind::Unavailable, "Identity source is unavailable.")
        .try_with_attached_classification(classification)
        .expect("classification is absent");
    let gateway = StaticNewIdentityGateway::new(Err(expected.clone()));
    let result = VoidGateway::execute(&gateway as &dyn NewIdentityGW);
    kernel_error_eq!(
        &result,
        Kind::Unavailable,
        Audience::System,
        "Identity source is unavailable."
    );
    assert_eq!(result.as_ref().err(), Some(&expected));
    assert_eq!(
        result.as_ref().err().and_then(Error::classification),
        expected.classification()
    );
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T09, NI-T13
/// Layout: NI-F08
/// Test size: SM
///
/// The original outer Error and complete optional Classification survive this execution model.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn public_error_passthrough_error_async() {
    let classification = Classification::new(
        OriginNamespace::try_new("example", Origin::Kernel("error"))
            .expect("valid synthetic namespace"),
        OriginCode::try_new("gateway_failure").expect("valid synthetic code"),
    );
    let expected = Error::for_system(Kind::Unavailable, "Identity source is unavailable.")
        .try_with_attached_classification(classification)
        .expect("classification is absent");
    let gateway = AsyncStaticNewIdentityGateway::new(Err(expected.clone()));
    let result = try_run_ready(AsyncVoidGateway::execute(
        &gateway as &dyn AsyncNewIdentityGW,
    ));
    kernel_error_eq!(
        &result,
        Kind::Unavailable,
        Audience::System,
        "Identity source is unavailable."
    );
    assert_eq!(result.as_ref().err(), Some(&expected));
    assert_eq!(
        result.as_ref().err().and_then(Error::classification),
        expected.classification()
    );
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T11, NI-T16
/// Layout: NI-F08
/// Test size: SM
///
/// Public support types and both marker objects retain the selected sharing/trait bounds.
#[test]
fn public_response_bounds_success() {
    fn response<T: Clone + Eq + std::fmt::Debug + Send + Sync>() {}
    fn builder<T: Clone + Default + std::fmt::Debug + Send + Sync>() {}
    fn shareable<T: ?Sized + Send + Sync>() {}
    response::<NewIdentityResponse>();
    builder::<NewIdentityResponseBuilder>();
    shareable::<dyn NewIdentityGW>();
    shareable::<dyn AsyncNewIdentityGW>();
}

/// Polls only deterministic ready fixtures; Pending indicates a fixture defect,
/// not a production runtime, deadline or cancellation guarantee.
fn try_run_ready<Response>(mut future: ResponseFuture<'_, Response>) -> Result<Response, Error> {
    let mut context = Context::from_waker(std::task::Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(result) => result,
        Poll::Pending => panic!("Expected deterministic fixture completion to be ready."),
    }
}
