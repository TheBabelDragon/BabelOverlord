use thiserror::Error;

pub type TransportResult<T> = Result<T, TransportError>;

#[derive(Debug, Error, Clone)]
pub enum TransportError {
    #[error("unsupported transport: {0}")]
    Unsupported(String),

    #[error("connection failed: {0}")]
    ConnectionFailed(String),

    #[error("authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("timeout after {0} ms")]
    Timeout(u64),

    #[error("protocol error: {0}")]
    Protocol(String),

    #[error("not connected")]
    NotConnected,

    #[error("cancelled")]
    Cancelled,

    #[error("internal: {0}")]
    Internal(String),
}
