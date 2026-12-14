//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: test
//! Test size: SM

use crate::error::Kind;
use std::hash::{Hash, Hasher};

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T05
/// Role: test
/// Test size: SM
#[test]
fn kind_copy_clone_and_equality_success() {
    let values = [
        Kind::InvalidInput,
        Kind::NotFound,
        Kind::AlreadyExists,
        Kind::Unauthenticated,
        Kind::PermissionDenied,
        Kind::Conflict,
        Kind::FailedPrecondition,
        Kind::ResourceExhausted,
        Kind::Unavailable,
        Kind::TimedOut,
        Kind::Cancelled,
        Kind::InvalidData,
        Kind::Unsupported,
        Kind::Internal,
        Kind::Unknown,
    ];
    for (i, value) in values.iter().enumerate() {
        let copy = *value;
        assert_eq!(copy, Clone::clone(value));
        for (j, other) in values.iter().enumerate() {
            assert_eq!(value == other, i == j);
        }
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T05
/// Role: test
/// Test size: SM
#[test]
fn kind_hash_respects_identity_success() {
    for value in [
        Kind::InvalidInput,
        Kind::NotFound,
        Kind::AlreadyExists,
        Kind::Unauthenticated,
        Kind::PermissionDenied,
        Kind::Conflict,
        Kind::FailedPrecondition,
        Kind::ResourceExhausted,
        Kind::Unavailable,
        Kind::TimedOut,
        Kind::Cancelled,
        Kind::InvalidData,
        Kind::Unsupported,
        Kind::Internal,
        Kind::Unknown,
    ] {
        let mut left = std::collections::hash_map::DefaultHasher::new();
        let mut right = std::collections::hash_map::DefaultHasher::new();
        value.hash(&mut left);
        Clone::clone(&value).hash(&mut right);
        assert_eq!(left.finish(), right.finish());
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T05
/// Role: test
/// Test size: SM
#[test]
fn kind_debug_matches_variant_names_success() {
    assert_eq!(format!("{:?}", Kind::InvalidInput), "InvalidInput");
    assert_eq!(format!("{:?}", Kind::NotFound), "NotFound");
    assert_eq!(format!("{:?}", Kind::AlreadyExists), "AlreadyExists");
    assert_eq!(format!("{:?}", Kind::Unauthenticated), "Unauthenticated");
    assert_eq!(format!("{:?}", Kind::PermissionDenied), "PermissionDenied");
    assert_eq!(format!("{:?}", Kind::Conflict), "Conflict");
    assert_eq!(
        format!("{:?}", Kind::FailedPrecondition),
        "FailedPrecondition"
    );
    assert_eq!(
        format!("{:?}", Kind::ResourceExhausted),
        "ResourceExhausted"
    );
    assert_eq!(format!("{:?}", Kind::Unavailable), "Unavailable");
    assert_eq!(format!("{:?}", Kind::TimedOut), "TimedOut");
    assert_eq!(format!("{:?}", Kind::Cancelled), "Cancelled");
    assert_eq!(format!("{:?}", Kind::InvalidData), "InvalidData");
    assert_eq!(format!("{:?}", Kind::Unsupported), "Unsupported");
    assert_eq!(format!("{:?}", Kind::Internal), "Internal");
    assert_eq!(format!("{:?}", Kind::Unknown), "Unknown");
}
