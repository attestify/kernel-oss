//! External consumers of the real root/nested Error API and owned definition collection.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T03, EC-T08, EC-T09, EC-T10, EC-T12, EC-T13, EC-T14
//! Role: test
//! Test size: SM

//! The real teaching/probe modules are shared, never copied. Instrument fidelity
//! is checked through its ordinary constructor/trait before builder observations
//! are credited. No private Kernel state or production-purity claim is involved.

use kernel_oss::error::{
    Audience, Classification, Error, ErrorBuilder, Kind, Origin, OriginCode, OriginNamespace,
};
use std::cell::Cell;
use test_framework_oss::{is_error, is_ok, kernel_error_eq};

#[path = "../examples/error_origin/value/mod.rs"]
mod value;
use value::{FindUserErrorDictionary, FindUserRuntimeErrorDictionary};
#[path = "error_classification_support/mod.rs"]
mod error_classification_support;

/// Builds the complete expected pair through actual public constructors; supplied codes in these fixtures are valid.
fn class(code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("valid fixture namespace"),
        OriginCode::try_new(code).expect("valid fixture code"),
    )
}
/// Prepares fixed required occurrence fields only; the consumer test supplies its actual definition input.
fn ready() -> ErrorBuilder {
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("Failed.")
}

/// Construct and compare all three value types through their sole error-root imports; no type-name-string substitute.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: SM
#[test]
fn root_value_imports_and_classification_identity_success() {
    let root = class("lookup_failed");
    let root_again: Classification = root.clone();
    let namespace_again: OriginNamespace = root.namespace().clone();
    let code_again: OriginCode = root.code().clone();
    assert_eq!(root_again, root);
    assert_eq!(&namespace_again, root_again.namespace());
    assert_eq!(&code_again, root_again.code());
    // Public consumers can require the exact associated str type, beyond merely
    // comparing text through a concrete accessor.
    let namespace_value: &dyn kernel_oss::values::Value<ValueType = str> = &namespace_again;
    let code_value: &dyn kernel_oss::values::Value<ValueType = str> = &code_again;
    assert_eq!(namespace_value.value(), namespace_again.as_str());
    assert_eq!(code_value.value(), code_again.as_str());
}

/// Use both compiled enum cases and both ordinary borrowed runtime getters directly in the inherent setter, without importing ErrorDefinition at the call site.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08,EC-T14
/// Role: test
/// Test size: SM
#[test]
fn owned_and_borrowed_dictionary_inputs_success() {
    for (definition, code) in [
        (FindUserErrorDictionary::LookupFailed, "lookup_failed"),
        (
            FindUserErrorDictionary::StoredIdentityMismatch,
            "stored_identity_mismatch",
        ),
    ] {
        assert_eq!(
            is_ok!(ready().classification(definition).try_build()).classification(),
            Some(&class(code))
        );
    }
    let dictionary =
        FindUserRuntimeErrorDictionary::try_new().expect("complete runtime preparation");
    for (definition, code) in [
        (dictionary.lookup_failed(), "lookup_failed"),
        (
            dictionary.stored_identity_mismatch(),
            "stored_identity_mismatch",
        ),
    ] {
        assert_eq!(
            is_ok!(ready().classification(definition).try_build()).classification(),
            Some(&class(code))
        );
    }
}

/// External probe counter starts unchanged; each setter retrieves exactly once; inspect the resulting complete Classification.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T09
/// Role: test
/// Test size: SM
#[test]
fn definition_collection_retrieves_once_success() {
    let count = Cell::new(0);
    let pair = class("lookup_failed");
    let definition = error_classification_support::RetrievalProbe::new(pair.clone(), &count);
    let builder = ready().classification(definition);
    assert_eq!(count.get(), 1);
    let actual = is_ok!(builder.try_build());
    assert_eq!(actual.classification(), Some(&pair));
    assert_eq!(count.get(), 1);
}

/// Two prepared setters retrieve twice and retain only the last full pair; one setter never gets silently replayed.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T09,EC-T12
/// Role: test
/// Test size: SM
#[test]
fn definition_replacement_retrieves_once_per_setter_success() {
    let count = Cell::new(0);
    let first = error_classification_support::RetrievalProbe::new(class("lookup_failed"), &count);
    let second = error_classification_support::RetrievalProbe::new(class("other"), &count);
    let builder = ready().classification(&first);
    assert_eq!(count.get(), 1);
    let builder = builder.classification(&second);
    assert_eq!(count.get(), 2);
    assert_eq!(
        is_ok!(builder.try_build()).classification(),
        Some(&class("other"))
    );
    assert_eq!(count.get(), 2);
}

