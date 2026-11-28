//! Projections: simplified views of an [`EventLog`] that algorithms build for
//! themselves. A projection never groups events into traces (the import does
//! that); it only replaces every event by its class and keeps references back
//! to the log.

use std::collections::HashMap;
use std::fmt;

use thiserror::Error;

use crate::log::{AttributeValue, Event, EventId, EventLog, Key, TraceIdx};

/// Which event attributes form the event's class (its activity).
/// Always an explicit choice of the analyst: there is no default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityKey(pub Vec<Key>);

impl ActivityKey {
    pub fn new<I, S>(keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Key>,
    {
        Self(keys.into_iter().map(Into::into).collect())
    }
}

/// What to do with an event that lacks an attribute of the activity key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MissingPolicy {
    /// Fail the projection, naming the event. (MVP: the only policy.)
    #[default]
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionParams {
    pub activity: ActivityKey,
    pub missing: MissingPolicy,
}

impl ProjectionParams {
    pub fn new(activity: ActivityKey) -> Self {
        Self {
            activity,
            missing: MissingPolicy::Error,
        }
    }
}

/// Identity of an event under a key: the tuple of its attribute values.
///
/// Equality compares tuples, so `("a+b", "c")` and `("a", "b+c")` differ.
/// The `+`-joined text is only used for display (labels, export), as in XES.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identity(pub Vec<AttributeValue>);

impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, v) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, "+")?;
            }
            write!(f, "{v}")?;
        }
        Ok(())
    }
}

/// Returns `Err(key)` with the first missing key.
pub fn identity<'a>(event: &Event, keys: &'a [Key]) -> Result<Identity, &'a Key> {
    keys.iter()
        .map(|k| event.attributes.get(k).cloned().ok_or(k))
        .collect::<Result<Vec<_>, _>>()
        .map(Identity)
}

/// Dense id of an activity within one projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActivityId(pub u32);

/// Bidirectional mapping identity ↔ [`ActivityId`]. Ids are assigned in order
/// of first appearance, which keeps the projection deterministic.
#[derive(Debug, Clone, Default)]
pub struct ActivityDictionary {
    by_id: Vec<Identity>,
    by_identity: HashMap<Identity, ActivityId>,
}

impl ActivityDictionary {
    pub fn get_or_insert(&mut self, identity: Identity) -> ActivityId {
        if let Some(&id) = self.by_identity.get(&identity) {
            return id;
        }
        let id = ActivityId(self.by_id.len() as u32);
        self.by_id.push(identity.clone());
        self.by_identity.insert(identity, id);
        id
    }

    pub fn id(&self, identity: &Identity) -> Option<ActivityId> {
        self.by_identity.get(identity).copied()
    }

    pub fn identity(&self, id: ActivityId) -> &Identity {
        &self.by_id[id.0 as usize]
    }

    /// Display label of an activity (values joined with `+`).
    pub fn label(&self, id: ActivityId) -> String {
        self.identity(id).to_string()
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    pub fn ids(&self) -> impl Iterator<Item = ActivityId> {
        (0..self.by_id.len() as u32).map(ActivityId)
    }
}

/// A class of traces that share the same sequence of activities σ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// σ — the activity sequence shared by all traces of the variant.
    pub activities: Vec<ActivityId>,
    /// Traces of the log that have this σ, in log order.
    pub traces: Vec<TraceIdx>,
}

impl Variant {
    /// L(σ) — how many traces have this sequence.
    pub fn multiplicity(&self) -> usize {
        self.traces.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProjectionError {
    /// An empty key would put every event into one class.
    #[error("the activity key is empty")]
    EmptyActivityKey,
    #[error(
        "event {event:?} (trace {trace:?}) has no attribute `{key}` required by the activity key"
    )]
    MissingAttribute {
        event: EventId,
        trace: TraceIdx,
        key: Key,
    },
}

/// The simple event log L of the book: a multiset of activity sequences,
/// stored as variants with back-references to the traces of the log.
#[derive(Debug, Clone)]
pub struct SimpleLog {
    pub params: ProjectionParams,
    pub dictionary: ActivityDictionary,
    /// Sorted by multiplicity (descending), then by σ.
    pub variants: Vec<Variant>,
}

