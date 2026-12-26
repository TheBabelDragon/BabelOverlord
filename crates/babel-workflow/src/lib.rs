//! Minimal workflow composition engine.
//!
//! Workflows are directed graphs of capability invocations with typed
//! dataflow between steps. Execution is always mediated by authorization
//! and produces a full audit trail.

mod engine;
mod error;
mod graph;

pub use engine::{WorkflowEngine, WorkflowRunResult};
pub use error::{WorkflowError, WorkflowResult};
pub use graph::{StepId, WorkflowDefinition, WorkflowStep, WorkflowStepKind};
