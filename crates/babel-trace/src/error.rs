use thiserror::Error;

pub type TraceResult<T> = Result<T, TraceError>;

#[derive(Debug, Error)]
pub enum TraceError {
    #[error("span not found: {0}")]
    SpanNotFound(String),

    #[error("journal error: {0}")]
    Journal(String),

    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
}