impl SimpleLog {
    pub fn build(log: &EventLog, params: ProjectionParams) -> Result<Self, ProjectionError> {
        if params.activity.0.is_empty() {
            return Err(ProjectionError::EmptyActivityKey);
        }
        let mut dictionary = ActivityDictionary::default();
        let mut variants: Vec<Variant> = Vec::new();
        let mut variant_of: HashMap<Vec<ActivityId>, usize> = HashMap::new();

        for (trace, _) in log.traces() {
            let mut sigma = Vec::new();
            for (event_id, event) in log.trace_events(trace) {
                let identity = identity(event, &params.activity.0).map_err(|key| {
                    ProjectionError::MissingAttribute {
                        event: event_id,
                        trace,
                        key: key.clone(),
                    }
                })?;
                sigma.push(dictionary.get_or_insert(identity));
            }
            match variant_of.get(&sigma) {
                Some(&i) => variants[i].traces.push(trace),
                None => {
                    variant_of.insert(sigma.clone(), variants.len());
                    variants.push(Variant {
                        activities: sigma,
                        traces: vec![trace],
                    });
                }
            }
        }

        variants.sort_by(|a, b| {
            b.multiplicity()
                .cmp(&a.multiplicity())
                .then_with(|| a.activities.cmp(&b.activities))
        });

        Ok(Self {
            params,
            dictionary,
            variants,
        })
    }

