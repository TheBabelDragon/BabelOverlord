//! Explicit execution backend interface.
//!
//! Native execution is disabled by default. WASM/WASI is the intended isolation
//! boundary. Handlers registered in-process are for tests and trusted demos only.

use async_trait::async_trait;
use serde_json::Value;

use crate::error::{CapabilityError, CapabilityResult};
use crate::invocation::{CapabilityRequest, CapabilityResponse};

/// Backend that can execute a capability invocation.
#[async_trait]
pub trait ExecutionBackend: Send + Sync {
    fn name(&self) -> &str;

    /// Whether this backend is enabled (native is off by default).
    fn is_enabled(&self) -> bool {
        true
    }

    async fn execute(
        &self,
        request: &CapabilityRequest,
        input: &Value,
    ) -> CapabilityResult<CapabilityResponse>;
}

/// In-process handler backend used by registered DynCapability handlers.
pub struct InProcessBackend;

#[async_trait]
impl ExecutionBackend for InProcessBackend {
    fn name(&self) -> &str {
        "in_process"
    }

    async fn execute(
        &self,
        _request: &CapabilityRequest,
        _input: &Value,
    ) -> CapabilityResult<CapabilityResponse> {
        Err(CapabilityError::BackendUnavailable(
            "InProcessBackend requires a CapabilityHandler; use the orchestrator path".into(),
        ))
    }
}

/// Explicitly disabled native backend.
pub struct NativeBackend {
    pub enabled: bool,
}

impl Default for NativeBackend {
    fn default() -> Self {
        Self { enabled: false }
    }
}

#[async_trait]
impl ExecutionBackend for NativeBackend {
    fn name(&self) -> &str {
        "native"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    async fn execute(
        &self,
        _request: &CapabilityRequest,
        _input: &Value,
    ) -> CapabilityResult<CapabilityResponse> {
        if !self.enabled {
            return Err(CapabilityError::BackendUnavailable(
                "native execution is disabled by default".into(),
            ));
        }
        Err(CapabilityError::BackendUnavailable(
            "native execution not implemented".into(),
        ))
    }
}
