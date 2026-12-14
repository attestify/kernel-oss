//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T05
//! Role: implementation

#[cfg(test)]
mod tests;

/// Bounded occurrence meaning; independent of Audience, Classification and transport policy.
pub enum Kind {
    /// A submitted operation parameter or construction candidate violates its declared input constraints. Audience can be User or System.
    /// Excludes: Bad stored or upstream data when the operation parameters are valid; unmet business state; quota use.
    /// For example, a submitted identifier violates its declared syntax.
    InvalidInput,
    /// A required target is absent and the actual operation contract treats that absence as failure.
    /// Excludes: An optional absent value, empty successful listing, hidden existence in a public response, or generic dependency outage.
    /// For example, a required record lookup confirms that the record is absent.
    NotFound,
    /// A create-only operation requires a new distinct resource but its identity/name is already occupied.
    /// Excludes: A successful idempotent replay; stale expected revision; every native uniqueness violation without knowing the operation.
    /// For example, a create-only operation finds its chosen identity already occupied.
    AlreadyExists,
    /// Required identity proof is absent, invalid or expired for this operation.
    /// Excludes: An established identity lacks permission; an authenticated quota is exhausted; any authentication component failure.
    /// For example, required identity proof has expired before admission.
    Unauthenticated,
    /// The relevant authorization policy denies the requested action to an established subject.
    /// Excludes: Missing/invalid identity proof, capacity limits, all operating-system access errors, or safe public concealment alone.
    /// For example, an authenticated subject lacks the required permission.
    PermissionDenied,
    /// The operation cannot complete because a competing update/transaction or expected revision conflicts with its required state.
    /// Excludes: Create-only duplicate identity; unrelated business prerequisite; generic native database error.
    /// For example, the expected revision differs after a competing committed update.
    Conflict,
    /// An otherwise valid supported action cannot proceed until a declared business/resource/lifecycle prerequisite is satisfied.
    /// Excludes: Invalid parameters; a more specific absence, duplicate, permission, competing update, capacity, deadline or support condition.
    /// For example, a supported operation requires a resource that is not initialized.
    FailedPrecondition,
    /// A declared quota, allocation or bounded capacity required for this operation is exhausted.
    /// Excludes: A static input-length limit; denied permission; shutdown admission; every allocation failure.
    /// For example, an applicable operation quota is exhausted.
    ResourceExhausted,
    /// A capability required for the operation is currently unable to serve or be reached, under its actual failure contract.
    /// Excludes: Every Gateway failure; an expired deadline; invalid configuration; a known quota cause; permitted permanent lack of support.
    /// For example, a correctly configured required dependency cannot currently serve.
    Unavailable,
    /// An explicitly owned time limit for the operation/observation has expired and its contract selects failure.
    /// Excludes: Explicit cancellation without expiry; merely slow work; an unavailable dependency before expiry; a successful finite observation.
    /// For example, the operation's explicitly owned deadline has expired.
    TimedOut,
    /// An explicit cancellation signal is the selected terminal failure under the applicable operation contract.
    /// Excludes: A deadline alone; any Interrupted native call; late cancellation after success; a normal cancelled response variant.
    /// For example, the operation contract selects an explicit cancellation as terminal failure.
    Cancelled,
    /// A valid operation encounters stored or supplied dependency data that violates the required data/representation contract.
    /// Excludes: A request payload that violates its own input contract; undocumented prose; unsupported but valid format; automatic proof of a local bug.
    /// For example, a valid read obtains malformed stored representation.
    InvalidData,
    /// An otherwise valid requested capability is outside the explicitly selected implementation/profile support, and the governing contract permits that outcome.
    /// Excludes: Invalid vocabulary; temporary unavailability; bypassing an obligation to implement a promised capability; an unimplemented TODO.
    /// For example, a valid requested feature is outside an explicitly permitted support profile.
    Unsupported,
    /// There is evidence that the implementation violated an actual invariant or guarantee, and the contract permits returning that recoverable failure.
    /// Excludes: Correct input rejection, an expected business rejection, arbitrary external failure, or a catch-all for missing engineering analysis.
    /// For example, a permitted recoverable failure reports a proven violated finalized-state guarantee.
    Internal,
    /// A real failure reaches an approved opaque/unrecognized structured-error fallback and the available facts do not establish a more specific meaning.
    /// Excludes: Known structured failures; unperformed analysis; a missing mapping for a documented case; silently replacing a newly added enum variant.
    /// For example, a declared opaque provider failure supplies no more-specific established cause.
    Unknown,
}
impl Clone for Kind {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for Kind {}
impl std::fmt::Debug for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "InvalidInput",
            Self::NotFound => "NotFound",
            Self::AlreadyExists => "AlreadyExists",
            Self::Unauthenticated => "Unauthenticated",
            Self::PermissionDenied => "PermissionDenied",
            Self::Conflict => "Conflict",
            Self::FailedPrecondition => "FailedPrecondition",
            Self::ResourceExhausted => "ResourceExhausted",
            Self::Unavailable => "Unavailable",
            Self::TimedOut => "TimedOut",
            Self::Cancelled => "Cancelled",
            Self::InvalidData => "InvalidData",
            Self::Unsupported => "Unsupported",
            Self::Internal => "Internal",
            Self::Unknown => "Unknown",
        })
    }
}
impl PartialEq for Kind {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}
impl Eq for Kind {}
impl std::hash::Hash for Kind {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&std::mem::discriminant(self), state);
    }
}
