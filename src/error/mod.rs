//! Ordinary bounded Errors with optional one-pair Classification and occurrence building.
//!
//! Direct construction remains infallible and unclassified. The optional builder
//! collects owned inputs, then validates presence and classification form in a
//! deterministic order. Immutable attachment/clear preserve their borrowed source.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T05, EC-T06, EC-T07, EC-T09, EC-T10, EC-T11, EC-T12, EC-T13, EC-T15, EC-T17
//! Role: implementation
//!
//! # Supported root value imports
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T03
//! Role: test
//! Test size: SM
//! ```
//! use kernel_oss::error::{Origin, Classification, OriginNamespace, OriginCode};
//! let value = Classification::new(
//!     OriginNamespace::try_new("example", Origin::Kernel("error")).expect("fixed namespace"),
//!     OriginCode::try_new("failure").expect("fixed code"),
//! );
//! assert_eq!(value.code().as_str(), "failure");
//! ```
//!
//! # Removed provenance module import
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T15
//! Role: test
//! Test size: SM
//! ```compile_fail,E0432
//! use kernel_oss::error::provenance;
//! ```
//!
//! # Removed legacy namespace import
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T15
//! Role: test
//! Test size: SM
//! ```compile_fail,E0432
//! use kernel_oss::error::ErrorProvenanceNamespace;
//! ```
//!
//! # Removed legacy code import
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T15
//! Role: test
//! Test size: SM
//! ```compile_fail,E0432
//! use kernel_oss::error::ErrorProvenanceCode;
//! ```

mod error_definition;
mod value;

pub use error_definition::ErrorDefinition;
pub use value::{Audience, Classification, Kind, Origin, OriginCode, OriginNamespace};

#[cfg(test)]
mod tests;

const ATTACH_PRESENT_MESSAGE: &str =
    "Error classification cannot be attached because it is already present.";

/// An ordinary occurrence failure with optional bounded namespace/code meaning.
///
/// The public audience/kind/message fields retain their direct-constructor behavior.
/// Equality includes the complete optional Classification. No Hash, Copy, Default,
/// source chain, origin, schema version or historical derivation is supplied.
///
/// # Examples
///
/// ```
/// use kernel_oss::error::{Origin, Error, Kind};
/// let error = Error::for_system(Kind::Unavailable, "Lookup failed.");
/// assert_eq!(error.message(), "Lookup failed.");
/// assert!(error.classification().is_none());
/// ```
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T05, EC-T06, EC-T07
/// Role: implementation
pub struct Error {
    /// The audience responsible for handling this occurrence.
    pub audience: Audience,
    /// The coarse occurrence category.
    pub kind: Kind,
    /// The exact human-readable occurrence message; empty/whitespace is permitted.
    pub message: String,
    classification: Option<Box<Classification>>,
}

impl Error {
    /// Owns `message` with the supplied audience/kind and no Classification.
    ///
    /// # Arguments
    ///
    /// * `audience` - Audience responsible for handling this occurrence.
    /// * `kind` - Coarse category recorded on this occurrence.
    /// * `message` - Value converted into the owned message `String`. The resulting
    ///   text is retained without trimming or validation, including empty or
    ///   whitespace-only text.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Audience, Error, Kind};
    /// let error = Error::new(Audience::User, Kind::InvalidInput, "");
    /// assert_eq!(error.audience(), Audience::User);
    /// assert!(error.classification().is_none());
    /// ```
    pub fn new(audience: Audience, kind: Kind, message: impl Into<String>) -> Self {
        Self {
            audience,
            kind,
            message: message.into(),
            classification: None,
        }
    }

    /// Owns `message` as an unclassified user occurrence with the supplied kind.
    ///
    /// # Arguments
    ///
    /// * `kind` - Coarse category recorded on this occurrence.
    /// * `message` - Value converted into the owned message `String`. The resulting
    ///   text is retained without trimming or validation, including empty or
    ///   whitespace-only text.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Error, Kind};
    /// assert!(Error::for_user(Kind::NotFound, "Missing.").is_user());
    /// ```
    pub fn for_user(kind: Kind, message: impl Into<String>) -> Self {
        Self::new(Audience::User, kind, message)
    }

    /// Owns `message` as an unclassified system occurrence with the supplied kind.
    ///
    /// # Arguments
    ///
    /// * `kind` - Coarse category recorded on this occurrence.
    /// * `message` - Value converted into the owned message `String`. The resulting
    ///   text is retained without trimming or validation, including empty or
    ///   whitespace-only text.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Error, Kind};
    /// assert!(Error::for_system(Kind::Unavailable, "Unavailable.").is_system());
    /// ```
    pub fn for_system(kind: Kind, message: impl Into<String>) -> Self {
        Self::new(Audience::System, kind, message)
    }

