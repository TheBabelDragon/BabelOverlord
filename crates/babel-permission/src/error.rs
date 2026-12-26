use thiserror::Error;

pub type PermissionResult<T> = Result<T, PermissionError>;

#[derive(Debug, Error)]
pub enum PermissionError {
    #[error("permission denied: {0}")]
    Denied(String),

    #[error("unknown principal: {0}")]
    UnknownPrincipal(String),

    #[error("policy error: {0}")]
    Policy(String),

    #[error("internal: {0}")]
    Internal(String),
}
