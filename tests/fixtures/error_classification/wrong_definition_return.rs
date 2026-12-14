#[path = "value/wrong_definition_return/mod.rs"]
mod value;

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T08
/// Role: test
/// Test size: MD
/// Load its local named-type module; complete method returns actual Error instead of Classification. E0053 for wrong signature. Independent expected rejection; require its exact diagnostic code AND named obligation, after its real positive control; setup/cache/import errors never count.
fn main() {
    let _ = value::WrongDefinitionReturn;
}
