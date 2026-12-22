//! Process mining: learning how a process really runs from the records of the
//! systems that support it.
//!
//! Information systems record what happens in a process: an order was accepted,
//! paid, shipped. Grouped by *case*, one run of the process such as one order,
//! and ordered in time, these records form an *event log*. Process mining
//! analyses event logs in three ways:
//!
//! - *discovery* builds a model of the process from a log;
//! - *conformance checking* compares a log with a model and shows where they
//!   differ;
//! - *enhancement* adds information from a log to a model, such as how often
//!   each path is taken.
//!
//! This crate reads event logs and discovers models with the alpha miner;
//! conformance checking and enhancement are planned. It is the core of a larger
//! system and has no user interface of its own. The standard textbook, cited in
//! these docs as "the book", is W. M. P. van der Aalst, *Process Mining: Data
//! Science in Action*, 2nd ed., 2016; the repository explains the background in
//! `docs/theory/`.
//!
//! # Modules
//!
//! Each module uses only modules listed below it:
//!
//! - [`io`]: import of event data from external formats, such as CSV.
//! - [`alpha`]: the alpha miner, a discovery algorithm.
//! - [`projection`]: simple event logs and variants, derived from a log.
//! - [`petri`]: labelled Petri nets with markings, the form of process models.
//! - [`log`]: event logs: traces of events, described by attributes.
//!
//! # Examples
//!
//! Import a CSV log and discover a Petri net with the alpha miner:
//!
//! ```
//! use stezhka::alpha::discover;
//! use stezhka::io::csv::{ColumnMapping, CsvImport, ValueKind};
//! use stezhka::projection::{ActivityKey, ProjectionParams};
//!
//! let csv = "case,activity,order\n1,a,1\n1,b,2\n1,d,3\n2,a,4\n2,c,5\n2,d,6\n";
//! let import = CsvImport {
//!     columns: vec![
//!         ColumnMapping::new("case", "trace:concept:name", ValueKind::String),
//!         ColumnMapping::new("activity", "concept:name", ValueKind::String),
//!         ColumnMapping::new("order", "timestamp", ValueKind::Int),
//!     ],
//!     case_key: vec!["trace:concept:name".into()],
//!     order_key: Some("timestamp".into()),
//! };
//! let result = import.read(csv.as_bytes())?;
//! assert!(result.orphans.is_empty());
//!
//! let params = ProjectionParams::new(ActivityKey::new(["concept:name"]));
//! let model = discover(&result.log, params)?;
//! // Places: source, a → {b, c}, {b, c} → d, sink.
//! assert_eq!(model.net.places().count(), 4);
//! assert_eq!(model.net.arcs().count(), 8);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#![warn(missing_docs)]

pub mod alpha;
pub mod io;
pub mod log;
pub mod petri;
pub mod projection;

#[cfg(test)]
mod test_util;
