//! Silent deterministic teaching recipes; no product vocabulary or production driver is supplied.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T08, EC-T14
//! Role: implementation

use kernel_oss::error::{
    Audience, Classification, Error, Kind, Origin, OriginCode, OriginNamespace,
};

#[path = "error_origin/value/mod.rs"]
mod value;
use value::{FindUserErrorDictionary, FindUserRuntimeErrorDictionary};

// These small example-only functions keep the separate public API recipes
// callable by the example companion without introducing another runtime owner.
fn compiled_lookup_failure() -> Result<Error, Error> {
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(FindUserErrorDictionary::LookupFailed)
        .try_build()
}

fn compiled_mismatch_failure() -> Result<Error, Error> {
    Error::builder()
        .system()
        .kind(Kind::InvalidData)
        .message("Stored user identity does not match the request.")
        .classification(FindUserErrorDictionary::StoredIdentityMismatch)
        .try_build()
}

fn runtime_lookup_failure(dictionary: &FindUserRuntimeErrorDictionary) -> Result<Error, Error> {
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .classification(dictionary.lookup_failed())
        .try_build()
}

fn runtime_mismatch_failure(dictionary: &FindUserRuntimeErrorDictionary) -> Result<Error, Error> {
    Error::builder()
        .system()
        .kind(Kind::InvalidData)
        .message("Stored user identity does not match the request.")
        .classification(dictionary.stored_identity_mismatch())
        .try_build()
}

fn isolated_definition() -> Result<Classification, Error> {
    Ok(Classification::new(
        OriginNamespace::try_new("user-application", Origin::Gateway("find-user-gw"))?,
        OriginCode::try_new("lookup_failed")?,
    ))
}

fn unclassified_failure() -> Error {
    Error::for_system(Kind::Unavailable, "User lookup is unavailable.")
}

fn unclassified_builder_failure() -> Result<Error, Error> {
    Error::builder()
        .system()
        .kind(Kind::Unavailable)
        .message("User lookup is unavailable.")
        .try_build()
}

fn pass_through(result: Result<(), Error>) -> Result<(), Error> {
    result
}

const LOOKUP_FAILED: Classification = Classification::new(
    OriginNamespace::try_new_static("user-application", Origin::Gateway("find-user-gw"))
        .expect("fixed Gateway namespace"),
    OriginCode::try_new_static("lookup_failed").expect("fixed code"),
);
const USER_LOOKUP_UNAVAILABLE: Classification = Classification::new(
    OriginNamespace::try_new_static("user-application", Origin::Usecase("find-user-uc"))
        .expect("fixed Usecase namespace"),
    OriginCode::try_new_static("user_lookup_unavailable").expect("fixed code"),
);

fn replace_matching_lookup_classification(source: &Error) -> Result<Error, Error> {
    if source.audience() != Audience::System
        || source.kind() != Kind::Unavailable
        || !source.has_classification(&LOOKUP_FAILED)
    {
        return Ok(source.clone());
    }
    source
        .without_classification()
        .try_with_attached_classification(USER_LOOKUP_UNAVAILABLE.clone())
}

fn main() -> Result<(), Error> {
    let dictionary = FindUserRuntimeErrorDictionary::try_new()?;
    let _compiled_lookup = compiled_lookup_failure()?;
    let _compiled_mismatch = compiled_mismatch_failure()?;
    let _runtime_lookup = runtime_lookup_failure(&dictionary)?;
    let _runtime_mismatch = runtime_mismatch_failure(&dictionary)?;
    let _ordinary = unclassified_builder_failure()?;
    let attached =
        unclassified_failure().try_with_attached_classification(isolated_definition()?)?;
    let _translated = replace_matching_lookup_classification(&attached)?;
    let _cleared = attached.without_classification();
    let _preserved_failure = pass_through(Err(attached));
    Ok(())
}

#[cfg(test)]
#[path = "error_origin/tests.rs"]
mod tests;
