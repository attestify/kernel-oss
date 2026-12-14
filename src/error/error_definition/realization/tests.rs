//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: test
//! Test size: SM

use crate::error::{Classification, ErrorDefinition, Origin, OriginCode, OriginNamespace};

/// Builds an already valid complete Classification for the requested fixture code; invalid input here is setup failure.
fn class(code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("valid fixture namespace"),
        OriginCode::try_new(code).expect("valid fixture code"),
    )
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08
/// Role: test
/// Test size: SM
///
/// Actual &Classification, &dyn ErrorDefinition and repeated shared-reference forwarding return the same complete value; no extra input trait bounds.
#[test]
fn definition_reference_and_unsized_forwarding_success() {
    let source = class("lookup_failed");
    let borrowed = &source;
    let object: &dyn ErrorDefinition = &source;
    assert_eq!(
        <&Classification as ErrorDefinition>::error(&borrowed),
        source
    );
    assert_eq!(
        <&dyn ErrorDefinition as ErrorDefinition>::error(&object),
        source
    );
    let repeated = &borrowed;
    assert_eq!(
        <&&Classification as ErrorDefinition>::error(&repeated),
        source
    );
}
