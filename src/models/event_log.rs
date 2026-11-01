use crate::models::{Case};

// Minimal required implementation of an event log.
#[derive(Debug, Default)]
pub struct EventLog {
    pub cases: Vec<Case>,
    // Will contain additional attributes in the future.
}
