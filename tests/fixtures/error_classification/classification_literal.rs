use kernel_oss::error::{Classification, Origin, OriginCode, OriginNamespace};

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: MD
/// Attempt Classification struct literal with named namespace/code fields. E0451 for private fields; valid values avoid incidental failures. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let _ = Classification {
        namespace: OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))
            .expect("valid"),
        code: OriginCode::try_new("lookup_failed").expect("valid"),
    };
}
