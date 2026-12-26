//! Transport adapter traits for BabelOverlord integration control plane.
//!
//! Stable interfaces for HTTP/REST, GraphQL, gRPC, JSON-RPC, MCP, WebSocket,
//! SSE, TCP, QUIC, MQTT, NATS, webhooks, filesystem, database, local/remote
//! execution, and model-provider adapters.
//!
//! Not every transport is implemented in v0.2. Unsupported transports return
//! explicit `TransportError::Unsupported` — never silent fallbacks.

mod error;
mod traits;
mod reference;

pub use error::{TransportError, TransportResult};
pub use traits::{
    ConnectionConfig, ConnectionHandle, HealthStatus, TransportAdapter, TransportKind,
    TransportRequest, TransportResponse,
};
pub use reference::{NullTransport, UnsupportedTransport};
