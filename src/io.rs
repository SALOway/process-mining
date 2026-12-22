//! Import of event data into an [`EventLog`].
//!
//! An import reads data that already is an event log, such as a table with one
//! event per row, and forms its traces. Two parameters decide how:
//!
//! - the *case key*: the attributes whose values tell which case an event belongs
//!   to, such as an order number. Events with equal values form one trace;
//! - the *order key*: the attribute that orders the events of a trace, usually the
//!   time. Without one, the events keep the order of the source.
//!
//! An import returns an [`ImportResult`]: the log, the events that could not be
//! assigned to any trace, and warnings.
//!
//! Supported formats: [`csv`]. XES is planned.

pub mod csv;

use std::fmt;

use crate::log::{Event, EventLog};

/// The result of an import: the log, the events left out of it, and warnings.
#[derive(Debug, Clone)]
pub struct ImportResult {
    /// The imported log.
    pub log: EventLog,
    /// The events that could not be assigned to any trace, with all their
    /// attributes.
    ///
    /// These *orphans* are not part of the log. Most often they point to wrong
    /// import parameters, such as a case key that some rows lack.
    /// [`report`](Self::report) contains one [`ImportWarning::Orphans`] that
    /// counts them.
    pub orphans: Vec<Event>,
    /// The warnings of the import.
    pub report: ImportReport,
}

/// The problems an import found in the data without failing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// The warnings; empty if the import found no problems.
    pub warnings: Vec<ImportWarning>,
}

/// A problem in the imported data that did not stop the import.
///
/// [`Display`](fmt::Display) writes the warning as a sentence for the analyst,
/// such as `3 orphans left out of the log: 3 rows without a value of the case
/// key`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportWarning {
    /// Some events could not be assigned to a trace and were left out of the
    /// log; they are in [`ImportResult::orphans`].
    ///
    /// An import reports at most one such warning, with counts, rather than one
    /// per event.
    Orphans {
        /// The number of orphans.
        total: usize,
        /// The number of events that an XES file holds outside traces.
        free_events: usize,
        /// The number of rows without a value of the case key.
        no_case_value: usize,
    },
    /// Some events have no value of the order key. They are placed after the
    /// other events of their trace, in the order of the source.
    MissingOrderValue {
        /// The number of events without a value of the order key.
        count: usize,
    },
}

impl fmt::Display for ImportWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportWarning::Orphans {
                total,
                free_events,
                no_case_value,
            } => {
                write!(
                    f,
                    "{} left out of the log",
                    count(*total, "orphan", "orphans")
                )?;
                let reasons: Vec<String> = [
                    (
                        *no_case_value,
                        "row without a value of the case key",
                        "rows without a value of the case key",
                    ),
                    (
                        *free_events,
                        "event outside traces",
                        "events outside traces",
                    ),
                ]
                .into_iter()
                .filter(|&(n, _, _)| n > 0)
                .map(|(n, one, many)| count(n, one, many))
                .collect();
                if !reasons.is_empty() {
                    write!(f, ": {}", reasons.join(", "))?;
                }
                Ok(())
            }
            ImportWarning::MissingOrderValue { count: n } => {
                let place = if *n == 1 { "its trace" } else { "their traces" };
                write!(
                    f,
                    "{} without a value of the order key, placed last in {place}",
                    count(*n, "event", "events")
                )
            }
        }
    }
}

/// Writes a number with the singular or the plural form of a noun.
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orphans_warning_lists_the_reasons_that_occurred() {
        let csv = ImportWarning::Orphans {
            total: 3,
            free_events: 0,
            no_case_value: 3,
        };
        assert_eq!(
            csv.to_string(),
            "3 orphans left out of the log: 3 rows without a value of the case key"
        );
        let mixed = ImportWarning::Orphans {
            total: 2,
            free_events: 1,
            no_case_value: 1,
        };
        assert_eq!(
            mixed.to_string(),
            "2 orphans left out of the log: \
             1 row without a value of the case key, 1 event outside traces"
        );
    }

    #[test]
    fn missing_order_warning_counts_the_events() {
        let one = ImportWarning::MissingOrderValue { count: 1 };
        assert_eq!(
            one.to_string(),
            "1 event without a value of the order key, placed last in its trace"
        );
        let two = ImportWarning::MissingOrderValue { count: 2 };
        assert_eq!(
            two.to_string(),
            "2 events without a value of the order key, placed last in their traces"
        );
    }
}
