use std::collections::HashMap;

use crate::log::{Event, Trace};

const EXAMPLE_DATA_DIRECTORY_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/");

const EXAMPLE_DATA_CSV_CASE_ID_COLUMN_NAME: &str = "case_id";
const EXAMPLE_DATA_CSV_ACTIVITY_NAME_COLUMN_NAME: &str = "activity_name";
const EXAMPLE_DATA_CSV_TIMESTAMP_COLUMN_NAME: &str = "timestamp";

/// A CSV event record, specific for extraction from the CSV file.
pub struct EventRecord {
    pub trace_id: u32,
    pub activity: String,
}

/// Transforms hardcoded [EventRecord] into [Event] and groups them by [Trace].
pub fn get_traces() -> Vec<Trace> {
    #[rustfmt::skip]
    let records = [
        EventRecord { trace_id: 1, activity: String::from("a") },
        EventRecord { trace_id: 1, activity: String::from("b") },
        EventRecord { trace_id: 1, activity: String::from("c") }, 
        EventRecord { trace_id: 1, activity: String::from("d") },

        EventRecord { trace_id: 2, activity: String::from("a") },
        EventRecord { trace_id: 2, activity: String::from("c") },
        EventRecord { trace_id: 2, activity: String::from("b") },
        EventRecord { trace_id: 2, activity: String::from("d") },

        EventRecord { trace_id: 3, activity: String::from("a") },
        EventRecord { trace_id: 3, activity: String::from("e") },
        EventRecord { trace_id: 3, activity: String::from("d") },

        EventRecord { trace_id: 4, activity: String::from("a") },
        EventRecord { trace_id: 4, activity: String::from("b") },
        EventRecord { trace_id: 4, activity: String::from("c") },
        EventRecord { trace_id: 4, activity: String::from("d") },

        EventRecord { trace_id: 5, activity: String::from("a") },
        EventRecord { trace_id: 5, activity: String::from("c") },
        EventRecord { trace_id: 5, activity: String::from("b") },
        EventRecord { trace_id: 5, activity: String::from("d") },

        EventRecord { trace_id: 6, activity: String::from("a") },
        EventRecord { trace_id: 6, activity: String::from("b") },
        EventRecord { trace_id: 6, activity: String::from("c") },
        EventRecord { trace_id: 6, activity: String::from("d") },
    ];

    let mut trace_by_id: HashMap<u32, Trace> = HashMap::new();
    for record in records {
        let event = Event {
            activity: record.activity.clone(),
        };
        trace_by_id
            .entry(record.trace_id)
            .or_default()
            .events
            .push(event);
    }
    trace_by_id.into_values().collect()
}
