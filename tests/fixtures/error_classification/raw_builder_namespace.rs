use kernel_oss::error::Error;

/// Rejects a raw ARN string at namespace collection with E0308: a validated OriginNamespace is required.
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T10, EC-T15
/// Role: test
/// Test size: SM
fn main() {
    let _ = Error::builder().namespace("arn:error:example:kernel:error");
}
