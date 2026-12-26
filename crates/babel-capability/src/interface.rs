use async_trait::async_trait;
use serde_json::Value;

use crate::error::CapabilityResult;
use crate::invocation::{CapabilityRequest, CapabilityResponse};

/// Reference to a registered capability instance.
#[derive(Debug, Clone)]
pub struct CapabilityRef {
    pub name: String,
    pub version: String,
    pub plugin_id: String,
    pub kind: String,
}

/// Object-safe capability handler.
#[async_trait]
pub trait CapabilityHandler: Send + Sync {
    fn descriptor(&self) -> CapabilityRef;

    async fn invoke(&self, request: CapabilityRequest) -> CapabilityResult<CapabilityResponse>;

    /// Optional schema for input validation.
    fn input_schema(&self) -> Option<Value> {
        None
    }

    fn output_schema(&self) -> Option<Value> {
        None
    }
}

/// Type-erased capability for dynamic dispatch.
pub type DynCapability = std::sync::Arc<dyn CapabilityHandler>;
