//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T01, EC-T03, EC-T04
//! Role: implementation

use crate::error::{Error, Kind, Origin};
use std::fmt;

#[cfg(test)]
mod tests;

/// A complete immutable ASCII namespace, validated before exposure.
///
/// ```
/// use kernel_oss::error::{Origin, OriginNamespace};
/// const FIXED: OriginNamespace = OriginNamespace::try_new_static(
///     "example", Origin::Kernel("error"),
/// ).expect("fixed namespace must be valid");
/// assert_eq!(FIXED.as_str(), "arn:error:example:kernel:error");
/// ```
pub struct OriginNamespace {
    bytes: [u8; 128],
    len: usize,
}

impl OriginNamespace {
    /// Consumes scope and contract once and validates their exact slug text.
    ///
    /// # Arguments
    /// * `scope` - The explicitly assigned fixed product/library slug, converted once.
    /// * `origin` - Closed role plus its contract slug, converted once without extra input traits.
    ///
    /// # Errors
    /// Returns an error if:
    /// - `scope` is empty.
    /// - Nonempty `scope` does not match the ASCII slug grammar
    ///   `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`.
    /// - The `origin` contract is empty.
    /// - The nonempty `origin` contract does not match that ASCII slug grammar.
    /// - The assembled complete namespace exceeds 128 ASCII bytes.
    ///
    /// Every rejection is unclassified System/InvalidInput with exactly
    /// `Error origin namespace is invalid.`. The slug grammar rejects uppercase,
    /// non-ASCII text and colons, including colon-delimited realization suffixes.
    /// No independent slug-length cap, normalization, inferred scope or raw ARN
    /// input is supplied.
    ///
    /// # Examples
    /// ```
    /// use kernel_oss::error::{Error, Kind, Origin, OriginNamespace};
    /// let value = OriginNamespace::try_new("example", Origin::Kernel("error"))
    ///     .expect("assigned fixed namespace");
    /// assert_eq!(value.as_str(), "arn:error:example:kernel:error");
    /// assert_eq!(OriginNamespace::try_new("bad:scope", Origin::Kernel("error")),
    ///     Err(Error::for_system(Kind::InvalidInput, "Error origin namespace is invalid.")));
    /// ```
    pub fn try_new<S: Into<String>, T: Into<String>>(
        scope: S,
        origin: Origin<T>,
    ) -> Result<Self, Error> {
        Self::try_from_parts(scope.into(), origin.into_parts())
    }

    /// Assembles a complete namespace during const evaluation, or returns None.
    ///
    /// # Arguments
    /// * `scope` - The assigned fixed static product/library slug.
    /// * `origin` - Closed role with a static contract slug.
    ///
    /// Uses exactly the runtime slug and whole-length rules, without allocation,
    /// I/O or panic. A completed const/static initializer establishes fixed input;
    /// calling this function at runtime does not establish a compiled definition.
    ///
    /// # Examples
    /// ```
    /// use kernel_oss::error::{Origin, OriginNamespace};
    /// const FIXED: OriginNamespace = OriginNamespace::try_new_static(
    ///     "example", Origin::Kernel("error"),
    /// ).expect("fixed namespace must be valid");
    /// assert_eq!(FIXED.as_str(), "arn:error:example:kernel:error");
    /// assert!(OriginNamespace::try_new_static("", Origin::Kernel("error")).is_none());
    /// ```
    pub const fn try_new_static(scope: &'static str, origin: Origin<&'static str>) -> Option<Self> {
        let (role, contract) = origin.parts();
        Self::assemble(scope, role, contract)
    }

    /// Borrows the complete canonical namespace without revalidation.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len])
            .expect("namespace assembly retains validated ASCII only")
    }

    /// Internal builder path; only closed Origin collection supplies the role.
    pub(in crate::error) fn try_from_parts(
        scope: String,
        origin: (&'static str, String),
    ) -> Result<Self, Error> {
        Self::assemble(&scope, origin.0, &origin.1).ok_or_else(|| {
            Error::for_system(Kind::InvalidInput, "Error origin namespace is invalid.")
        })
    }

    /// Validates individual fields before joining; never parses a raw ARN.
    const fn assemble(scope: &str, role: &str, contract: &str) -> Option<Self> {
        if !slug_is_valid(scope)
            || !slug_is_valid(contract)
            || scope.len() > 128
            || contract.len() > 128
        {
            return None;
        }
        let len = 10 + scope.len() + 1 + role.len() + 1 + contract.len();
        if len > 128 {
            return None;
        }
        let segments = ["arn:error:", scope, ":", role, ":", contract];
        let mut bytes = [0; 128];
        let mut position = 0;
        let mut segment = 0;
        while segment < segments.len() {
            let input = segments[segment].as_bytes();
            let mut index = 0;
            while index < input.len() {
                bytes[position] = input[index];
                position += 1;
                index += 1;
            }
            segment += 1;
        }
        Some(Self { bytes, len })
    }
}

impl Clone for OriginNamespace {
    fn clone(&self) -> Self {
        Self {
            bytes: self.bytes,
            len: self.len,
        }
    }
}
impl fmt::Debug for OriginNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OriginNamespace")
            .field(&self.as_str())
            .finish()
    }
}
impl PartialEq for OriginNamespace {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}
impl Eq for OriginNamespace {}
impl crate::values::Value for OriginNamespace {
    type ValueType = str;
    fn value(&self) -> &str {
        self.as_str()
    }
}
impl fmt::Display for OriginNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

const fn slug_is_valid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes[0] < b'a' || bytes[0] > b'z' {
        return false;
    }
    let mut index = 1;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'-' {
            if bytes[index - 1] == b'-' || index + 1 == bytes.len() {
                return false;
            }
        } else if !(byte >= b'a' && byte <= b'z' || byte >= b'0' && byte <= b'9') {
            return false;
        }
        index += 1;
    }
    true
}
