use std::collections::HashSet;

use crate::{activity_dictionary::ActivityDictionary, alpha::ActivityId, log::Log};

/// A simplified projection of the original event log.
pub struct EventLogProjection {
    pub activity_dictionary: ActivityDictionary,
    pub activities: Vec<ActivityId>,
    pub variants: Vec<TraceProjection>,
}

impl EventLogProjection {
    pub fn from(log: &Log, activity_dictionary: ActivityDictionary) -> Self {
        let mut activities = HashSet::new();

        let mut variants: Vec<TraceProjection> = log
            .traces
            .iter()
            .map(|t| {
                let events = t
                    .events
                    .iter()
                    .map(|e| {
                        let id = activity_dictionary
                            .get_id(e.activity.as_str())
                            // TODO: Use proper error handling.
                            .expect("Activity must exist in the dictionary");
                        activities.insert(id);
                        id
                    })
                    .collect();
                TraceProjection { events }
            })
            .collect();

        variants.sort_unstable();
        variants.dedup();

        let mut activities: Vec<ActivityId> = activities.into_iter().collect();
        activities.sort_unstable();

        Self {
            activity_dictionary,
            activities,
            variants,
        }
    }
}

/// A simplified projection of a trace of the original event log.
#[derive(Default, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct TraceProjection {
    pub events: Vec<ActivityId>,
}

// fn get_variants(traces: &[TraceProjection]) -> HashMap<&TraceProjection, usize> {
//     let mut variants: HashMap<&TraceProjection, usize> = HashMap::new();
//     for trace in traces {
//         *variants.entry(&trace).or_default() += 1;
//     }
//     variants
// }
