//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: test
//! Test size: SM

use crate::error::Audience;
use std::hash::{Hash, Hasher};

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T05
/// Role: test
/// Test size: SM
/// Verifies preserved public enum copy clone and equality behavior.
#[test]
fn audience_copy_clone_and_equality_success() {
    let values = [Audience::User, Audience::System];
    for (i, value) in values.iter().enumerate() {
        let copy = *value;
        let cloned = Clone::clone(value);
        assert_eq!(copy, cloned);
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
/// Verifies preserved public enum hash respects identity behavior.
#[test]
fn audience_hash_respects_identity_success() {
    for value in [Audience::User, Audience::System] {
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
/// Verifies preserved public enum debug matches variant names behavior.
#[test]
fn audience_debug_matches_variant_names_success() {
    assert_eq!(format!("{:?}", Audience::User), "User");
    assert_eq!(format!("{:?}", Audience::System), "System");
}
