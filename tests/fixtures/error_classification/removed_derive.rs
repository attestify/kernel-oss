use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};
use kernel_oss::error::{Error, Kind};

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15
/// Role: test
/// Test size: MD
/// Call try_with_derived_provenance with valid new Classification. E0599, independent of all other removed APIs. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let classification = Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("valid assigned namespace"),
        OriginCode::try_new("lookup_failed").expect("valid fixed code"),
    );
    let error = Error::for_system(Kind::Unknown, "bounded");
    let _ = error.try_with_derived_provenance(classification);
}
