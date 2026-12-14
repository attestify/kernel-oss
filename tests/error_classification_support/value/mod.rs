//! Test-only ordinary definition witness; declaration/re-export only.
//!
//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: implementation
//! Passive declaration/re-export support; consuming behavior is verified at its actual children and consumer roots.
mod retrieval_probe;
pub(crate) use retrieval_probe::RetrievalProbe;

#[cfg(test)]
mod failing_writer;
#[cfg(test)]
mod into_string_probe;
#[cfg(test)]
pub(crate) use failing_writer::FailingWriter;
#[cfg(test)]
pub(crate) use into_string_probe::IntoStringProbe;
