//! Ordinary-interface evidence for the parent teaching/support contract.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T08, EC-T14
//! Role: test

use crate::value::FindUserRuntimeErrorDictionary;
use kernel_oss::error::{Classification, ErrorDefinition, Origin, OriginCode, OriginNamespace};
/// Constructs the expected complete teaching pair without calling the private prepared-entry constructor.
fn expected(code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("teaching namespace"),
        OriginCode::try_new(code).expect("teaching code"),
    )
}

/// Obtain lookup_failed only through the ordinary runtime dictionary getter; repeated actual ErrorDefinition calls preserve full pair. No private constructor or field access.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08, EC-T14
/// Role: test
/// Test size: SM
#[test]
fn prepared_lookup_failed_retrieval_success() {
    let dictionary =
        FindUserRuntimeErrorDictionary::try_new().expect("complete runtime preparation");
    let entry = dictionary.lookup_failed();
    assert_eq!(entry.error(), expected("lookup_failed"));
    assert_eq!(entry.error(), expected("lookup_failed"));
}

/// Obtain stored_identity_mismatch only through the ordinary runtime dictionary getter; repeated actual ErrorDefinition calls preserve full pair. No private constructor or field access.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08, EC-T14
/// Role: test
/// Test size: SM
#[test]
fn prepared_stored_identity_mismatch_retrieval_success() {
    let dictionary =
        FindUserRuntimeErrorDictionary::try_new().expect("complete runtime preparation");
    let entry = dictionary.stored_identity_mismatch();
    assert_eq!(entry.error(), expected("stored_identity_mismatch"));
    assert_eq!(entry.error(), expected("stored_identity_mismatch"));
}
