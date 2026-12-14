//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: test
//! Test size: SM

use crate::error::{Error, Kind, OriginCode};
use crate::values::Value;

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T02, EC-T03
/// Role: test
/// Test size: SM
#[test]
fn code_1_and_64_byte_boundaries_success() {
    for text in [
        "a",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ] {
        let owned = String::from(text);
        let runtime = OriginCode::try_new(owned).expect("valid code");
        let fixed = OriginCode::try_new_static(text).expect("static code");
        assert_eq!(runtime.as_str(), text);
        assert_eq!(runtime, fixed);
        assert_eq!(runtime.clone(), fixed);
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T02
/// Role: test
/// Test size: SM
#[test]
fn code_empty_and_65_byte_boundaries_error() {
    for text in [
        "",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ] {
        assert_eq!(
            OriginCode::try_new(text),
            Err(Error::for_system(
                Kind::InvalidInput,
                "Error origin code is invalid."
            ))
        );
        assert!(OriginCode::try_new_static(text).is_none());
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T02
/// Role: test
/// Test size: SM
#[test]
fn code_invalid_grammar_error() {
    for text in ["A", "aA", "1a", "a-b", "a b", " a", "a/b", "a:b", "é"] {
        assert_eq!(
            OriginCode::try_new(text),
            Err(Error::for_system(
                Kind::InvalidInput,
                "Error origin code is invalid."
            ))
        );
        assert!(OriginCode::try_new_static(text).is_none());
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: SM
#[test]
fn code_value_and_formatting_success() {
    for text in [
        "a",
        "lookup_failed",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ] {
        for value in [
            OriginCode::try_new(text).expect("runtime"),
            OriginCode::try_new_static(text).expect("static"),
        ] {
            let before = value.clone();
            assert_eq!(value.value(), value.as_str());
            assert_eq!(format!("{value}"), text);
            assert_eq!(value.to_string(), text);
            assert_eq!(value, before);
        }
    }
}