    /// σ of a variant as labels — convenient for tests and output.
    pub fn labels(&self, variant: &Variant) -> Vec<String> {
        variant
            .activities
            .iter()
            .map(|&a| self.dictionary.label(a))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::EventLogBuilder;
    use crate::test_util;

    fn ev(name: &str, lc: Option<&str>) -> Vec<(Key, AttributeValue)> {
        let mut attrs = vec![(
            "concept:name".to_string(),
            AttributeValue::String(name.into()),
        )];
        if let Some(lc) = lc {
            attrs.push((
                "lifecycle:transition".to_string(),
                AttributeValue::String(lc.into()),
            ));
        }
        attrs
    }

    fn log(traces: &[&[(&str, Option<&str>)]]) -> EventLog {
        let mut b = EventLogBuilder::default();
        for t in traces {
            b.begin_trace(vec![]).unwrap();
            for (name, lc) in *t {
                b.push_event(ev(name, *lc)).unwrap();
            }
            b.end_trace().unwrap();
        }
        b.build().unwrap()
    }

    #[test]
    fn groups_traces_into_variants_with_back_references() {
        let log = log(&[
            &[("a", None), ("b", None)],
            &[("a", None), ("c", None)],
            &[("a", None), ("b", None)],
        ]);
        let sl = SimpleLog::build(
            &log,
            ProjectionParams::new(ActivityKey::new(["concept:name"])),
        )
        .unwrap();
        assert_eq!(sl.variants.len(), 2);
        assert_eq!(sl.labels(&sl.variants[0]), ["a", "b"]);
        assert_eq!(sl.variants[0].traces, [TraceIdx(0), TraceIdx(2)]);
        assert_eq!(sl.variants[1].multiplicity(), 1);
    }

    #[test]
    fn activity_key_with_several_attributes_splits_classes() {
        let log = log(&[&[("a", Some("start")), ("a", Some("complete"))]]);
        let sl = SimpleLog::build(
            &log,
            ProjectionParams::new(ActivityKey::new(["concept:name", "lifecycle:transition"])),
        )
        .unwrap();
        assert_eq!(sl.labels(&sl.variants[0]), ["a+start", "a+complete"]);
    }

    fn by_name() -> ProjectionParams {
        ProjectionParams::new(ActivityKey::new(["concept:name"]))
    }

    fn sequences(sl: &SimpleLog) -> Vec<Vec<String>> {
        sl.variants.iter().map(|v| sl.labels(v)).collect()
    }

    #[test]
    fn empty_log_gives_no_variants() {
        let sl = SimpleLog::build(&test_util::log(&[]), by_name()).unwrap();
        assert!(sl.variants.is_empty());
        assert!(sl.dictionary.is_empty());
    }

    #[test]
    fn empty_trace_is_a_variant_with_an_empty_sequence() {
        let sl = SimpleLog::build(&test_util::log(&[("", 1), ("a", 1)]), by_name()).unwrap();
        assert!(sl.variants[0].activities.is_empty());
        assert_eq!(sl.variants[0].traces, [TraceIdx(0)]);
    }

    #[test]
    fn variants_are_sorted_by_multiplicity_then_by_sequence() {
        // b appears before a, so b gets id 0 and a gets id 1; hence ⟨b,a⟩ < ⟨a,b⟩.
        let log = test_util::log(&[("ba", 1), ("ab", 1), ("c", 2)]);
        let sl = SimpleLog::build(&log, by_name()).unwrap();
        assert_eq!(sequences(&sl), [vec!["c"], vec!["b", "a"], vec!["a", "b"]]);
    }

    #[test]
    fn dictionary_assigns_ids_in_order_of_first_appearance() {
        let sl = SimpleLog::build(&test_util::log(&[("cab", 1), ("ba", 1)]), by_name()).unwrap();
        let labels: Vec<String> = sl
            .dictionary
            .ids()
            .map(|id| sl.dictionary.label(id))
            .collect();
        assert_eq!(labels, ["c", "a", "b"]);

        let a = Identity(vec![AttributeValue::String("a".into())]);
        assert_eq!(sl.dictionary.id(&a), Some(ActivityId(1)));
        assert_eq!(sl.dictionary.identity(ActivityId(1)), &a);
        let z = Identity(vec![AttributeValue::String("z".into())]);
        assert_eq!(sl.dictionary.id(&z), None);
    }

    #[test]
    fn identities_compare_as_tuples_and_display_joined() {
        let s = |v: &str| AttributeValue::String(v.into());
        let left = Identity(vec![s("a+b"), s("c")]);
        let right = Identity(vec![s("a"), s("b+c")]);
        assert_ne!(left, right);
        assert_eq!(left.to_string(), right.to_string());
        assert_eq!(
            Identity(vec![s("a"), AttributeValue::Int(1)]).to_string(),
            "a+1"
        );
    }

    #[test]
    fn values_of_different_types_are_different_activities() {
        // Same text, different types: two classes that share a label.
        let mut b = EventLogBuilder::default();
        b.begin_trace(vec![]).unwrap();
        for value in [AttributeValue::String("1".into()), AttributeValue::Int(1)] {
            b.push_event(vec![("concept:name".to_string(), value)])
                .unwrap();
        }
        b.end_trace().unwrap();
        let sl = SimpleLog::build(&b.build().unwrap(), by_name()).unwrap();
        assert_eq!(sl.dictionary.len(), 2);
        assert_eq!(sequences(&sl), [vec!["1", "1"]]);
    }

    #[test]
    fn empty_activity_key_is_rejected() {
        let err = SimpleLog::build(
            &test_util::log(&[("a", 1)]),
            ProjectionParams::new(ActivityKey(vec![])),
        )
        .unwrap_err();
        assert_eq!(err, ProjectionError::EmptyActivityKey);
    }

    #[test]
    fn reports_the_first_missing_key() {
        let params = ProjectionParams::new(ActivityKey::new([
            "concept:name",
            "org:resource",
            "lifecycle:transition",
        ]));
        let err = SimpleLog::build(&test_util::log(&[("a", 1)]), params).unwrap_err();
        assert!(matches!(
            err,
            ProjectionError::MissingAttribute { key, .. } if key == "org:resource"
        ));
    }

    #[test]
    fn missing_attribute_names_the_event() {
        let log = log(&[&[("a", None), ("b", None)]]);
        let err = SimpleLog::build(
            &log,
            ProjectionParams::new(ActivityKey::new(["lifecycle:transition"])),
        )
        .unwrap_err();
        assert_eq!(
            err,
            ProjectionError::MissingAttribute {
                event: EventId(0),
                trace: TraceIdx(0),
                key: "lifecycle:transition".into()
            }
        );
    }
}
