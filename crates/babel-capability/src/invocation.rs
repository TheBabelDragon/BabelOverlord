use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::error::CapabilityResult;

/// Unique id for a single capability invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InvocationId(pub Uuid);

impl InvocationId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for InvocationId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for InvocationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Context carried with every invocation (tracing, auth, limits).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvocationContext {
    pub invocation_id: InvocationId,
    /// Caller identity (agent / workflow / user).
    pub caller: String,
    /// Parent trace / span id if any.
    #[serde(default)]
    pub parent_trace_id: Option<String>,
    /// Deadline as unix millis (optional).
    #[serde(default)]
    pub deadline_ms: Option<u64>,
    /// Extra attributes for audit.
    #[serde(default)]
    pub attributes: serde_json::Map<String, Value>,
}

impl InvocationContext {
    pub fn new(caller: impl Into<String>) -> Self {
        Self {
            invocation_id: InvocationId::new(),
            caller: caller.into(),
            parent_trace_id: None,
            deadline_ms: None,
            attributes: Default::default(),
        }
    }
}

/// Request to invoke a capability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityRequest {
    /// Fully-qualified capability name.
    pub capability: String,
    /// Desired version requirement (semver).
    #[serde(default = "default_version_req")]
    pub version_req: String,
    /// Typed / schema-validated input payload.
    pub input: Value,
    pub context: InvocationContext,
}

fn default_version_req() -> String {
    "*".into()
}

/// Response from a capability invocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityResponse {
    pub invocation_id: InvocationId,
    pub success: bool,
    /// Output payload on success.
    #[serde(default)]
    pub output: Option<Value>,
    /// Error message on failure.
    #[serde(default)]
    pub error: Option<String>,
    /// Duration in milliseconds.
    pub duration_ms: u64,
    /// Backend that actually executed.
    #[serde(default)]
    pub backend: Option<String>,
}

impl CapabilityResponse {
    pub fn ok(id: InvocationId, output: Value, duration_ms: u64, backend: &str) -> Self {
        Self {
            invocation_id: id,
            success: true,
            output: Some(output),
            error: None,
            duration_ms,
            backend: Some(backend.into()),
        }
    }

    pub fn err(id: InvocationId, error: impl Into<String>, duration_ms: u64) -> Self {
        Self {
            invocation_id: id,
            success: false,
            output: None,
            error: Some(error.into()),
            duration_ms,
            backend: None,
        }
    }

    pub fn into_result(self) -> CapabilityResult<Value> {
        if self.success {
            Ok(self.output.unwrap_or(Value::Null))
        } else {
            Err(crate::error::CapabilityError::ExecutionFailed(
                self.error.unwrap_or_else(|| "unknown error".into()),
            ))
        }
    }
}
