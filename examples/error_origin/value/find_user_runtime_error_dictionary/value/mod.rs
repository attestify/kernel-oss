//! Private runtime dictionary support; declaration/re-export only.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: implementation
//! Passive declaration/re-export support; consuming behavior is verified at its actual children and consumer roots.
mod find_user_prepared_error_definition;
pub(crate) use find_user_prepared_error_definition::FindUserPreparedErrorDefinition;
