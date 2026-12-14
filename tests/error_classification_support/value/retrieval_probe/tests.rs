//! Ordinary-interface evidence for the parent teaching/support contract.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T19
//! Role: test

use super::RetrievalProbe;
use kernel_oss::error::{Classification, ErrorDefinition, Origin, OriginCode, OriginNamespace};
use std::cell::Cell;
/// Constructs the supplied valid witness Classification through public APIs; it does not observe or change the retrieval counter.
fn expected(code: &str) -> Classification {
    Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("teaching namespace"),
        OriginCode::try_new(code).expect("teaching code"),
    )
}

/// Construct the ordinary instrument with a prepared Classification and external Cell; count remains unchanged. No builder call in this witness test.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T19
/// Role: test
/// Test size: SM
#[test]
fn construction_does_not_retrieve_success() {
    let count = Cell::new(7);
    let _probe = RetrievalProbe::new(expected("lookup_failed"), &count);
    assert_eq!(count.get(), 7);
}

/// Invoke the actual ErrorDefinition directly twice; each returns the complete supplied pair and increases the externally observable count once. No builder proof is claimed.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T19
/// Role: test
/// Test size: SM
#[test]
fn direct_retrieval_returns_pair_and_counts_once_success() {
    let count = Cell::new(0);
    let configured = expected("lookup_failed");
    let probe = RetrievalProbe::new(configured.clone(), &count);
    assert_eq!(probe.error(), configured);
    assert_eq!(count.get(), 1);
    assert_eq!(probe.error(), configured);
    assert_eq!(count.get(), 2);
}
