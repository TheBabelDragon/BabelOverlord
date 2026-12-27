//! Typed capability interfaces for BabelOverlord.
//!
//! Capabilities are the unit of composition. Plugins provide and consume them.
//! Invocation is always mediated by the permission engine and produces an audit trace.

mod backend;
mod error;
mod interface;
mod invocation;
mod registry_view;

pub use backend::{ExecutionBackend, InProcessBackend, NativeBackend};
pub use error::{CapabilityError, CapabilityResult};
pub use interface::{CapabilityHandler, CapabilityRef, DynCapability};
pub use invocation::{CapabilityRequest, CapabilityResponse, InvocationContext, InvocationId};
pub use registry_view::CapabilityDescriptor;