    /// Starts an empty builder; all three occurrence fields must be supplied.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Error, Kind};
    /// let error = Error::builder().system().kind(Kind::Unavailable)
    ///     .message("Unavailable.").try_build().expect("all occurrence fields are present");
    /// assert!(error.classification().is_none());
    /// ```
    pub fn builder() -> ErrorBuilder {
        ErrorBuilder::default()
    }

    /// Returns the occurrence audience.
    pub fn audience(&self) -> Audience {
        self.audience
    }
    /// Returns the coarse occurrence category.
    pub fn kind(&self) -> Kind {
        self.kind
    }
    /// Borrows the exact human-readable message.
    pub fn message(&self) -> &str {
        &self.message
    }
    /// Returns whether the occurrence audience is User.
    pub fn is_user(&self) -> bool {
        self.audience == Audience::User
    }
    /// Returns whether the occurrence audience is System.
    pub fn is_system(&self) -> bool {
        self.audience == Audience::System
    }
    /// Borrows the optional complete semantic identity.
    pub fn classification(&self) -> Option<&Classification> {
        self.classification.as_deref()
    }
    /// Compares `expected` with the complete pair, returning false when absent.
    ///
    /// # Arguments
    ///
    /// * `expected` - The complete namespace/code pair to compare without modifying either value.
    pub fn has_classification(&self, expected: &Classification) -> bool {
        self.classification.as_deref() == Some(expected)
    }

    /// Returns a separate Error with `classification` attached; preserves this source.
    ///
    /// # Arguments
    ///
    /// * `classification` - An already valid pair transferred into the reconstructed Error.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - this Error already has a Classification, even if the supplied pair is equal.
    ///
    /// The rejection is unclassified System/FailedPrecondition with exactly
    /// `Error classification cannot be attached because it is already present.`.
    /// The original Error remains unchanged on success and failure.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Classification, Error, OriginCode, OriginNamespace, Kind};
    /// let original = Error::for_system(Kind::Unavailable, "Lookup failed.");
    /// let pair = Classification::new(
    ///     OriginNamespace::try_new("example", Origin::Kernel("error")).expect("fixed namespace"),
    ///     OriginCode::try_new("lookup_failed").expect("fixed code"),
    /// );
    /// let attached = original.try_with_attached_classification(pair.clone()).expect("source is unclassified");
    /// assert!(original.classification().is_none());
    /// assert_eq!(attached.classification(), Some(&pair));
    /// ```
    pub fn try_with_attached_classification(
        &self,
        classification: Classification,
    ) -> Result<Self, Error> {
        if self.classification.is_some() {
            return Err(Self::for_system(
                Kind::FailedPrecondition,
                ATTACH_PRESENT_MESSAGE,
            ));
        }
        Ok(Self {
            audience: self.audience,
            kind: self.kind,
            message: self.message.clone(),
            classification: Some(Box::new(classification)),
        })
    }

    /// Reconstructs an unclassified Error, preserving outer fields and this source.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Error, Kind};
    /// let original = Error::for_system(Kind::Unavailable, "Lookup failed.");
    /// let cleared = original.without_classification();
    /// assert_eq!(cleared, original);
    /// assert!(cleared.classification().is_none());
    /// ```
    pub fn without_classification(&self) -> Self {
        Self::new(self.audience, self.kind, self.message.clone())
    }
}

impl Clone for Error {
    fn clone(&self) -> Self {
        Self {
            audience: self.audience,
            kind: self.kind,
            message: self.message.clone(),
            classification: self.classification.clone(),
        }
    }
}

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Error")
            .field("audience", &self.audience)
            .field("kind", &self.kind)
            .field("message", &self.message)
            .field("classification", &self.classification)
            .finish()
    }
}

impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        self.audience == other.audience
            && self.kind == other.kind
            && self.message == other.message
            && self.classification == other.classification
    }
}

impl Eq for Error {}

