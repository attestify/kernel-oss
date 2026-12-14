//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T05
//! Role: implementation

#[cfg(test)]
mod tests;

/// Specifies who should handle an [`crate::error::Error`].
pub enum Audience {
    /// Intended for end users.
    User,
    /// Intended for system or operational handling.
    System,
}

impl Clone for Audience {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for Audience {}
impl std::fmt::Debug for Audience {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::User => "User",
            Self::System => "System",
        })
    }
}
impl PartialEq for Audience {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}
impl Eq for Audience {}
impl std::hash::Hash for Audience {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&std::mem::discriminant(self), state);
    }
}
