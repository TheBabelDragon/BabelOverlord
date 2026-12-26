//! Execution tracing and audit journal.
//!
//! Every authorization decision and capability invocation is recorded for
//! post-hoc evaluation and compliance.

mod error;
mod event;
mod journal;

pub use error::{TraceError, TraceResult};
pub use event::{AuditEvent, EventKind, TraceSpan};
pub use journal::{AuditJournal, JournalSnapshot};
