//! Shared teaching dictionaries; no initialization or SDK exports.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: implementation
//! Passive declaration/re-export support; consuming behavior is verified at its actual children and consumer roots.
mod find_user_error_dictionary;
mod find_user_runtime_error_dictionary;

pub(crate) use find_user_error_dictionary::FindUserErrorDictionary;
pub(crate) use find_user_runtime_error_dictionary::FindUserRuntimeErrorDictionary;
