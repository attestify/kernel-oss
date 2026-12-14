#[path = "../../error_classification_support/mod.rs"]
mod error_classification_support;
#[path = "../../../examples/error_origin/value/mod.rs"]
mod value;

use error_classification_support::RetrievalProbe;
use kernel_oss::error::{
    Audience, Classification, Error, ErrorBuilder, ErrorDefinition, Kind, Origin, OriginCode,
    OriginNamespace,
};
use std::cell::Cell;
use value::{FindUserErrorDictionary, FindUserRuntimeErrorDictionary};

const COMPILED: Classification = Classification::new(
    OriginNamespace::try_new_static("user-application", Origin::Gateway("find-user-gw"))
        .expect("assigned static namespace"),
    OriginCode::try_new_static("lookup_failed").expect("fixed static code"),
);
static STATIC: Classification = Classification::new(
    OriginNamespace::try_new_static("user-application", Origin::Gateway("find-user-gw"))
        .expect("assigned static namespace"),
    OriginCode::try_new_static("lookup_failed").expect("fixed static code"),
);

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03, EC-T04, EC-T05, EC-T06, EC-T07, EC-T08, EC-T09, EC-T10, EC-T11, EC-T13, EC-T14, EC-T18
/// Role: test
/// Test size: MD
/// Actual root imports of Classification, Namespace and Code; complete typed const AND static Classifications; runtime values; actual compiled/runtime teaching dictionaries; owned/borrowed definitions and Classification; &dyn and reference forwarding; no input trait bounds/import; ended input lifetime; real ordinary/builder/attach/clear APIs. Build first, execute actual binary silently with successful exit. No local replacement Error/trait/SDK. Positive program exits 0 and is silent.
fn main() -> Result<(), Error> {
    let root: Classification = COMPILED.clone();
    let namespace: OriginNamespace = root.namespace().clone();
    let code: OriginCode = root.code().clone();
    let runtime = Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))?,
        OriginCode::try_new(code.as_str())?,
    );
    assert_eq!(runtime.namespace(), &namespace);
    assert_eq!(root, runtime);
    assert_eq!(STATIC, runtime);
    let compiled = FindUserErrorDictionary::LookupFailed;
    let dictionary = FindUserRuntimeErrorDictionary::try_new()?;
    assert_eq!(compiled.error(), runtime);
    assert_eq!(dictionary.lookup_failed().error(), runtime);
    assert_eq!(
        FindUserErrorDictionary::StoredIdentityMismatch.error(),
        dictionary.stored_identity_mismatch().error()
    );
    let object: &dyn ErrorDefinition = &compiled;
    assert_eq!(object.error(), runtime);
    assert_eq!(ErrorDefinition::error(&object), runtime);
    let owned = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(compiled)
        .try_build()?;
    let borrowed = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(dictionary.lookup_failed())
        .try_build()?;
    assert_eq!(owned, borrowed);
    assert!(owned.has_classification(&runtime));
    let plain = Error::for_system(Kind::Unavailable, "User lookup is unavailable.");
    assert_eq!(plain.audience(), Audience::System);
    assert_eq!(plain.message(), "User lookup is unavailable.");
    assert_eq!(
        plain.try_with_attached_classification(runtime.clone())?,
        owned
    );
    assert_eq!(owned.without_classification(), plain);
    assert!(plain.classification().is_none());
    assert_eq!(
        owned.try_with_attached_classification(runtime.clone()),
        Err(Error::for_system(
            Kind::FailedPrecondition,
            "Error classification cannot be attached because it is already present.",
        ))
    );
    let raw = Error::builder()
        .audience(Audience::System)
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .namespace(runtime.namespace().clone())
        .code(runtime.code().as_str())
        .try_build()?;
    assert_eq!(owned, raw);
    let fallback = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .scope("user-application")
        .origin(Origin::Gateway("find-user-gw"))
        .code("lookup_failed")
        .try_build()?;
    assert_eq!(fallback, owned);
    let plain_builder = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .try_build()?;
    assert_eq!(plain_builder, plain);
    let builder: ErrorBuilder = {
        let count = Cell::new(0);
        let definition = RetrievalProbe::new(runtime.clone(), &count);
        // RetrievalProbe deliberately has no Clone, Debug, or Default implementation.
        let builder = Error::builder()
            .system()
            .kind(Kind::Unavailable)
            .message("User lookup is unavailable.")
            .classification(definition);
        assert_eq!(count.get(), 1);
        builder
    };
    assert_eq!(builder.try_build()?, owned);
    let value_input = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(runtime.clone())
        .try_build()?;
    let borrowed_value_input = Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(&runtime)
        .try_build()?;
    assert_eq!(value_input, owned);
    assert_eq!(borrowed_value_input, owned);
    let empty = ErrorBuilder::default();
    assert_eq!(
        empty.try_build(),
        Err(Error::for_system(
            Kind::InvalidInput,
            "Error audience is required.",
        ))
    );
    Ok(())
}
