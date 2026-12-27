use babel_plugin_spec::{CapabilityDecl, CapabilityKind, PermissionRequirement};
use serde::{Deserialize, Serialize};

/// Lightweight descriptor used by the registry for discovery.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityDescriptor {
    pub name: String,
    pub version: String,
    pub kind: CapabilityKind,
    pub plugin_id: String,
    pub description: Option<String>,
    pub required_permissions: Vec<PermissionRequirement>,
    pub input_schema: Option<serde_json::Value>,
    pub output_schema: Option<serde_json::Value>,
}

impl CapabilityDescriptor {
    pub fn from_decl(plugin_id: &str, decl: &CapabilityDecl) -> Self {
        Self {
            name: decl.name.clone(),
            version: decl.version.clone(),
            kind: decl.kind.clone(),
            plugin_id: plugin_id.to_string(),
            description: decl.description.clone(),
            required_permissions: decl.required_permissions.clone(),
            input_schema: decl.input_schema.clone(),
            output_schema: decl.output_schema.clone(),
        }
    }
}
