//! Default-deny permission engine.
//!
//! No capability may execute until explicitly authorized.
//! Policies are evaluated against caller identity, requested permissions,
//! and optional contextual constraints.

mod engine;
mod error;
mod policy;

pub use engine::{AuthorizationDecision, PermissionEngine};
pub use error::{PermissionError, PermissionResult};
pub use policy::{PermissionGrant, PermissionPolicy, PolicyRule, Principal};
