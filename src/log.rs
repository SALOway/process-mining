//! Event logs: what happened in each case of a process, and in which order.
//!
//! A *case* is one run of a process, such as one order or one insurance claim. An
//! *event* is something that happened in a case, such as "the order was paid". An
//! [`EventLog`] holds the events of many cases: for each case a [`Trace`], the
//! events of that case in the order they happened.
//!
//! Traces and events have no fixed fields. Everything about them is stored in
//! [`Attributes`]: key-value pairs such as `concept:name` = `"Pay"` or
//! `time:timestamp` = `2026-01-05T10:30:00Z`. The keys follow the conventions of
//! XES, the standard exchange format for event logs (IEEE 1849).
//!
//! A log is created with an [`EventLogBuilder`] and does not change afterwards. It
//! holds traces only: whatever XES allows beyond them, such as events outside
//! traces, is handled by import and export.

mod attributes;
mod classifier;
mod event_log;

pub use attributes::{AttributeValue, Attributes, DuplicateKey, Key};
pub use classifier::{ClassifierDef, Classifiers, EventClassifier, TraceClassifier};
pub use event_log::{
    BuildError, Event, EventId, EventLog, EventLogBuilder, Extension, Globals, Location, LogHeader,
    Trace, TraceIdx,
};
