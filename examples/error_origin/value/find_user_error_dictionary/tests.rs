//! Ordinary-interface evidence for the parent teaching/support contract.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T04, EC-T08, EC-T14
//! Role: test

use crate::value::{FindUserErrorDictionary, FindUserRuntimeErrorDictionary};
use kernel_oss::error::{
    Audience, Classification, Error, ErrorDefinition, Kind, Origin, OriginCode, OriginNamespace,
};
use test_framework_oss::is_ok;
/// Constructs the independently expected teaching namespace/code pair through public runtime APIs for valid fixture input.
fn expected(code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("teaching namespace"),
        OriginCode::try_new(code).expect("teaching code"),
    )
}

/// Use the actual compiled case/getter; complete pair equals the approved teaching namespace and lookup_failed; ordinary occurrence construction matches its exact approved audience/kind/message. Runtime preparation uses actual Result, not a fake invalid-configuration seam.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T04,EC-T08,EC-T14
/// Role: test
/// Test size: SM
#[test]
fn compiled_lookup_failed_definition_success() {
    let definition = FindUserErrorDictionary::LookupFailed;
    assert_eq!(definition.error(), expected("lookup_failed"));
    let result = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(definition)
        .try_build();
    let actual = is_ok!(result);
    assert_eq!(
        actual,
        Error::for_system(Kind::Unavailable, "User lookup is unavailable.")
            .try_with_attached_classification(expected("lookup_failed"))
            .expect("classification absent")
    );
    assert_eq!(actual.audience(), Audience::System);
}

/// Use the actual compiled case/getter; complete pair equals the approved teaching namespace and stored_identity_mismatch; ordinary occurrence construction matches its exact approved audience/kind/message. Runtime preparation uses actual Result, not a fake invalid-configuration seam.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T04,EC-T08,EC-T14
/// Role: test
/// Test size: SM
#[test]
fn compiled_stored_identity_mismatch_definition_success() {
    let definition = FindUserErrorDictionary::StoredIdentityMismatch;
    assert_eq!(definition.error(), expected("stored_identity_mismatch"));
    let result = Error::builder()
        .system()
        .kind(Kind::InvalidData)
        .message("Stored user identity does not match the request.")
        .classification(definition)
        .try_build();
    let actual = is_ok!(result);
    assert_eq!(
        actual,
        Error::for_system(
            Kind::InvalidData,
            "Stored user identity does not match the request."
        )
        .try_with_attached_classification(expected("stored_identity_mismatch"))
        .expect("classification absent")
    );
    assert_eq!(actual.audience(), Audience::System);
}

/// Repeated retrieval of each ordinary case/getter preserves complete identity and source; source review separately proves absence of lazy work/I/O.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08,EC-T14
/// Role: test
/// Test size: SM
#[test]
fn compiled_retrieval_is_stable_success() {
    for (definition, code) in [
        (FindUserErrorDictionary::LookupFailed, "lookup_failed"),
        (
            FindUserErrorDictionary::StoredIdentityMismatch,
            "stored_identity_mismatch",
        ),
    ] {
        assert_eq!(definition.error(), definition.error());
        assert_eq!(definition.error(), expected(code));
        let runtime =
            FindUserRuntimeErrorDictionary::try_new().expect("complete runtime preparation");
        let entry = if code == "lookup_failed" {
            runtime.lookup_failed()
        } else {
            runtime.stored_identity_mismatch()
        };
        assert_eq!(definition.error(), entry.error());
    }
}