/// After collection, clone and build separately while observing the same external counter; neither operation retrieves again.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T09,EC-T13
/// Role: test
/// Test size: SM
#[test]
fn definition_clone_and_finalization_do_not_retrieve_success() {
    let count = Cell::new(0);
    let definition =
        error_classification_support::RetrievalProbe::new(class("lookup_failed"), &count);
    let builder = ready().classification(&definition);
    assert_eq!(count.get(), 1);
    let clone = builder.clone();
    assert_eq!(count.get(), 1);
    assert_eq!(
        is_ok!(builder.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
    assert_eq!(
        is_ok!(clone.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
    assert_eq!(count.get(), 1);
}

/// End ordinary probe, prepared input and externally owned counter lifetimes before cloning/building; final result still owns the full pair.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T09
/// Role: test
/// Test size: SM
#[test]
fn definition_and_counter_lifetimes_end_before_build_success() {
    let builder = {
        let count = Cell::new(0);
        let definition =
            error_classification_support::RetrievalProbe::new(class("lookup_failed"), &count);
        let builder = ready().classification(&definition);
        assert_eq!(count.get(), 1);
        builder
    };
    let clone = builder.clone();
    assert_eq!(
        is_ok!(builder.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
    assert_eq!(
        is_ok!(clone.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
}

/// Call prepared setter on otherwise incomplete builder; counter advances once immediately, then exact audience-required failure adds no retrieval.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T09,EC-T10
/// Role: test
/// Test size: SM
#[test]
fn definition_collection_precedes_required_field_error() {
    let count = Cell::new(0);
    let definition =
        error_classification_support::RetrievalProbe::new(class("lookup_failed"), &count);
    let builder = Error::builder().classification(definition);
    assert_eq!(count.get(), 1);
    let result = builder.try_build();
    kernel_error_eq!(
        &result,
        Kind::InvalidInput,
        Audience::System,
        "Error audience is required."
    );
    let error = is_error!(result);
    assert_eq!(
        error,
        Error::for_system(Kind::InvalidInput, "Error audience is required.")
    );
    assert!(error.classification().is_none());
    assert_eq!(count.get(), 1);
}

/// A single prepared identity works directly; ordinary unclassified errors and unchanged pass-through need no dictionary.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08,EC-T14
/// Role: test
/// Test size: SM
#[test]
fn plain_classification_needs_no_dictionary_success() {
    let pair = class("lookup_failed");
    let direct = Error::for_system(Kind::Unavailable, "Failed.");
    assert!(direct.classification().is_none());
    assert_eq!(is_ok!(ready().try_build()), direct);
    let classified = is_ok!(ready().classification(&pair).try_build());
    assert_eq!(classified.classification(), Some(&pair));
    let result: Result<(), Error> = Err(classified.clone());
    assert_eq!(is_error!(result), classified);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01, EC-T12
/// Role: test
/// Test size: SM
#[test]
fn namespace_owned_input_conversion_success() {
    use error_classification_support::IntoStringProbe;
    let value = {
        let count = Cell::new(0);
        let scope = String::from("fixed-library");
        let contract = String::from("fixed-contract");
        // Scope is Into-only, contract a different ordinary input type.
        let value = OriginNamespace::try_new(
            IntoStringProbe::new(&scope, &count),
            Origin::Kernel(contract),
        )
        .expect("valid fields");
        assert_eq!(count.get(), 1);
        let contract_count = Cell::new(0);
        let second = OriginNamespace::try_new(
            "fixed-library",
            Origin::Kernel(IntoStringProbe::new("fixed-contract", &contract_count)),
        )
        .expect("valid fields");
        assert_eq!(contract_count.get(), 1);
        assert_eq!(value, second);
        value
    };
    assert_eq!(
        value.as_str(),
        "arn:error:fixed-library:kernel:fixed-contract"
    );
    let count = Cell::new(0);
    let both = OriginNamespace::try_new(
        IntoStringProbe::new("fixed-library", &count),
        Origin::Kernel(IntoStringProbe::new("fixed-contract", &count)),
    )
    .expect("valid fields");
    assert_eq!(count.get(), 2);
    assert_eq!(both, value);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T12
/// Role: test
/// Test size: SM
#[test]
fn builder_owned_conversions_success() {
    use error_classification_support::IntoStringProbe;
    let builder = {
        let scope = String::from("user-application");
        let contract = String::from("find-user-gw");
        let code = String::from("lookup_failed");
        let count = Cell::new(0);
        let builder = ready().scope(IntoStringProbe::new(&scope, &count));
        assert_eq!(count.get(), 1);
        let builder = builder.origin(Origin::Gateway(IntoStringProbe::new(&contract, &count)));
        assert_eq!(count.get(), 2);
        let builder = builder.code(IntoStringProbe::new(&code, &count));
        assert_eq!(count.get(), 3);
        let clone = builder.clone();
        assert_eq!(count.get(), 3);
        assert_eq!(
            is_ok!(clone.try_build()).classification(),
            Some(&class("lookup_failed"))
        );
        assert_eq!(count.get(), 3);
        builder
    };
    let clone = builder.clone();
    assert_eq!(
        is_ok!(builder.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
    assert_eq!(
        is_ok!(clone.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: SM
#[test]
fn namespace_formatter_failure_error() {
    use error_classification_support::FailingWriter;
    use std::fmt::Write;
    let value: OriginNamespace =
        OriginNamespace::try_new("a", Origin::Kernel("a".repeat(109))).expect("128 byte namespace");
    let before = value.clone();
    let attempts = Cell::new(0);
    let mut writer = FailingWriter::new(&attempts);
    assert_eq!(write!(&mut writer, "{value}"), Err(std::fmt::Error));
    assert!(attempts.get() > 0);
    assert_eq!(value, before);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: SM
#[test]
fn code_formatter_failure_error() {
    use error_classification_support::FailingWriter;
    use std::fmt::Write;
    let value: OriginCode = OriginCode::try_new("a".repeat(64)).expect("64 byte code");
    let before = value.clone();
    let attempts = Cell::new(0);
    let mut writer = FailingWriter::new(&attempts);
    assert_eq!(write!(&mut writer, "{value}"), Err(std::fmt::Error));
    assert!(attempts.get() > 0);
    assert_eq!(value, before);
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08, EC-T09
/// Role: test
/// Test size: SM
#[test]
fn borrowed_trait_object_definition_collection_success() {
    let count = Cell::new(0);
    let definition =
        error_classification_support::RetrievalProbe::new(class("lookup_failed"), &count);
    let object: &dyn kernel_oss::error::ErrorDefinition = &definition;
    let builder = ready().classification(object);
    assert_eq!(count.get(), 1);
    assert_eq!(
        is_ok!(builder.try_build()).classification(),
        Some(&class("lookup_failed"))
    );
    assert_eq!(count.get(), 1);
}
