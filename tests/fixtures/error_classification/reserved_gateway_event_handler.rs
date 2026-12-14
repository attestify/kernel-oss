use kernel_oss::error::Origin;

/// Rejects the reserved GatewayEventHandler role with E0599: Origin exposes no such variant.
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01, EC-T15
/// Role: test
/// Test size: SM
fn main() {
    let _ = Origin::GatewayEventHandler("reserved");
}
