use kernel_oss::error::Error;

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08
/// Role: test
/// Test size: MD
/// Supply a concrete non-definition (e.g. u8) to actual builder classification. E0277 for ErrorDefinition, not a missing import. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let _ = Error::builder().classification(7_u8);
}
