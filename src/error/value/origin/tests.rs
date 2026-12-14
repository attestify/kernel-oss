//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: test
//! Test size: SM

use crate::error::{Error, Kind, Origin, OriginNamespace};

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01, EC-T12
/// Role: test
/// Test size: SM
#[test]
fn origin_owned_role_collection_success() {
    let namespace = {
        let scope = String::from("fixed-library");
        let contract = String::from("owned-contract");
        OriginNamespace::try_new(scope, Origin::Kernel(contract)).expect("owned fields")
    };
    assert_eq!(
        namespace.as_str(),
        "arn:error:fixed-library:kernel:owned-contract"
    );
    let error = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("Unavailable.")
        .scope(String::from("fixed-library"))
        .origin(Origin::Kernel(String::from("owned-contract")))
        .code("missing")
        .try_build()
        .expect("complete");
    assert_eq!(
        error.classification().expect("classified").namespace(),
        &namespace
    );
}
