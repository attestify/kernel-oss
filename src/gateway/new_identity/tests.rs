//! Verifies finalized payloads and complete Errors through the actual markers.
//!
//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T07, NI-T08, NI-T09, NI-T13
//! Layout: NI-F04
//! Test size: SM
//!
//! Sync/async success and Error paths use real shared roles and typed payloads.
//! Tests retain the original Result; the pinned framework lacks typed provenance
//! macros, so public typed accessors check the complete descriptors directly.
//! These synthetic substitutes do not establish production generation or state.

use crate::error::{
    Audience, Error, ErrorProvenanceCode, ErrorProvenanceDescriptor, ErrorProvenanceNamespace,
    ErrorProvenanceSchemaVersion, Kind,
};
use crate::gateway::new_identity::{AsyncNewIdentityGW, NewIdentityGW, NewIdentityResponse};
use crate::gateway::{AsyncVoidGateway, VoidGateway};
use crate::response::ResponseFuture;
use crate::ulid::ULID;
use std::task::{Context, Poll};
use test_framework_oss::{is_ok, kernel_error_eq};

#[path = "tests/value/mod.rs"]
mod value;
use value::{AsyncStaticNewIdentityGateway, StaticNewIdentityGateway};

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T07, NI-T13
/// Layout: NI-F04
/// Test size: SM
///
/// Synchronous marker dispatch returns the exact finalized Response.
#[test]
fn execute_returns_new_identity_success() {
    let expected = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid finalized success setup");
    let gateway = StaticNewIdentityGateway::new(Ok(expected.clone()));
    let result = VoidGateway::execute(&gateway as &dyn NewIdentityGW);
    assert_eq!(is_ok!(result), expected);
}

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T07, NI-T13
/// Layout: NI-F04
/// Test size: SM
///
/// Boxed marker dispatch preserves the exact typed payload.
#[test]
fn trait_object_execute_returns_new_identity_success() {
    let expected = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid boxed success setup");
    let gateway: Box<dyn NewIdentityGW> =
        Box::new(StaticNewIdentityGateway::new(Ok(expected.clone())));
    let result = VoidGateway::execute(gateway.as_ref() as &dyn NewIdentityGW);
    assert_eq!(is_ok!(result), expected);
}

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T08, NI-T13
/// Layout: NI-F04
/// Test size: SM
///
/// Asynchronous marker completion returns the exact payload through the real Send future.
#[test]
fn execute_returns_new_identity_success_async() {
    let expected = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid asynchronous success setup");
    let gateway = AsyncStaticNewIdentityGateway::new(Ok(expected.clone()));
    let result = try_run_ready(AsyncVoidGateway::execute(
        &gateway as &dyn AsyncNewIdentityGW,
    ));
    assert_eq!(is_ok!(result), expected);
}

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T09
/// Layout: NI-F04
/// Test size: SM
///
/// The original outer Error and exact current/origin provenance survive this execution model.
#[test]
fn preserves_provenance_error() {
    let namespace =
        ErrorProvenanceNamespace::try_new("example.identity").expect("valid generic namespace");
    let schema = ErrorProvenanceSchemaVersion::try_new(1).expect("valid schema");
    let lower = ErrorProvenanceDescriptor::new(
        namespace.clone(),
        schema,
        ErrorProvenanceCode::try_new("lower_fault").expect("valid lower code"),
    );
    let current = ErrorProvenanceDescriptor::new(
        namespace,
        schema,
        ErrorProvenanceCode::try_new("gateway_failure").expect("valid current code"),
    );
    let expected = Error::for_system(Kind::GatewayError, "Identity source is unavailable.")
        .try_with_attached_provenance(lower)
        .expect("attach to absent provenance")
        .try_with_derived_provenance(current)
        .expect("derive from single descriptor");
    let gateway = StaticNewIdentityGateway::new(Err(expected.clone()));
    let result = VoidGateway::execute(&gateway as &dyn NewIdentityGW);
    kernel_error_eq!(
        &result,
        Kind::GatewayError,
        Audience::System,
        "Identity source is unavailable."
    );
    assert_eq!(result.as_ref().err(), Some(&expected));
    assert_eq!(
        result.as_ref().err().and_then(Error::provenance),
        expected.provenance()
    );
}

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T09
/// Layout: NI-F04
/// Test size: SM
///
/// The original outer Error and exact current/origin provenance survive this execution model.
#[test]
fn preserves_provenance_error_async() {
    let namespace =
        ErrorProvenanceNamespace::try_new("example.identity").expect("valid generic namespace");
    let schema = ErrorProvenanceSchemaVersion::try_new(1).expect("valid schema");
    let lower = ErrorProvenanceDescriptor::new(
        namespace.clone(),
        schema,
        ErrorProvenanceCode::try_new("lower_fault").expect("valid lower code"),
    );
    let current = ErrorProvenanceDescriptor::new(
        namespace,
        schema,
        ErrorProvenanceCode::try_new("gateway_failure").expect("valid current code"),
    );
    let expected = Error::for_system(Kind::GatewayError, "Identity source is unavailable.")
        .try_with_attached_provenance(lower)
        .expect("attach to absent provenance")
        .try_with_derived_provenance(current)
        .expect("derive from single descriptor");
    let gateway = AsyncStaticNewIdentityGateway::new(Err(expected.clone()));
    let result = try_run_ready(AsyncVoidGateway::execute(
        &gateway as &dyn AsyncNewIdentityGW,
    ));
    kernel_error_eq!(
        &result,
        Kind::GatewayError,
        Audience::System,
        "Identity source is unavailable."
    );
    assert_eq!(result.as_ref().err(), Some(&expected));
    assert_eq!(
        result.as_ref().err().and_then(Error::provenance),
        expected.provenance()
    );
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
