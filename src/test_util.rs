//! Helpers shared by unit tests.

use crate::log::{AttributeValue, EventLog, EventLogBuilder};

/// Builds a log from `(trace, multiplicity)` pairs written the way the book
/// writes them: every character of `trace` is one event whose `concept:name`
/// is that character, e.g. `("abcd", 3)` is ⟨a, b, c, d⟩³.
pub fn log(traces: &[(&str, usize)]) -> EventLog {
    let mut builder = EventLogBuilder::default();
    for &(trace, multiplicity) in traces {
        for _ in 0..multiplicity {
            builder.begin_trace(vec![]).unwrap();
            for activity in trace.chars() {
                builder
                    .push_event(vec![(
                        "concept:name".to_string(),
                        AttributeValue::String(activity.to_string()),
                    )])
                    .unwrap();
            }
            builder.end_trace().unwrap();
        }
    }
    builder.build().unwrap()
}
