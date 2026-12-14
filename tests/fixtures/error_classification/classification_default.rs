use kernel_oss::error::Classification;

fn requires_default<T: Default>() -> T {
    T::default()
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03, EC-T13
/// Role: test
/// Test size: MD
/// A generic Default bound on actual Classification. E0277; no invalid finalized default. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let _ = requires_default::<Classification>();
}
