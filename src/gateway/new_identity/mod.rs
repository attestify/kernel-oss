//! No-input New Identity capability and its finalized, non-nil Response.
//!
//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: software-seam
//! Verification targets: NI-T07, NI-T08, NI-T09, NI-T10, NI-T11, NI-T12, NI-T13, NI-T14, NI-T15
//! Layout: NI-F01
//!
//! These exports establish the contract surface. Response construction supplies
//! the invariant; concrete generation and downstream delivery are separate.

mod response;
mod seam;

pub use response::{NewIdentityResponse, NewIdentityResponseBuilder};
pub use seam::{AsyncNewIdentityGW, NewIdentityGW};

#[cfg(test)]
mod tests;
