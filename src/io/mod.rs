//! Import of event data into the analytical [`EventLog`].
//!
//! The import forms traces (by the case key and the order key); the core never
//! regroups them. Events that could not be assigned to a trace ("orphans") do
//! not enter the log: they are returned separately together with one
//! aggregated warning, because they most likely signal wrong import
//! parameters, not data to analyse.

pub mod csv;

use crate::log::{Event, EventLog};

#[derive(Debug, Clone)]
pub struct ImportResult {
    /// Traces only.
    pub log: EventLog,
    /// All orphans, in full, so the analyst can see what was lost.
    pub orphans: Vec<Event>,
    pub report: ImportReport,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub warnings: Vec<ImportWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportWarning {
    /// One aggregated warning: some events could not be assigned to a trace.
    Orphans {
        total: u32,
        /// XES: events outside traces in the file.
        free_events: u32,
        /// CSV: rows without a value of the case key.
        no_case_value: u32,
    },
    /// Events without a value of the order key; placed last within their trace.
    MissingOrderValue { count: u32 },
}
