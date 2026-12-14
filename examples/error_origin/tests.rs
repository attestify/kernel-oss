//! Ordinary-interface evidence for the parent teaching/support contract.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T14
//! Role: test

use super::{
    compiled_lookup_failure, compiled_mismatch_failure, isolated_definition, main, pass_through,
    runtime_lookup_failure, runtime_mismatch_failure, unclassified_builder_failure,
    unclassified_failure,
};
use crate::value::FindUserRuntimeErrorDictionary;
use kernel_oss::error::{Audience, Error, Kind};
use test_framework_oss::{is_error, is_ok};

/// Call the ordinary silent example main returning Result<(), Error>; its actual recipe completes successfully through the root-loaded real dictionaries and Kernel API.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T14
/// Role: test
/// Test size: SM
#[test]
fn example_main_completes_success() {
    is_ok!(main());
    let dictionary =
        FindUserRuntimeErrorDictionary::try_new().expect("complete runtime dictionary");
    for (actual, code, kind, message) in [
        (
            is_ok!(compiled_lookup_failure()),
            "lookup_failed",
            Kind::Unavailable,
            "User lookup is unavailable.",
        ),
        (
            is_ok!(compiled_mismatch_failure()),
            "stored_identity_mismatch",
            Kind::InvalidData,
            "Stored user identity does not match the request.",
        ),
        (
            is_ok!(runtime_lookup_failure(&dictionary)),
            "lookup_failed",
            Kind::Unavailable,
            "User lookup is unavailable.",
        ),
        (
            is_ok!(runtime_mismatch_failure(&dictionary)),
            "stored_identity_mismatch",
            Kind::InvalidData,
            "Stored user identity does not match the request.",
        ),
    ] {
        assert_eq!(actual.audience(), Audience::System);
        assert_eq!(actual.kind(), kind);
        assert_eq!(actual.message(), message);
        let identity = actual
            .classification()
            .expect("selected definition is present");
        assert_eq!(
            identity.namespace().as_str(),
            "arn:error:user-application:domain:gateway:find-user-gw"
        );
        assert_eq!(identity.code().as_str(), code);
    }
}

/// Use the root-loaded actual single prepared value and ordinary direct/builder-unclassified public paths; compare complete intended results, without a copied dictionary.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T14
/// Role: test
/// Test size: SM
#[test]
fn example_simpler_and_unclassified_paths_success() {
    let isolated = is_ok!(isolated_definition());
    assert_eq!(isolated.code().as_str(), "lookup_failed");
    assert_eq!(
        unclassified_failure(),
        is_ok!(unclassified_builder_failure())
    );
    assert!(unclassified_failure().classification().is_none());
    let ordinary = Error::for_system(Kind::Unavailable, "User lookup is unavailable.");
    assert_eq!(unclassified_failure(), ordinary);
}

/// Use the root-loaded real recipe dependencies and ordinary public reconstruction/pass-through; full source/result equality, without reclassification/history. This is recipe-context evidence; exhaustive reconstruction belongs to EC-T07 in F003.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T14
/// Role: test
/// Test size: SM
#[test]
fn example_attachment_clear_and_passthrough_success() {
    let original = unclassified_failure();
    let before = original.clone();
    let pair = isolated_definition().expect("valid isolated identity");
    let attached = is_ok!(original.try_with_attached_classification(pair.clone()));
    assert_eq!(original, before);
    assert_eq!(attached.classification(), Some(&pair));
    assert_eq!(attached.without_classification(), original);
    assert_eq!(is_error!(pass_through(Err(attached.clone()))), attached);
    assert!(pass_through(Ok(())).is_ok());
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T14
/// Role: test
/// Test size: SM
#[test]
fn teaching_classification_translation_success() {
    use super::{LOOKUP_FAILED, USER_LOOKUP_UNAVAILABLE, replace_matching_lookup_classification};
    use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
    let source = Error::for_system(Kind::Unavailable, "Exact occurrence details.")
        .try_with_attached_classification(LOOKUP_FAILED.clone())
        .expect("absent");
    let before = source.clone();
    let expected = Error::for_system(Kind::Unavailable, "Exact occurrence details.")
        .try_with_attached_classification(USER_LOOKUP_UNAVAILABLE.clone())
        .expect("absent");
    assert_eq!(
        is_ok!(replace_matching_lookup_classification(&source)),
        expected
    );
    assert_eq!(source, before);
    let wrong_namespace = Classification::new(
        OriginNamespace::try_new("other-library", Origin::Gateway("find-user-gw")).expect("fixed"),
        LOOKUP_FAILED.code().clone(),
    );
    let wrong_code = Classification::new(
        LOOKUP_FAILED.namespace().clone(),
        OriginCode::try_new("other").expect("fixed"),
    );
    for unmatched in [
        source.without_classification(),
        Error::for_user(Kind::Unavailable, "Exact occurrence details.")
            .try_with_attached_classification(LOOKUP_FAILED.clone())
            .expect("absent"),
        Error::for_system(Kind::InvalidData, "Exact occurrence details.")
            .try_with_attached_classification(LOOKUP_FAILED.clone())
            .expect("absent"),
        source
            .without_classification()
            .try_with_attached_classification(wrong_namespace)
            .expect("absent"),
        source
            .without_classification()
            .try_with_attached_classification(wrong_code)
            .expect("absent"),
    ] {
        let before = unmatched.clone();
        assert_eq!(
            is_ok!(replace_matching_lookup_classification(&unmatched)),
            unmatched
        );
        assert_eq!(unmatched, before);
    }
}
