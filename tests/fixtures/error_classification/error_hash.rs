use kernel_oss::error::Error;

fn requires_hash<T: std::hash::Hash>() {}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T06, EC-T13
/// Role: test
/// Test size: MD
/// A generic Hash bound on actual Error. E0277; complete equality does not imply selected hashing. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    requires_hash::<Error>();
}
