use thiserror::Error;

pub type RegistryResult<T> = Result<T, RegistryError>;

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("plugin already registered: {0}")]
    AlreadyRegistered(String),

    #[error("plugin not found: {0}")]
    NotFound(String),

    #[error("capability not found: {0}")]
    CapabilityNotFound(String),

    #[error("manifest error: {0}")]
    Manifest(#[from] babel_plugin_spec::SpecError),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("discovery error: {0}")]
    Discovery(String),

    #[error("dependency unresolved: {0}")]
    UnresolvedDependency(String),
}
