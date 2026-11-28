//! Analytical event log model.
//!
//! [`EventLog`] holds only traces: discovery, conformance checking and
//! enhancement all rely on the order of events inside a case. XES compliance is
//! handled at the system boundary (import/export), not by this model.

mod attributes;
mod classifier;
mod event_log;

pub use attributes::{AttributeValue, Attributes, DuplicateKey, Key};
pub use classifier::{ClassifierDef, Classifiers, EventClassifier, TraceClassifier};
pub use event_log::{
    BuildError, Event, EventId, EventLog, EventLogBuilder, Extension, Globals, Location, LogHeader,
    Trace, TraceIdx,
};
