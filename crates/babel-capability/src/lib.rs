//! Typed capability interfaces for BabelOverlord.
//!
//! Capabilities are the unit of composition. Plugins provide and consume them.
//! Invocation is always mediated by the permission engine and produces an audit trace.

mod error;
mod invocation;
mod interface;
mod registry_view;

pub use error::{CapabilityError, CapabilityResult};
pub use invocation::{CapabilityRequest, CapabilityResponse, InvocationContext, InvocationId};
pub use interface::{CapabilityHandler, CapabilityRef, DynCapability};
pub use registry_view::CapabilityDescriptor;
