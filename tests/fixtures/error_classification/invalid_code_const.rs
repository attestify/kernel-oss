use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};

static INVALID: Classification = Classification::new(
    OriginNamespace::try_new_static("user-application", Origin::Gateway("find-user-gw"))
        .expect("code must be valid"),
    OriginCode::try_new_static("INVALID").expect("code must be valid"),
);

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T02, EC-T04
/// Role: test
/// Test size: MD
/// Independent typed static Classification with valid namespace and invalid code; initializer expect. E0080 identifying code establishment. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let _ = &INVALID;
}
