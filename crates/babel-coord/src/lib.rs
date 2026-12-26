//! Agent coordination abstraction.
//!
//! Supports agent identity/registration, direct messages, pub/sub,
//! request/response, delegation, shared-state references, distributed task
//! coordination, failure detection, timeouts, correlation IDs and trace
//! propagation.
//!
//! GLP is an optional coordination adapter — not a mandatory dependency.

mod bus;
mod error;
mod identity;
mod message;

pub use bus::{CoordBus, InMemoryBus};
pub use error::{CoordError, CoordResult};
pub use identity::{AgentId, AgentRegistration};
pub use message::{CoordMessage, MessageKind, SharedStateRef};
