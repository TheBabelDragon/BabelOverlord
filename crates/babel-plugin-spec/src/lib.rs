//! Versioned BabelPlugin specification for BabelOverlord.
//!
//! Defines the machine-readable plugin manifest format, capability declarations,
//! dependency constraints, and schema validation used across the BabelStack ecosystem.

mod error;
mod manifest;
mod schema;
mod version;

pub use error::{SpecError, SpecResult};
pub use manifest::{
    BabelPluginManifest, CapabilityDecl, CapabilityKind, DependencyConstraint, ExecutionBackend,
    InputSchema, OutputSchema, PluginId, PluginMetadata, PermissionRequirement, ResourceLimits,
};
pub use schema::{validate_manifest, ManifestSchema};
pub use version::{SPEC_VERSION, SpecVersion};

/// Current specification version string.
pub const CURRENT_SPEC: &str = "0.1.0";
