//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: implementation

mod audience;
mod classification;
mod kind;
mod origin_code;
mod origin_namespace;

pub use audience::Audience;
pub use classification::Classification;
pub use kind::Kind;
pub use origin_code::OriginCode;
pub use origin_namespace::OriginNamespace;

mod origin;
pub use origin::Origin;
