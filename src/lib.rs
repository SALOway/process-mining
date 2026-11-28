//! Process mining core library.
//!
//! The crate is split into layers whose dependencies only point downwards:
//!
//! - [`log`] — the analytical event log model (traces of events with attributes).

pub mod log;
