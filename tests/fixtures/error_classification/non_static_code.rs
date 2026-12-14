use kernel_oss::error::OriginCode;

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T04
/// Role: test
/// Test size: MD
/// Independent actual Code static constructor/local String lifetime violation. E0597. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let input = String::from("lookup_failed");
    let _ = OriginCode::try_new_static(input.as_str());
}
