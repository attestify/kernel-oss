//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T02, EC-T03, EC-T04
//! Role: implementation

use crate::error::{Error, Kind};
use std::{borrow::Cow, fmt};

#[cfg(test)]
mod tests;

const INVALID_CODE_MESSAGE: &str = "Error origin code is invalid.";

/// An immutable bounded code; runtime-owned and static-borrowed text have equal identity.
///
/// # Examples
///
/// ```
/// use kernel_oss::error::OriginCode;
/// let code = OriginCode::try_new("lookup_failed").expect("fixed code");
/// assert_eq!(code.as_str(), "lookup_failed");
/// ```
///
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T02, EC-T03, EC-T04
/// Role: implementation
pub struct OriginCode(Cow<'static, str>);

impl OriginCode {
    /// Validates `value` and owns its exact text without normalization.
    ///
    /// # Arguments
    ///
    /// * `value` - A code of 1–64 ASCII bytes matching `[a-z][a-z0-9_]*`; its meaning belongs to the namespace owner.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - the code is empty;
    /// - the code exceeds 64 bytes;
    /// - the code does not begin with a lowercase ASCII letter;
    /// - a later byte is not a lowercase ASCII letter, digit or underscore.
    ///
    /// Every rejection is unclassified System/InvalidInput with exactly
    /// `Error origin code is invalid.`; no supplied input is echoed.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::OriginCode;
    /// let value = OriginCode::try_new("operation_failed")
    ///     .expect("the fixed code is valid");
    /// assert_eq!(value.as_str(), "operation_failed");
    /// ```
    pub fn try_new(value: impl AsRef<str>) -> Result<Self, Error> {
        let value = value.as_ref();
        if !code_is_valid(value) {
            return Err(Error::for_system(Kind::InvalidInput, INVALID_CODE_MESSAGE));
        }
        Ok(Self(Cow::Owned(value.to_owned())))
    }

    /// Borrows valid static `value`, or returns None for exactly the runtime rejection cases.
    ///
    /// # Arguments
    ///
    /// * `value` - A static string satisfying 1–64 ASCII bytes matching `[a-z][a-z0-9_]*`. Runtime-owned temporary borrows cannot be supplied.
    ///
    /// This const function allocates nothing and does not panic. Use a completed
    /// typed const/static initializer when compile-time establishment is required.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernel_oss::error::OriginCode;
    /// const FIXED: OriginCode = OriginCode::try_new_static("operation_failed")
    ///     .expect("the fixed code must be valid");
    /// assert_eq!(FIXED.as_str(), "operation_failed");
    /// assert!(OriginCode::try_new_static("").is_none());
    /// ```
    pub const fn try_new_static(value: &'static str) -> Option<Self> {
        if code_is_valid(value) {
            Some(Self(Cow::Borrowed(value)))
        } else {
            None
        }
    }

    /// Borrows the exact validated code text.
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl Clone for OriginCode {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl fmt::Debug for OriginCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("OriginCode").field(&self.as_str()).finish()
    }
}

impl PartialEq for OriginCode {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for OriginCode {}

const fn code_is_valid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 || !lowercase(bytes[0]) {
        return false;
    }
    let mut index = 1;
    while index < bytes.len() {
        let byte = bytes[index];
        if !lowercase(byte) && !digit(byte) && byte != b'_' {
            return false;
        }
        index += 1;
    }
    true
}

const fn lowercase(byte: u8) -> bool {
    byte >= b'a' && byte <= b'z'
}
const fn digit(byte: u8) -> bool {
    byte >= b'0' && byte <= b'9'
}

impl crate::values::Value for OriginCode {
    type ValueType = str;
    fn value(&self) -> &str {
        self.as_str()
    }
}
impl fmt::Display for OriginCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
