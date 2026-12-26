//! Plugin registry and discovery.
//!
//! Discovers plugins from filesystem manifests, validates them, and indexes
//! capabilities for dynamic composition by agents and workflows.

mod discovery;
mod error;
mod index;
mod registry;

pub use discovery::{discover_manifests, DiscoveryOptions};
pub use error::{RegistryError, RegistryResult};
pub use index::CapabilityIndex;
pub use registry::{PluginRecord, PluginRegistry, RegistrySnapshot};
