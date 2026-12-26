use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use babel_plugin_spec::BabelPluginManifest;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;

use crate::discovery::{discover_manifests, DiscoveryOptions};
use crate::error::{RegistryError, RegistryResult};
use crate::index::CapabilityIndex;

/// Record of a registered plugin.
#[derive(Debug, Clone)]
pub struct PluginRecord {
    pub manifest: BabelPluginManifest,
    pub source_path: Option<String>,
    pub registered_at: DateTime<Utc>,
    pub enabled: bool,
}

/// Immutable snapshot for inspection / serialization.
#[derive(Debug, Clone)]
pub struct RegistrySnapshot {
    pub plugins: Vec<PluginRecord>,
    pub capability_count: usize,
}

/// Central plugin registry.
pub struct PluginRegistry {
    inner: RwLock<RegistryInner>,
}

struct RegistryInner {
    plugins: HashMap<String, PluginRecord>,
    index: CapabilityIndex,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            inner: RwLock::new(RegistryInner {
                plugins: HashMap::new(),
                index: CapabilityIndex::new(),
            }),
        }
    }

    pub fn register(&self, manifest: BabelPluginManifest, source: Option<String>) -> RegistryResult<()> {
        let id = manifest.plugin_id().as_str().to_string();
        let mut inner = self.inner.write();
        if inner.plugins.contains_key(&id) {
            return Err(RegistryError::AlreadyRegistered(id));
        }
        inner.index.insert_from_manifest(&manifest);
        inner.plugins.insert(
            id,
            PluginRecord {
                manifest,
                source_path: source,
                registered_at: Utc::now(),
                enabled: true,
            },
        );
        Ok(())
    }

    pub fn unregister(&self, plugin_id: &str) -> RegistryResult<()> {
        let mut inner = self.inner.write();
        if inner.plugins.remove(plugin_id).is_none() {
            return Err(RegistryError::NotFound(plugin_id.into()));
        }
        inner.index.remove_plugin(plugin_id);
        Ok(())
    }

    pub fn get(&self, plugin_id: &str) -> Option<PluginRecord> {
        self.inner.read().plugins.get(plugin_id).cloned()
    }

    pub fn list_plugins(&self) -> Vec<PluginRecord> {
        self.inner.read().plugins.values().cloned().collect()
    }

    pub fn capability_index(&self) -> CapabilityIndex {
        self.inner.read().index.clone()
    }

    pub fn resolve_capability(
        &self,
        name: &str,
        version_req: &str,
    ) -> RegistryResult<babel_capability::CapabilityDescriptor> {
        self.inner.read().index.resolve(name, version_req)
    }

    pub fn discover_and_register(&self, opts: &DiscoveryOptions) -> RegistryResult<usize> {
        let found = discover_manifests(opts)?;
        let mut count = 0;
        for (path, manifest) in found {
            let source = path.to_string_lossy().to_string();
            match self.register(manifest, Some(source)) {
                Ok(()) => count += 1,
                Err(RegistryError::AlreadyRegistered(_)) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(count)
    }

    pub fn discover_default(&self, base: &Path) -> RegistryResult<usize> {
        let opts = DiscoveryOptions {
            search_paths: vec![
                base.join("manifests/plugins"),
                base.join("manifests"),
            ],
            strict: false,
        };
        self.discover_and_register(&opts)
    }

    pub fn snapshot(&self) -> RegistrySnapshot {
        let inner = self.inner.read();
        RegistrySnapshot {
            plugins: inner.plugins.values().cloned().collect(),
            capability_count: inner.index.list_all().len(),
        }
    }

    pub fn plugin_count(&self) -> usize {
        self.inner.read().plugins.len()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
pub type SharedRegistry = Arc<PluginRegistry>;
