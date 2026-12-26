use std::collections::HashMap;

use babel_capability::CapabilityDescriptor;
use babel_plugin_spec::BabelPluginManifest;
use semver::{Version, VersionReq};

use crate::error::{RegistryError, RegistryResult};

/// Indexes capabilities by name for fast discovery and version resolution.
#[derive(Debug, Default, Clone)]
pub struct CapabilityIndex {
    /// name -> list of descriptors (multiple versions / plugins possible)
    by_name: HashMap<String, Vec<CapabilityDescriptor>>,
}

impl CapabilityIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_from_manifest(&mut self, manifest: &BabelPluginManifest) {
        let plugin_id = manifest.plugin_id().as_str();
        for decl in &manifest.provides {
            let desc = CapabilityDescriptor::from_decl(plugin_id, decl);
            self.by_name
                .entry(desc.name.clone())
                .or_default()
                .push(desc);
        }
    }

    pub fn remove_plugin(&mut self, plugin_id: &str) {
        for list in self.by_name.values_mut() {
            list.retain(|d| d.plugin_id != plugin_id);
        }
        self.by_name.retain(|_, v| !v.is_empty());
    }

    pub fn list_all(&self) -> Vec<&CapabilityDescriptor> {
        self.by_name.values().flatten().collect()
    }

    pub fn list_by_name(&self, name: &str) -> Vec<&CapabilityDescriptor> {
        self.by_name
            .get(name)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Resolve a capability by name and version requirement.
    pub fn resolve(&self, name: &str, version_req: &str) -> RegistryResult<CapabilityDescriptor> {
        let req = VersionReq::parse(version_req).map_err(|e| {
            RegistryError::Discovery(format!("invalid version req '{}': {}", version_req, e))
        })?;
        let candidates = self.list_by_name(name);
        if candidates.is_empty() {
            return Err(RegistryError::CapabilityNotFound(name.into()));
        }
        let mut matching: Vec<&CapabilityDescriptor> = candidates
            .into_iter()
            .filter(|c| {
                Version::parse(&c.version)
                    .map(|v| req.matches(&v))
                    .unwrap_or(false)
            })
            .collect();
        if matching.is_empty() {
            return Err(RegistryError::CapabilityNotFound(format!(
                "{} (no version matching {})",
                name, version_req
            )));
        }
        // Prefer highest version
        matching.sort_by(|a, b| {
            let va = Version::parse(&a.version).ok();
            let vb = Version::parse(&b.version).ok();
            vb.cmp(&va)
        });
        Ok(matching[0].clone())
    }

    pub fn names(&self) -> Vec<&str> {
        self.by_name.keys().map(|s| s.as_str()).collect()
    }
}
