use thiserror::Error;

pub type WorkflowResult<T> = Result<T, WorkflowError>;

#[derive(Debug, Error)]
pub enum WorkflowError {
    #[error("step not found: {0}")]
    StepNotFound(String),

    #[error("cycle detected in workflow")]
    CycleDetected,

    #[error("missing input for step {step}: {key}")]
    MissingInput { step: String, key: String },

    #[error("capability error: {0}")]
    Capability(String),

    #[error("permission denied: {0}")]
    PermissionDenied(String),

    #[error("execution failed at step {step}: {message}")]
    StepFailed { step: String, message: String },

    #[error("invalid workflow: {0}")]
    Invalid(String),
}
