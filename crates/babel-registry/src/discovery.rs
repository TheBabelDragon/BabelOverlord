use std::path::{Path, PathBuf};

use babel_plugin_spec::{validate_manifest, BabelPluginManifest};

use crate::error::{RegistryError, RegistryResult};

#[derive(Debug, Clone)]
pub struct DiscoveryOptions {
    /// Directories to scan recursively for `*.babel-plugin.yaml` / `*.babel-plugin.json`
    pub search_paths: Vec<PathBuf>,
    /// Fail on first invalid manifest (default: collect errors, skip invalid)
    pub strict: bool,
}

impl Default for DiscoveryOptions {
    fn default() -> Self {
        Self {
            search_paths: vec![PathBuf::from("manifests/plugins")],
            strict: false,
        }
    }
}

/// Discover and parse plugin manifests from the filesystem.
pub fn discover_manifests(opts: &DiscoveryOptions) -> RegistryResult<Vec<(PathBuf, BabelPluginManifest)>> {
    let mut found = Vec::new();
    let mut errors = Vec::new();

    for root in &opts.search_paths {
        if !root.exists() {
            continue;
        }
        collect_from_dir(root, &mut found, &mut errors, opts.strict)?;
    }

    if opts.strict && !errors.is_empty() {
        return Err(RegistryError::Discovery(errors.join("; ")));
    }

    for e in &errors {
        eprintln!("[babel-registry] discovery warning: {}", e);
    }

    Ok(found)
}

fn collect_from_dir(
    dir: &Path,
    found: &mut Vec<(PathBuf, BabelPluginManifest)>,
    errors: &mut Vec<String>,
    strict: bool,
) -> RegistryResult<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_from_dir(&path, found, errors, strict)?;
            continue;
        }
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if !(name.ends_with(".babel-plugin.yaml")
            || name.ends_with(".babel-plugin.yml")
            || name.ends_with(".babel-plugin.json"))
        {
            continue;
        }
        match load_manifest(&path) {
            Ok(m) => found.push((path, m)),
            Err(e) => {
                let msg = format!("{}: {}", path.display(), e);
                if strict {
                    return Err(RegistryError::Discovery(msg));
                }
                errors.push(msg);
            }
        }
    }
    Ok(())
}

fn load_manifest(path: &Path) -> RegistryResult<BabelPluginManifest> {
    let content = std::fs::read_to_string(path)?;
    let manifest = if path.extension().and_then(|e| e.to_str()) == Some("json") {
        BabelPluginManifest::from_json(&content)?
    } else {
        BabelPluginManifest::from_yaml(&content)?
    };
    validate_manifest(&manifest)?;
    Ok(manifest)
}
