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
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: SM
///
/// The public const-capable two-value constructor preserves both supplied values and borrowed accessors; no cross-field validation or default is invented.
#[test]
fn classification_composes_validated_pair_success() {
    let namespace = OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
        .expect("fixed namespace");
    let code = OriginCode::try_new("lookup_failed").expect("fixed code");
    let pair = Classification::new(namespace.clone(), code.clone());
    assert_eq!(pair.namespace(), &namespace);
    assert_eq!(pair.code(), &code);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08
/// Role: test
/// Test size: SM
///
/// The actual ErrorDefinition implementation for Classification returns an equal complete owned value; source remains valid.
#[test]
fn classification_definition_returns_complete_clone_success() {
    let source = class("lookup_failed");
    let first = ErrorDefinition::error(&source);
    let second = ErrorDefinition::error(&source);
    assert_eq!(first, source);
    assert_eq!(second, source);
}
