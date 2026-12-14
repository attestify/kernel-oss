use kernel_oss::error::OriginNamespace;

/// Rejects a raw-ARN-only static constructor call with E0061: a typed Origin argument is required.
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T04, EC-T15
/// Role: test
/// Test size: SM
fn main() {
    let _ = OriginNamespace::try_new_static("arn:error:example:kernel:error");
}
