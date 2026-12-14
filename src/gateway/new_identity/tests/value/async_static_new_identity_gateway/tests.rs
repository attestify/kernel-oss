//! Verifies this test-owned fixture through ordinary construction and its seam.
//!
//! Blueprint: kernel-new-identity-gw@0.2.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T08, NI-T09
//! Layout: NI-F34
//! Test size: SM
//!
//! Complete generic Classification is compared through typed public accessors because
//! the pinned framework has no typed Classification macros. No private fixture state access.

use super::super::super::{
    AsyncNewIdentityGW, AsyncVoidGateway, Audience, Classification, Error, Kind,
    NewIdentityResponse, Origin, OriginCode, OriginNamespace, ULID, try_run_ready,
};
use super::AsyncStaticNewIdentityGateway;
use test_framework_oss::{is_ok, kernel_error_eq};

/// Blueprint: kernel-new-identity-gw@0.2.0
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

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T09
/// Layout: NI-F34
/// Test size: SM
///
/// Repeated ordinary invocations preserve the configured complete Error and Classification.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn configured_failure_preserved_error_async() {
    let classification = Classification::new(
        OriginNamespace::try_new("example", Origin::Kernel("error"))
            .expect("valid synthetic namespace"),
        OriginCode::try_new("gateway_failure").expect("valid synthetic code"),
    );
    let expected = Error::for_system(Kind::Unavailable, "Identity source is unavailable.")
        .try_with_attached_classification(classification)
        .expect("classification is absent");
    let gateway = AsyncStaticNewIdentityGateway::new(Err(expected.clone()));
    for _ in 0..2 {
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
}
