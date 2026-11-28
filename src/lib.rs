//! Process mining core library.
//!
//! The crate is split into layers whose dependencies only point downwards:
//!
//! - [`log`] — the analytical event log model (traces of events with attributes).
//! - [`projection`] — derived, simplified views of a log that algorithms work on.
//! - [`petri`] — the process model (labelled Petri net with markings).
//! - [`alpha`] — the alpha miner (discovery).

pub mod alpha;
pub mod log;
pub mod petri;
pub mod projection;

#[cfg(test)]
mod test_util;
