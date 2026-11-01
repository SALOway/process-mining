use crate::models::{Case, Trace};
use std::collections::{HashMap};

// Minimal required implementation of an event log.
#[derive(Debug, Default)]
pub struct EventLog {
    pub cases: Vec<Case>,
    // Will contain additional attributes in the future.
}

impl EventLog {
    pub fn variants(&self) -> HashMap<&Trace, usize> {
        let mut variants = HashMap::new();
        for case in &self.cases {
            *variants.entry(&case.trace).or_default() += 1;
        }
        variants
    }
}
