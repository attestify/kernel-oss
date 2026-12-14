use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};

const INVALID: Classification = Classification::new(
    OriginNamespace::try_new_static("user:application", Origin::Gateway("find-user-gw"))
        .expect("namespace must be valid"),
    OriginCode::try_new_static("lookup_failed").expect("namespace must be valid"),
);

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01, EC-T04
/// Role: test
/// Test size: MD
/// Complete typed const Classification with invalid scope namespace and valid code; expect inside initializer. E0080 identifying namespace establishment; no stored Option or runtime panic. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let _ = &INVALID;
}
