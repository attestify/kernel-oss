//! Blueprint: kernel-new-identity-gw@0.2.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T01, NI-T02, NI-T03, NI-T11, NI-T13
//! Layout: NI-F10
//! Test size: SM
//!
//! Separate public-only consumer. Its only dependency is the actual Kernel path;
//! complete typed Error equality and classification access are used without a local
//! replacement API or an added test-framework dependency. Success is silent.

use kernel_oss::error::{Audience, Error, Kind};
use kernel_oss::gateway::new_identity::{NewIdentityResponse, NewIdentityResponseBuilder};
use kernel_oss::ulid::ULID;

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: MD
fn main() {
    let candidate = ULID::from_parts(1, 42);
    let builder = NewIdentityResponseBuilder::new().identity(candidate);
    assert_eq!(
        format!("{builder:?}"),
        "NewIdentityResponseBuilder([REDACTED])"
    );
    let response = builder
        .try_build()
        .expect("nonzero public candidate finalizes");
    let borrowed: &ULID = response.identity();
    assert_eq!(*borrowed, candidate);
    assert_eq!(format!("{response:?}"), "NewIdentityResponse([REDACTED])");
    let missing: Result<NewIdentityResponse, Error> = NewIdentityResponse::builder().try_build();
    assert_eq!(
        missing,
        Err(Error::for_system(
            Kind::InvalidInput,
            "A new identity response requires an identity."
        ))
    );
    assert!(missing.as_ref().err().is_some_and(
        |error| error.audience() == Audience::System && error.classification().is_none()
    ));
    let nil = NewIdentityResponse::builder()
        .identity(ULID::nil())
        .try_build();
    assert_eq!(
        nil,
        Err(Error::for_system(
            Kind::InvalidInput,
            "A new identity response cannot contain a nil identity."
        ))
    );
    assert!(
        nil.as_ref()
            .err()
            .is_some_and(|error| error.classification().is_none())
    );
    fn response_bounds<T: Clone + Eq + std::fmt::Debug + Send + Sync>() {}
    fn builder_bounds<T: Clone + Default + std::fmt::Debug + Send + Sync>() {}
    response_bounds::<NewIdentityResponse>();
    builder_bounds::<NewIdentityResponseBuilder>();
}