impl std::fmt::Display for Error {
    /// Displays only the exact human-readable message.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// Pending owned inputs for an optional Error occurrence; never a default Error.
///
/// Each setter replaces only its own slot. The definition input is retrieved once
/// during collection and is not retained. Fallback scope/Origin and code are validated during try_build; explicit namespaces are already validated.
/// Clones own their pending state and finalize independently.
///
/// # Examples
///
/// ```
/// use kernel_oss::error::{Origin, Error, Kind};
/// let built = Error::builder().system().kind(Kind::Unavailable)
///     .message("Lookup failed.").try_build().expect("complete occurrence");
/// assert_eq!(built, Error::for_system(Kind::Unavailable, "Lookup failed."));
/// ```
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T09, EC-T10, EC-T11, EC-T12, EC-T13
/// Role: implementation
pub struct ErrorBuilder {
    audience: Option<Audience>,
    kind: Option<Kind>,
    message: Option<String>,
    scope: Option<String>,
    origin: Option<(&'static str, String)>,
    namespace: Option<OriginNamespace>,
    code: Option<String>,
    classification: Option<Classification>,
}

impl ErrorBuilder {
    /// Selects System in the shared audience slot; the last audience selector wins.
    pub fn system(self) -> Self {
        self.audience(Audience::System)
    }
    /// Selects User in the shared audience slot; the last audience selector wins.
    pub fn user(self) -> Self {
        self.audience(Audience::User)
    }
    /// Replaces only the audience slot with `audience`.
    ///
    /// # Arguments
    ///
    /// * `audience` - The next audience; replaces the shared audience slot selected by system/user too.
    pub fn audience(mut self, audience: Audience) -> Self {
        self.audience = Some(audience);
        self
    }
    /// Replaces only the occurrence kind slot with `kind`.
    ///
    /// # Arguments
    ///
    /// * `kind` - The next occurrence category; replaces only the kind slot.
    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = Some(kind);
        self
    }
    /// Converts and owns `message` now; an empty supplied message is present.
    ///
    /// # Arguments
    ///
    /// * `message` - Text converted to owned String now; empty/whitespace remains present and valid.
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
    /// Converts and owns the fixed scope now; validation waits until try_build.
    ///
    /// # Arguments
    /// * `scope` - Assigned fixed product/library slug. Replaces only the scope slot.
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }
    /// Converts the selected contract exactly once; keeps no caller borrow.
    ///
    /// # Arguments
    /// * `origin` - Closed role and contract input. Replaces only the origin slot.
    pub fn origin<T: Into<String>>(mut self, origin: Origin<T>) -> Self {
        self.origin = Some(origin.into_parts());
        self
    }
    /// Moves a validated namespace. It overrides unused fallback scope/Origin.
    ///
    /// This setter replaces only its own slot and never clears fallback inputs.
    ///
    /// # Arguments
    /// * `namespace` - Already validated complete namespace, moved into its own slot.
    pub fn namespace(mut self, namespace: OriginNamespace) -> Self {
        self.namespace = Some(namespace);
        self
    }
    /// Converts and owns raw `code` now; validation waits until try_build.
    ///
    /// # Arguments
    ///
    /// * `code` - Raw text converted to owned String now; finalization performs code validation and requires namespace.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }
    /// Retrieves `definition.error()` exactly once now and stores only its owned result.
    ///
    /// This input requires no Clone/Debug/Default/Send/Sync bound or retained lifetime.
    /// Existing raw slots remain set, so mixing forms is rejected at finalization.
    ///
    /// # Arguments
    ///
    /// * `definition` - An owned or borrowed prepared definition, retrieved once now; only its returned owned pair is retained.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Classification, Error, OriginCode, OriginNamespace, Kind};
    /// let pair = Classification::new(
    ///     OriginNamespace::try_new("example", Origin::Kernel("error")).expect("fixed namespace"),
    ///     OriginCode::try_new("lookup_failed").expect("fixed code"),
    /// );
    /// let error = Error::builder().system().kind(Kind::Unavailable).message("Lookup failed.")
    ///     .classification(&pair).try_build().expect("complete prepared occurrence");
    /// assert_eq!(error.classification(), Some(&pair));
    /// ```
    pub fn classification(mut self, definition: impl ErrorDefinition) -> Self {
        self.classification = Some(definition.error());
        self
    }

