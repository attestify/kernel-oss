//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: test
//! Test size: SM

use crate::error::{
    Audience, Classification, Error, ErrorBuilder, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::{is_error, is_ok, kernel_error_eq};

const INVALID_NAMESPACE: &str = "Error origin namespace is invalid.";
const INVALID_CODE: &str = "Error origin code is invalid.";

/// Builds an already valid complete Classification for the requested fixture code; invalid input here is setup failure.
fn class(code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("valid fixture namespace"),
        OriginCode::try_new(code).expect("valid fixture code"),
    )
}

/// Prepares a builder with the required fixed System/Unavailable/message fields; classification remains absent for the test to choose.
fn ready() -> ErrorBuilder {
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("Failed.")
}

fn assert_error<T: std::fmt::Debug>(result: Result<T, Error>, kind: Kind, message: &str) {
    kernel_error_eq!(&result, kind, Audience::System, message);
    let error = is_error!(result);
    assert!(error.classification().is_none());
    assert_eq!(error, Error::for_system(kind, message));
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: SM
///
/// Namespace/Code/Classification clones preserve full identity; change namespace or code independently; runtime/static storage with equal text compares equal.
#[test]
fn bounded_values_clone_and_equality_success() {
    let runtime = class("lookup_failed");
    let borrowed = Classification::new(
        OriginNamespace::try_new_static("user-application", Origin::Gateway("find-user-gw"))
            .expect("fixed namespace"),
        OriginCode::try_new_static("lookup_failed").expect("fixed code"),
    );
    assert_eq!(runtime, borrowed);
    assert_eq!(runtime.clone(), runtime);
    assert_eq!(runtime.namespace().clone(), *runtime.namespace());
    assert_eq!(runtime.code().clone(), *runtime.code());
    assert_ne!(runtime, class("other"));
    let other_namespace = Classification::new(
        OriginNamespace::try_new("other", Origin::Kernel("error")).expect("other namespace"),
        runtime.code().clone(),
    );
    assert_ne!(runtime, other_namespace);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T05
/// Role: test
/// Test size: SM
///
/// new/for_user/for_system preserve exact supplied fields, public accessors and is_user/is_system; begin unclassified.
#[test]
fn direct_error_constructors_preserve_outer_contract_success() {
    for error in [
        Error::new(Audience::User, Kind::InvalidInput, "Invalid."),
        Error::for_user(Kind::InvalidInput, "Invalid."),
        Error::for_system(Kind::InvalidInput, "Invalid."),
    ] {
        assert_eq!(error.audience(), error.audience);
        assert_eq!(error.kind(), error.kind);
        assert_eq!(error.kind, Kind::InvalidInput);
        assert_eq!(error.message(), "Invalid.");
        assert_eq!(error.is_user(), error.audience == Audience::User);
        assert_eq!(error.is_system(), error.audience == Audience::System);
        assert!(error.classification().is_none());
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T05
/// Role: test
/// Test size: SM
///
/// Empty, whitespace and Unicode messages are allowed and Display is exactly the message; public outer fields remain usable.
#[test]
fn direct_error_messages_and_display_are_exact_success() {
    for message in ["", " \t ", "e\u{301} 🦀"] {
        for mut error in [
            Error::new(Audience::User, Kind::InvalidInput, message),
            Error::for_user(Kind::InvalidInput, message),
            Error::for_system(Kind::InvalidInput, message),
        ] {
            assert_eq!(error.message, message);
            assert_eq!(error.to_string(), message);
            error.audience = Audience::System;
            error.kind = Kind::Unknown;
            error.message = "public replacement".to_owned();
            assert_eq!(error.audience(), Audience::System);
            assert_eq!(error.kind(), Kind::Unknown);
            assert_eq!(error.message(), "public replacement");
        }
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T06
/// Role: test
/// Test size: SM
///
/// Independent differences in audience, kind, message, absence/presence, namespace and code change equality; clones with identical complete state compare equal.
#[test]
fn error_equality_uses_complete_state_success() {
    let base = Error::for_system(Kind::Unavailable, "Failed.");
    let classified = base
        .try_with_attached_classification(class("lookup_failed"))
        .expect("source absent");
    assert_eq!(classified, classified.clone());
    assert_ne!(base, classified);
    for different in [
        Error::for_user(Kind::Unavailable, "Failed."),
        Error::for_system(Kind::Unknown, "Failed."),
        Error::for_system(Kind::Unavailable, "Other."),
    ] {
        assert_ne!(
            classified,
            different
                .try_with_attached_classification(class("lookup_failed"))
                .expect("source absent")
        );
    }
    assert_ne!(
        classified,
        base.try_with_attached_classification(class("other"))
            .expect("source absent")
    );
    let different_namespace = Classification::new(
        OriginNamespace::try_new("other", Origin::Kernel("error")).expect("namespace"),
        OriginCode::try_new("lookup_failed").expect("code"),
    );
    assert_ne!(
        classified,
        base.try_with_attached_classification(different_namespace)
            .expect("source absent")
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T07
/// Role: test
/// Test size: SM
///
/// Attach to an unclassified Error, inspect full pair/has_classification and prove original outer fields and absence remain unchanged.
#[test]
fn classification_attachment_preserves_source_success() {
    let source = Error::for_user(Kind::PermissionDenied, "Denied.");
    let before = source.clone();
    let expected = class("lookup_failed");
    let attached = is_ok!(source.try_with_attached_classification(expected.clone()));
    assert_eq!(source, before);
    assert!(source.classification().is_none());
    assert_eq!(attached.classification(), Some(&expected));
    assert!(attached.has_classification(&expected));
    assert!(!attached.has_classification(&class("other")));
    assert_eq!(attached.without_classification(), source);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T07
/// Role: test
/// Test size: SM
///
/// Attaching to any already classified Error, even equal identity, returns exact System/FailedPrecondition fixed rejection, unclassified; original complete Error unchanged.
#[test]
fn classification_duplicate_attachment_error() {
    let source = Error::for_system(Kind::Unavailable, "Failed.")
        .try_with_attached_classification(class("lookup_failed"))
        .expect("absent classification");
    let before = source.clone();
    for pair in [class("lookup_failed"), class("other")] {
        assert_error(
            source.try_with_attached_classification(pair),
            Kind::FailedPrecondition,
            "Error classification cannot be attached because it is already present.",
        );
        assert_eq!(source, before);
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T07
/// Role: test
/// Test size: SM
///
/// Clear an absent or present classification through ordinary reconstruction; returned outer fields and original complete Error are unchanged.
#[test]
fn classification_clear_preserves_outer_fields_success() {
    let original = Error::for_user(Kind::Unknown, "Message.");
    let classified = original
        .try_with_attached_classification(class("lookup_failed"))
        .expect("absent classification");
    for source in [original.clone(), classified] {
        let before = source.clone();
        let clear = source.without_classification();
        assert_eq!(clear, original);
        assert_eq!(source, before);
        assert!(clear.classification().is_none());
        assert!(!clear.has_classification(&class("lookup_failed")));
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10
/// Role: test
/// Test size: SM
///
/// Missing audience wins over missing kind/message and malformed/mixed classification inputs; exact unclassified System/InvalidInput audience-required Error.
#[test]
fn builder_required_audience_precedes_other_errors_error() {
    for builder in [
        Error::builder(),
        Error::builder().scope("invalid:scope"),
        Error::builder()
            .scope("invalid:scope")
            .origin(Origin::Gateway("bad:contract"))
            .code("INVALID")
            .classification(class("lookup_failed")),
    ] {
        assert_error(
            builder.try_build(),
            Kind::InvalidInput,
            "Error audience is required.",
        );
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10
/// Role: test
/// Test size: SM
///
/// With audience supplied, missing kind wins over missing message and later classification errors; exact kind-required Error.
#[test]
fn builder_required_kind_precedes_other_errors_error() {
    for builder in [
        Error::builder().system(),
        Error::builder().system().scope("invalid:scope"),
        Error::builder()
            .system()
            .scope("invalid:scope")
            .origin(Origin::Gateway("bad:contract"))
            .code("INVALID")
            .classification(class("lookup_failed")),
    ] {
        assert_error(
            builder.try_build(),
            Kind::InvalidInput,
            "Error kind is required.",
        );
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10
/// Role: test
/// Test size: SM
///
/// With audience/kind supplied, missing message wins over mixed/incomplete/invalid classification; exact message-required Error.
#[test]
fn builder_required_message_precedes_classification_error() {
    for builder in [
        Error::builder().system().kind(Kind::Unavailable),
        Error::builder()
            .system()
            .kind(Kind::Unavailable)
            .scope("invalid:scope"),
        Error::builder()
            .system()
            .kind(Kind::Unavailable)
            .scope("invalid:scope")
            .origin(Origin::Gateway("bad:contract"))
            .code("INVALID")
            .classification(class("lookup_failed")),
    ] {
        assert_error(
            builder.try_build(),
            Kind::InvalidInput,
            "Error message is required.",
        );
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10
/// Role: test
/// Test size: SM
///
/// Supplied empty/whitespace/Unicode messages count as present and remain exact; no nonblank message rule.
#[test]
fn builder_empty_and_unicode_message_are_present_success() {
    for message in ["", " \t ", "é 🦀"] {
        let result = Error::builder()
            .system()
            .kind(Kind::Unavailable)
            .message(message)
            .try_build();
        assert_eq!(
            is_ok!(result),
            Error::for_system(Kind::Unavailable, message)
        );
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10,EC-T11
/// Role: test
/// Test size: SM
///
/// Both collection orders and every nonempty raw-slot subset reject at mixed-form precedence, even when prepared and raw inputs name the same identity.
#[test]
fn builder_mixed_prepared_and_raw_inputs_error() {
    for mask in 1..16 {
        for prepared_first in [false, true] {
            let mut builder = ready();
            if prepared_first {
                builder = builder.classification(class("lookup_failed"));
            }
            builder = collect_presence(builder, mask);
            if !prepared_first {
                builder = builder.classification(class("lookup_failed"));
            }
            assert_error(
                builder.try_build(),
                Kind::InvalidInput,
                "Error classification must use either a Classification or namespace and code, not both.",
            );
        }
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10,EC-T11
/// Role: test
/// Test size: SM
///
/// Only namespace or only code, including blank/invalid input, returns the pair-required Error before individual validation.
#[test]
fn builder_incomplete_raw_pair_precedes_validation_error() {
    for mask in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
        assert_error(
            collect_presence(ready(), mask).try_build(),
            Kind::InvalidInput,
            "Error classification requires both namespace and code.",
        );
    }
    assert_error(
        ready().scope("").try_build(),
        Kind::InvalidInput,
        "Error classification requires both namespace and code.",
    );
    assert_error(
        ready()
            .origin(Origin::Gateway(""))
            .code("INVALID")
            .try_build(),
        Kind::InvalidInput,
        "Error classification requires both namespace and code.",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01,EC-T10,EC-T11
/// Role: test
/// Test size: SM
///
/// Both raw fields supplied and invalid: namespace rejection wins; original invalid strings are not disclosed.
#[test]
fn builder_namespace_rejection_precedes_code_error() {
    for (scope, contract) in [
        ("", "contract"),
        ("invalid:scope", "contract"),
        ("scope", "invalid:contract"),
    ] {
        assert_error(
            ready()
                .scope(scope)
                .origin(Origin::Gateway(contract))
                .code("INVALID")
                .try_build(),
            Kind::InvalidInput,
            INVALID_NAMESPACE,
        );
    }
    assert_error(
        ready()
            .scope("a")
            .origin(Origin::Kernel("a".repeat(110)))
            .code("INVALID")
            .try_build(),
        Kind::InvalidInput,
        INVALID_NAMESPACE,
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T02,EC-T10,EC-T11
/// Role: test
/// Test size: SM
///
/// Valid namespace plus blank/invalid/overlength code returns exact code rejection after earlier requiredness checks.
#[test]
fn builder_invalid_raw_code_error() {
    for code in [String::new(), "INVALID".to_owned(), "a".repeat(65)] {
        assert_error(
            ready()
                .namespace(class("lookup_failed").namespace().clone())
                .code(code.clone())
                .try_build(),
            Kind::InvalidInput,
            INVALID_CODE,
        );
        assert_error(
            ready()
                .scope("user-application")
                .origin(Origin::Gateway("find-user-gw"))
                .code(code)
                .try_build(),
            Kind::InvalidInput,
            INVALID_CODE,
        );
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10,EC-T11
/// Role: test
/// Test size: SM
///
/// Complete required occurrence fields with no classification inputs produce the same unclassified Error as direct construction.
#[test]
fn builder_no_classification_success() {
    assert_eq!(
        is_ok!(ready().try_build()),
        Error::for_system(Kind::Unavailable, "Failed.")
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10,EC-T11
/// Role: test
/// Test size: SM
///
/// A complete valid raw pair finalizes one full classification and exact occurrence fields.
#[test]
fn builder_raw_pair_success() {
    let result = is_ok!(
        ready()
            .namespace(class("lookup_failed").namespace().clone())
            .code("lookup_failed")
            .try_build()
    );
    assert_eq!(
        result,
        Error::for_system(Kind::Unavailable, "Failed.")
            .try_with_attached_classification(class("lookup_failed"))
            .expect("absent")
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08,EC-T10,EC-T11
/// Role: test
/// Test size: SM
///
/// A valid prepared Classification is accepted directly, without a caller-side error() call; preserve exact full pair.
#[test]
fn builder_prepared_input_success() {
    let pair = class("lookup_failed");
    let result = is_ok!(ready().classification(pair.clone()).try_build());
    assert_eq!(result.classification(), Some(&pair));
    assert_eq!(
        result.without_classification(),
        Error::for_system(Kind::Unavailable, "Failed.")
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T12
/// Role: test
/// Test size: SM
///
/// Interleave system/user/audience in all last-selector variants; the final selector sets the one audience slot without conflicts.
#[test]
fn builder_audience_last_call_wins_success() {
    for (builder, expected) in [
        (ready().system().user(), Audience::User),
        (ready().user().system(), Audience::System),
        (
            ready().system().user().audience(Audience::System),
            Audience::System,
        ),
        (
            ready().user().system().audience(Audience::User),
            Audience::User,
        ),
        (ready().audience(Audience::System).user(), Audience::User),
        (ready().audience(Audience::User).system(), Audience::System),
    ] {
        assert_eq!(is_ok!(builder.try_build()).audience(), expected);
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T12
/// Role: test
/// Test size: SM
///
/// Repeat kind/message/namespace/code separately; each replaces only its own slot. Replacing invalid raw text with valid text works before finalization.
#[test]
fn builder_independent_slots_last_call_wins_success() {
    let previous_namespace =
        OriginNamespace::try_new("previous-application", Origin::Gateway("find-user-gw"))
            .expect("valid previous fixture namespace");
    let expected_classification = class("lookup_failed");
    let result = ready()
        .kind(Kind::Unknown)
        .message("old")
        .scope("invalid:scope")
        .origin(Origin::Value("invalid:contract"))
        .namespace(previous_namespace)
        .code("INVALID")
        .kind(Kind::NotFound)
        .message("new")
        .scope("user-application")
        .origin(Origin::Gateway("find-user-gw"))
        .namespace(expected_classification.namespace().clone())
        .code("lookup_failed")
        .try_build();
    assert_eq!(
        is_ok!(result),
        Error::for_system(Kind::NotFound, "new")
            .try_with_attached_classification(expected_classification)
            .expect("absent")
    );
    let fallback = ready()
        .scope("bad:scope")
        .origin(Origin::Kernel("bad:contract"))
        .scope("user-application")
        .origin(Origin::Gateway("find-user-gw"))
        .code("bad")
        .code("lookup_failed");
    assert_eq!(
        is_ok!(fallback.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T12
/// Role: test
/// Test size: SM
///
/// Collect owned/borrowed Into<String> fields, end original String owners, then clone/finalize; no retained input borrow or conversion on finalization.
#[test]
fn builder_owns_collected_strings_success() {
    let builder = {
        let mut message = "collected".to_owned();
        let mut scope = "user-application".to_owned();
        let mut contract = "find-user-gw".to_owned();
        let mut code = "lookup_failed".to_owned();
        let builder = ready()
            .message(message.as_str())
            .scope(scope.as_str())
            .origin(Origin::Gateway(contract.as_str()))
            .code(code.as_str());
        message.clear();
        scope.clear();
        contract.clear();
        code.clear();
        builder
    };
    let clone = builder.clone();
    let expected = Error::for_system(Kind::Unavailable, "collected")
        .try_with_attached_classification(class("lookup_failed"))
        .expect("absent");
    assert_eq!(is_ok!(builder.try_build()), expected);
    assert_eq!(is_ok!(clone.try_build()), expected);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10,EC-T13
/// Role: test
/// Test size: SM
///
/// Default and Error::builder create equally empty pending state; finalization yields the required audience Error, never a default Error.
#[test]
fn builder_default_and_new_are_empty_success() {
    for builder in [ErrorBuilder::default(), Error::builder()] {
        assert_error(
            builder.try_build(),
            Kind::InvalidInput,
            "Error audience is required.",
        );
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T13
/// Role: test
/// Test size: SM
///
/// Clone empty/incomplete/complete pending builders; collect different later values; each final result or exact required-field failure follows its own state.
#[test]
fn builder_clone_is_independent_success() {
    let empty = Error::builder();
    let incomplete = empty.clone().system();
    assert_error(
        empty.try_build(),
        Kind::InvalidInput,
        "Error audience is required.",
    );
    assert_error(
        incomplete.clone().try_build(),
        Kind::InvalidInput,
        "Error kind is required.",
    );
    let complete = incomplete
        .kind(Kind::Unavailable)
        .message("first")
        .classification(class("lookup_failed"));
    let other = complete
        .clone()
        .user()
        .message("second")
        .classification(class("other"));
    assert_eq!(
        is_ok!(complete.try_build()),
        Error::for_system(Kind::Unavailable, "first")
            .try_with_attached_classification(class("lookup_failed"))
            .expect("absent classification")
    );
    assert_eq!(
        is_ok!(other.try_build()),
        Error::for_user(Kind::Unavailable, "second")
            .try_with_attached_classification(class("other"))
            .expect("absent classification")
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T13
/// Role: test
/// Test size: SM
///
/// Manual Debug is callable on each pending state without adding Eq/Hash/Copy or input-definition trait bounds; do not prescribe an undocumented formatting string.
#[test]
fn builder_debug_is_available_success() {
    for builder in [
        Error::builder(),
        Error::builder().system(),
        ready(),
        ready().classification(class("lookup_failed")),
    ] {
        let debug = format!("{builder:?}");
        assert!(!debug.is_empty());
    }
}

/// Collects deterministic setup only; mask bits select scope=1, origin=2,
/// namespace=4, code=8 and prepared Classification=16 through ordinary setters.
fn collect_presence(mut builder: ErrorBuilder, mask: u8) -> ErrorBuilder {
    if mask & 1 != 0 {
        builder = builder.scope("user-application");
    }
    if mask & 2 != 0 {
        builder = builder.origin(Origin::Gateway("find-user-gw"));
    }
    if mask & 4 != 0 {
        builder = builder.namespace(class("lookup_failed").namespace().clone());
    }
    if mask & 8 != 0 {
        builder = builder.code("lookup_failed");
    }
    if mask & 16 != 0 {
        builder = builder.classification(class("lookup_failed"));
    }
    builder
}
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10, EC-T11
/// Role: test
/// Test size: SM
#[test]
fn builder_required_fields_and_presence_matrix_success() {
    let mut partitions = [0; 6];
    for occurrence in 0..8 {
        for mask in 0..32 {
            let mut builder = Error::builder();
            if occurrence & 1 != 0 {
                builder = builder.system();
            }
            if occurrence & 2 != 0 {
                builder = builder.kind(Kind::Unavailable);
            }
            if occurrence & 4 != 0 {
                builder = builder.message("Failed.");
            }
            let actual = collect_presence(builder, mask).try_build();
            let missing = if occurrence & 1 == 0 {
                Some("Error audience is required.")
            } else if occurrence & 2 == 0 {
                Some("Error kind is required.")
            } else if occurrence & 4 == 0 {
                Some("Error message is required.")
            } else {
                None
            };
            if let Some(message) = missing {
                assert_error(actual, Kind::InvalidInput, message);
                continue;
            }
            let (partition, expected) = match mask {
                0 => (0, Ok(Error::for_system(Kind::Unavailable, "Failed."))),
                16 => (
                    1,
                    Error::for_system(Kind::Unavailable, "Failed.")
                        .try_with_attached_classification(class("lookup_failed")),
                ),
                12..=15 => (
                    2,
                    Error::for_system(Kind::Unavailable, "Failed.")
                        .try_with_attached_classification(class("lookup_failed")),
                ),
                11 => (
                    3,
                    Error::for_system(Kind::Unavailable, "Failed.")
                        .try_with_attached_classification(class("lookup_failed")),
                ),
                1..=10 => (
                    4,
                    Err(Error::for_system(
                        Kind::InvalidInput,
                        "Error classification requires both namespace and code.",
                    )),
                ),
                17..=31 => (
                    5,
                    Err(Error::for_system(
                        Kind::InvalidInput,
                        "Error classification must use either a Classification or namespace and code, not both.",
                    )),
                ),
                _ => unreachable!("all five-bit states are listed"),
            };
            assert_eq!(actual, expected, "occurrence={occurrence} mask={mask}");
            partitions[partition] += 1;
        }
    }
    assert_eq!(partitions, [1, 1, 4, 1, 10, 15]);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10, EC-T11
/// Role: test
/// Test size: SM
#[test]
fn builder_explicit_namespace_precedence_success() {
    for fallback in 0..4 {
        for explicit_first in [false, true] {
            let mut builder = ready().code("lookup_failed");
            if explicit_first {
                builder = builder.namespace(class("lookup_failed").namespace().clone());
            }
            if fallback & 1 != 0 {
                builder = builder.scope("invalid:scope");
            }
            if fallback & 2 != 0 {
                builder = builder.origin(Origin::Gateway("invalid:contract"));
            }
            if !explicit_first {
                builder = builder.namespace(class("lookup_failed").namespace().clone());
            }
            assert_eq!(
                is_ok!(builder.try_build()),
                Error::for_system(Kind::Unavailable, "Failed.")
                    .try_with_attached_classification(class("lookup_failed"))
                    .expect("absent")
            );
        }
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10
/// Role: test
/// Test size: SM
#[test]
fn builder_namespace_validation_timing_error() {
    assert_eq!(
        OriginNamespace::try_new("bad:scope", Origin::Gateway("contract")),
        Err(Error::for_system(Kind::InvalidInput, INVALID_NAMESPACE))
    );
    let collected = Error::builder()
        .scope("bad:scope")
        .origin(Origin::Gateway("contract"))
        .code("INVALID");
    assert_error(
        collected.clone().try_build(),
        Kind::InvalidInput,
        "Error audience is required.",
    );
    assert_error(
        collected
            .system()
            .kind(Kind::Unavailable)
            .message("Failed.")
            .try_build(),
        Kind::InvalidInput,
        INVALID_NAMESPACE,
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T13
/// Role: test
/// Test size: SM
#[test]
fn builder_pending_clone_and_debug_cover_new_slots_success() {
    let invalid = ready()
        .scope("bad:scope")
        .origin(Origin::Gateway("bad:contract"))
        .code("INVALID");
    assert!(!format!("{invalid:?}").is_empty());
    let repaired = invalid
        .clone()
        .scope("user-application")
        .origin(Origin::Gateway("find-user-gw"))
        .code("lookup_failed");
    assert_error(invalid.try_build(), Kind::InvalidInput, INVALID_NAMESPACE);
    assert_eq!(
        is_ok!(repaired.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
    let partial = ready().scope("user-application");
    let complete = partial
        .clone()
        .origin(Origin::Gateway("find-user-gw"))
        .code("lookup_failed");
    assert_error(
        partial.try_build(),
        Kind::InvalidInput,
        "Error classification requires both namespace and code.",
    );
    assert_eq!(
        is_ok!(complete.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
}
