//! Verifies ordinary New Identity Response construction, traits and access.
//!
//! Blueprint: kernel-new-identity-gw@0.2.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T01, NI-T02, NI-T03, NI-T04, NI-T05, NI-T06, NI-T10, NI-T11, NI-T16
//! Layout: NI-F05
//! Test size: SM
//!
//! Paths: missing/nil rejection, nonzero boundaries, replacement, independent
//! clones, equality, redaction and immutable access. No Driver or I/O claim.
//! The pinned framework has no typed classification macros. Results remain borrowed
//! for exact outer Error assertions and public typed classification-absence checks.

use crate::error::{Audience, Kind};
use crate::gateway::new_identity::{NewIdentityResponse, NewIdentityResponseBuilder};
use crate::ulid::ULID;
use test_framework_oss::{is_ok, kernel_error_eq};

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T01
/// Layout: NI-F05
/// Test size: SM
///
/// All empty construction entry points reject with the same complete missing Error.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn builder_entry_points_reject_missing_identity_error() {
    for builder in [
        NewIdentityResponse::builder(),
        NewIdentityResponseBuilder::new(),
        NewIdentityResponseBuilder::default(),
    ] {
        let result = builder.try_build();
        kernel_error_eq!(
            &result,
            Kind::InvalidInput,
            Audience::System,
            "A new identity response requires an identity."
        );
        assert!(
            result
                .as_ref()
                .err()
                .is_some_and(|error| error.classification().is_none())
        );
    }
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T02
/// Layout: NI-F05
/// Test size: SM
///
/// Nil finalization rejects with its exact Error and absent classification.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn nil_identity_error() {
    let result = NewIdentityResponse::builder()
        .identity(ULID::nil())
        .try_build();
    kernel_error_eq!(
        &result,
        Kind::InvalidInput,
        Audience::System,
        "A new identity response cannot contain a nil identity."
    );
    assert!(
        result
            .as_ref()
            .err()
            .is_some_and(|error| error.classification().is_none())
    );
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T03
/// Layout: NI-F05
/// Test size: SM
///
/// Minimum, maximum and zero-timestamp nonzero Values are preserved exactly.
#[test]
fn nonzero_boundaries_preserved_success() {
    for candidate in [
        ULID::from_bytes(1_u128.to_be_bytes()),
        ULID::from_bytes(u128::MAX.to_be_bytes()),
        ULID::from_parts(0, 42),
    ] {
        let result = NewIdentityResponse::builder()
            .identity(candidate)
            .try_build();
        let actual = is_ok!(result);
        assert_eq!(*actual.identity(), candidate);
    }
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T04
/// Layout: NI-F05
/// Test size: SM
///
/// A valid replacement supersedes a pending nil candidate without setter validation.
#[test]
fn later_valid_candidate_replaces_nil_success() {
    let expected = ULID::from_parts(1, 42);
    let result = NewIdentityResponse::builder()
        .identity(ULID::nil())
        .identity(expected)
        .try_build();
    assert_eq!(*is_ok!(result).identity(), expected);
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T04
/// Layout: NI-F05
/// Test size: SM
///
/// A last nil candidate rejects rather than falling back to the earlier valid candidate.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn later_nil_candidate_replaces_valid_error() {
    let result = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .identity(ULID::nil())
        .try_build();
    kernel_error_eq!(
        &result,
        Kind::InvalidInput,
        Audience::System,
        "A new identity response cannot contain a nil identity."
    );
    assert!(
        result
            .as_ref()
            .err()
            .is_some_and(|error| error.classification().is_none())
    );
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T04
/// Layout: NI-F05
/// Test size: SM
///
/// A second valid candidate replaces the first exactly.
#[test]
fn later_valid_candidate_replaces_valid_success() {
    let expected = ULID::from_parts(2, 43);
    let result = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .identity(expected)
        .try_build();
    assert_eq!(*is_ok!(result).identity(), expected);
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T05
/// Layout: NI-F05
/// Test size: SM
///
/// Both original and cloned empty pending states reject independently.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn cloned_empty_builder_error() {
    let builder = NewIdentityResponse::builder();
    let cloned = builder.clone();
    for result in [builder.try_build(), cloned.try_build()] {
        kernel_error_eq!(
            &result,
            Kind::InvalidInput,
            Audience::System,
            "A new identity response requires an identity."
        );
        assert!(
            result
                .as_ref()
                .err()
                .is_some_and(|error| error.classification().is_none())
        );
    }
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T05
/// Layout: NI-F05
/// Test size: SM
///
/// Both original and cloned nil pending states reject independently.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn cloned_nil_builder_error() {
    let builder = NewIdentityResponse::builder().identity(ULID::nil());
    let cloned = builder.clone();
    for result in [builder.try_build(), cloned.try_build()] {
        kernel_error_eq!(
            &result,
            Kind::InvalidInput,
            Audience::System,
            "A new identity response cannot contain a nil identity."
        );
        assert!(
            result
                .as_ref()
                .err()
                .is_some_and(|error| error.classification().is_none())
        );
    }
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T05
/// Layout: NI-F05
/// Test size: SM
///
/// Replacing a cloned builder leaves the original pending candidate unchanged.
#[test]
fn cloned_valid_builder_is_independent_success() {
    let first = ULID::from_parts(1, 42);
    let second = ULID::from_parts(2, 43);
    let original = NewIdentityResponse::builder().identity(first);
    let cloned = original.clone().identity(second);
    assert_eq!(*is_ok!(original.try_build()).identity(), first);
    assert_eq!(*is_ok!(cloned.try_build()).identity(), second);
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T06
/// Layout: NI-F05
/// Test size: SM
///
/// Cloning a finalized Response preserves complete equality and the verified Value.
#[test]
fn response_clone_preserves_equality_success() {
    let expected = ULID::from_parts(1, 42);
    let original = NewIdentityResponse::builder()
        .identity(expected)
        .try_build()
        .expect("valid setup Response");
    let cloned = original.clone();
    assert_eq!(cloned, original);
    assert_eq!(*cloned.identity(), expected);
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T06
/// Layout: NI-F05
/// Test size: SM
///
/// Two different nonzero Values produce unequal Responses.
#[test]
fn distinct_response_values_are_unequal_success() {
    let first = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid first setup");
    let second = NewIdentityResponse::builder()
        .identity(ULID::from_parts(2, 43))
        .try_build()
        .expect("valid second setup");
    assert_ne!(first, second);
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T11
/// Layout: NI-F05
/// Test size: SM
///
/// Response Debug emits only its exact fixed redaction.
#[test]
fn response_debug_redacted_success() {
    let response = NewIdentityResponse::builder()
        .identity(ULID::from_parts(1, 42))
        .try_build()
        .expect("valid redaction setup");
    assert_eq!(format!("{response:?}"), "NewIdentityResponse([REDACTED])");
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T11
/// Layout: NI-F05
/// Test size: SM
///
/// Empty, nil and valid pending builders have identical redacted Debug output.
#[test]
fn builder_debug_redacted_in_each_state_success() {
    for builder in [
        NewIdentityResponse::builder(),
        NewIdentityResponse::builder().identity(ULID::nil()),
        NewIdentityResponse::builder().identity(ULID::from_parts(1, 42)),
    ] {
        assert_eq!(
            format!("{builder:?}"),
            "NewIdentityResponseBuilder([REDACTED])"
        );
    }
}

/// Blueprint: kernel-new-identity-gw@0.2.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T16
/// Layout: NI-F05
/// Test size: SM
///
/// Changing a copied accessor Value leaves the finalized Response unchanged.
#[test]
fn copied_identity_cannot_mutate_response_success() {
    let expected = ULID::from_parts(1, 42);
    let response = NewIdentityResponse::builder()
        .identity(expected)
        .try_build()
        .expect("valid copy setup");
    let mut copied = *response.identity();
    assert_eq!(copied, expected);
    copied = ULID::nil();
    assert_eq!(copied, ULID::nil());
    assert_eq!(*response.identity(), expected);
}