    /// Consumes pending inputs and constructs an ordinary Error after validation.
    ///
    /// Audience, kind and message presence are required. Supplied empty/whitespace
    /// messages are valid and preserved. Classification is optional: use no inputs,
    /// a validated namespace plus code or complete scope/Origin/code fallback, or one collected prepared definition.
    ///
    /// # Errors
    ///
    /// Checks below are listed in failure-precedence order.
    ///
    /// Returns an error if:
    /// - audience is absent: `Error audience is required.`;
    /// - kind is absent: `Error kind is required.`;
    /// - message is absent: `Error message is required.`;
    /// - a prepared definition and any scope/origin/namespace/code field are both present:
    ///   `Error classification must use either a Classification or namespace and code, not both.`;
    /// - a classification input lacks code or a complete namespace source: `Error classification requires both namespace and code.`;
    /// - the used fallback namespace violates [`OriginNamespace::try_new`]:
    ///   `Error origin namespace is invalid.`;
    /// - the code violates [`OriginCode::try_new`]:
    ///   `Error origin code is invalid.`.
    ///
    /// Every failure is unclassified System/InvalidInput, echoes no supplied input,
    /// and is constructed directly without recursively invoking this builder.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::{Origin, Audience, Error, Kind};
    /// let built = Error::builder().user().kind(Kind::InvalidInput).message("")
    ///     .try_build().expect("all required fields are supplied");
    /// assert_eq!(built, Error::for_user(Kind::InvalidInput, ""));
    /// let missing = Error::builder().try_build();
    /// assert_eq!(missing, Err(Error::for_system(Kind::InvalidInput, "Error audience is required.")));
    /// ```
    pub fn try_build(mut self) -> Result<Error, Error> {
        let audience = self.validate_audience()?;
        let kind = self.validate_kind()?;
        let message = self.validate_message()?;
        let classification = self.validate_classification()?;
        Ok(Error {
            audience,
            kind,
            message,
            classification: classification.map(Box::new),
        })
    }

    /// Extracts the required audience without applying an implicit default.
    fn validate_audience(&mut self) -> Result<Audience, Error> {
        self.audience
            .take()
            .ok_or_else(|| Error::for_system(Kind::InvalidInput, "Error audience is required."))
    }

    /// Extracts the required kind without applying an implicit default.
    fn validate_kind(&mut self) -> Result<Kind, Error> {
        self.kind
            .take()
            .ok_or_else(|| Error::for_system(Kind::InvalidInput, "Error kind is required."))
    }

    /// Extracts a supplied message, preserving empty and whitespace text verbatim.
    fn validate_message(&mut self) -> Result<String, Error> {
        self.message
            .take()
            .ok_or_else(|| Error::for_system(Kind::InvalidInput, "Error message is required."))
    }

    /// Validates the one optional classification form without retrieving prepared input again.
    fn validate_classification(&mut self) -> Result<Option<Classification>, Error> {
        let has_parts = self.scope.is_some()
            || self.origin.is_some()
            || self.namespace.is_some()
            || self.code.is_some();
        if self.classification.is_some() && has_parts {
            return Err(Error::for_system(
                Kind::InvalidInput,
                "Error classification must use either a Classification or namespace and code, not both.",
            ));
        }
        if !has_parts {
            return Ok(self.classification.take());
        }
        if self.code.is_none()
            || (self.namespace.is_none() && (self.scope.is_none() || self.origin.is_none()))
        {
            return Err(Error::for_system(
                Kind::InvalidInput,
                "Error classification requires both namespace and code.",
            ));
        }
        let namespace = match self.namespace.take() {
            Some(namespace) => namespace,
            None => OriginNamespace::try_from_parts(
                self.scope.take().expect("complete fallback scope"),
                self.origin.take().expect("complete fallback origin"),
            )?,
        };
        let code = OriginCode::try_new(self.code.take().expect("complete classification code"))?;
        Ok(Some(Classification::new(namespace, code)))
    }
}

#[allow(
    clippy::derivable_impls,
    reason = "The public contract requires an explicit manual empty Default without derive macros."
)]
impl Default for ErrorBuilder {
    fn default() -> Self {
        Self {
            audience: None,
            kind: None,
            message: None,
            scope: None,
            origin: None,
            namespace: None,
            code: None,
            classification: None,
        }
    }
}

impl Clone for ErrorBuilder {
    fn clone(&self) -> Self {
        Self {
            audience: self.audience,
            kind: self.kind,
            message: self.message.clone(),
            scope: self.scope.clone(),
            origin: self.origin.clone(),
            namespace: self.namespace.clone(),
            code: self.code.clone(),
            classification: self.classification.clone(),
        }
    }
}

impl std::fmt::Debug for ErrorBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ErrorBuilder")
            .field("audience", &self.audience)
            .field("kind", &self.kind)
            .field("message", &self.message)
            .field("scope", &self.scope)
            .field("origin", &self.origin)
            .field("namespace", &self.namespace)
            .field("code", &self.code)
            .field("classification", &self.classification)
            .finish()
    }
}
