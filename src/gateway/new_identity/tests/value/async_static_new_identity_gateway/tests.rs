//! Verifies this test-owned fixture through ordinary construction and its seam.
//!
//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T08, NI-T09
//! Layout: NI-F34
//! Test size: SM
//!
//! Complete generic provenance is compared through typed public accessors because
//! the pinned framework has no provenance macros. No private fixture state access.

use super::super::super::{
    AsyncNewIdentityGW, AsyncVoidGateway, Audience, Error, ErrorProvenanceCode,
    ErrorProvenanceDescriptor, ErrorProvenanceNamespace, ErrorProvenanceSchemaVersion, Kind,
    NewIdentityResponse, ULID, try_run_ready,
};
use super::AsyncStaticNewIdentityGateway;
use test_framework_oss::{is_ok, kernel_error_eq};

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T08
/// Layout: NI-F34
/// Test size: SM
///
/// Repeated ordinary invocations preserve the configured finalized success payload.
#[test]
fn configured_response_is_repeatable_success_async() {
    let expected = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid fixture setup Response");
    let gateway = AsyncStaticNewIdentityGateway::new(Ok(expected.clone()));
    for _ in 0..2 {
        let result = try_run_ready(AsyncVoidGateway::execute(
            &gateway as &dyn AsyncNewIdentityGW,
        ));
        assert_eq!(is_ok!(result), expected);
    }
}

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T09
/// Layout: NI-F34
/// Test size: SM
///
/// Repeated ordinary invocations preserve the configured complete Error and provenance.
#[test]
fn configured_failure_preserved_error_async() {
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
    for _ in 0..2 {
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
}
