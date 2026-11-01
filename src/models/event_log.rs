use crate::models::{Case, Trace};
use std::collections::{HashMap, HashSet};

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

    pub fn directly_follows_relations(&self) -> HashSet<(u32, u32)> {
        let mut relations = HashSet::new();

        for (trace, _count) in self.variants() {
            relations.extend(trace.directly_follows());
        }

        relations
    }
}
