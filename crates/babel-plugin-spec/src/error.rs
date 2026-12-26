use thiserror::Error;

pub type SpecResult<T> = Result<T, SpecError>;

#[derive(Debug, Error)]
pub enum SpecError {
    #[error("invalid plugin id: {0}")]
    InvalidPluginId(String),

    #[error("invalid semantic version: {0}")]
    InvalidVersion(String),

    #[error("schema validation failed: {0}")]
    SchemaValidation(String),

    #[error("missing required field: {0}")]
    MissingField(String),

    #[error("incompatible dependency: {0}")]
    IncompatibleDependency(String),

    #[error("unsupported spec version: {0}")]
    UnsupportedSpecVersion(String),

    #[error("serde error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("yaml error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
