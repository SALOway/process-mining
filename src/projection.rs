//! Simple event logs and variants: the views of a log that algorithms work on.
//!
//! Many algorithms need less than a full [`EventLog`]. The alpha miner, for
//! example, needs to know only which *activity* each event is and in which order
//! the activities occur in each trace. An activity is a kind of step, such as
//! "Pay"; the events of a log are its occurrences. Which attributes make up the
//! activity of an event is chosen by an [`ActivityKey`].
//!
//! Such a reduced view of a log is a *projection*. A [`SimpleLog`] replaces each
//! event by its activity, so that a trace becomes a sequence such as ⟨Accept, Pay,
//! Ship⟩, and groups the traces with the same sequence into a [`Variant`]. Each
//! variant keeps the indices of its traces, so a result computed on variants leads
//! back to the traces and events of the log.
//!
//! A projection never groups events into traces; the traces are those of the log.

use std::collections::HashMap;
use std::fmt;

use thiserror::Error;

use crate::log::{AttributeValue, Event, EventId, EventLog, Key, TraceIdx};

/// The attribute keys whose values form the activity of an event.
///
/// Under the key `[concept:name]`, two events are the same activity when their
/// names are equal. Under `[concept:name, lifecycle:transition]`, the start and
/// the completion of a step are different activities. There is no default key:
/// the analyst always chooses one.
///
/// # Examples
///
/// ```
/// use stezhka::projection::ActivityKey;
///
/// let key = ActivityKey::new(["concept:name", "lifecycle:transition"]);
/// assert_eq!(key.0, ["concept:name", "lifecycle:transition"]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityKey(pub Vec<Key>);

impl ActivityKey {
    /// Creates an activity key from attribute keys, in order.
    pub fn new<I, S>(keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Key>,
    {
        Self(keys.into_iter().map(Into::into).collect())
    }
}

/// What a projection does with an event that lacks an attribute of the activity
/// key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MissingPolicy {
    /// The projection fails with [`ProjectionError::MissingAttribute`], which
    /// names the event. This is the only policy so far.
    #[default]
    Error,
}

/// The parameters of a projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionParams {
    /// The keys whose values form the activity of an event.
    pub activity: ActivityKey,
    /// What to do with an event that lacks an attribute of the activity key.
    pub missing: MissingPolicy,
}

impl ProjectionParams {
    /// Creates parameters with the given activity key and the policy
    /// [`MissingPolicy::Error`].
    pub fn new(activity: ActivityKey) -> Self {
        Self {
            activity,
            missing: MissingPolicy::Error,
        }
    }
}

/// The identity of an event under a list of keys: the values of those
/// attributes, in order.
///
/// Two events have the same identity when all their values are equal.
/// Identities are compared as tuples, not as text, so `("a+b", "c")` and
/// `("a", "b+c")` are different identities.
///
/// [`Display`](fmt::Display) joins the values with `+`, such as
/// `Accept+complete`. The text is meant for labels only.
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

/// Returns the identity of an event under the given keys.
///
/// # Errors
///
/// Returns the first key for which the event has no attribute.
///
/// # Examples
///
/// ```
/// use stezhka::log::{AttributeValue, Attributes, Event};
/// use stezhka::projection::identity;
///
/// let text = |s: &str| AttributeValue::String(s.into());
/// let event = Event {
///     attributes: Attributes::try_from(vec![
///         ("concept:name".to_string(), text("Accept")),
///         ("lifecycle:transition".to_string(), text("complete")),
///     ])?,
/// };
///
/// let keys = ["concept:name".to_string(), "lifecycle:transition".to_string()];
/// assert_eq!(identity(&event, &keys).unwrap().to_string(), "Accept+complete");
///
/// let keys = ["org:resource".to_string()];
/// assert_eq!(identity(&event, &keys), Err(&keys[0]));
/// # Ok::<(), stezhka::log::DuplicateKey>(())
/// ```
pub fn identity<'a>(event: &Event, keys: &'a [Key]) -> Result<Identity, &'a Key> {
    keys.iter()
        .map(|k| event.attributes.get(k).cloned().ok_or(k))
        .collect::<Result<Vec<_>, _>>()
        .map(Identity)
}

/// The identifier of an activity in an [`ActivityDictionary`].
///
/// Activities are numbered from 0 in the order of their first occurrence in the
/// log. An id is meaningful only for the dictionary it came from.
///
/// [`Display`](fmt::Display) writes the number, such as `3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActivityId(pub usize);

impl fmt::Display for ActivityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The activities of a projection, numbered.
///
/// The dictionary maps each activity, given by its [`Identity`], to an
/// [`ActivityId`] and back. Ids are assigned in the order of first occurrence,
/// so the same log always gives the same ids.
#[derive(Debug, Clone, Default)]
pub struct ActivityDictionary {
    by_id: Vec<Identity>,
    by_identity: HashMap<Identity, ActivityId>,
}

impl ActivityDictionary {
    /// Returns the id of an activity, adding the activity with the next free id
    /// if the dictionary does not contain it yet.
    pub fn get_or_insert(&mut self, identity: Identity) -> ActivityId {
        if let Some(&id) = self.by_identity.get(&identity) {
            return id;
        }
        let id = ActivityId(self.by_id.len());
        self.by_id.push(identity.clone());
        self.by_identity.insert(identity, id);
        id
    }

    /// Returns the id of an activity, or `None` if the dictionary does not
    /// contain it.
    pub fn id(&self, identity: &Identity) -> Option<ActivityId> {
        self.by_identity.get(identity).copied()
    }

    /// Returns the identity of the activity with the given id.
    ///
    /// # Panics
    ///
    /// Panics if the dictionary has no activity with this id.
    pub fn identity(&self, id: ActivityId) -> &Identity {
        &self.by_id[id.0]
    }

    /// Returns the label of an activity: the values of its identity joined with
    /// `+`.
    ///
    /// # Panics
    ///
    /// Panics if the dictionary has no activity with this id.
    pub fn label(&self, id: ActivityId) -> String {
        self.identity(id).to_string()
    }

    /// Returns the number of activities.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Returns `true` if the dictionary has no activities.
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// Returns an iterator over the ids of all activities, in order.
    pub fn ids(&self) -> impl Iterator<Item = ActivityId> {
        (0..self.by_id.len()).map(ActivityId)
    }
}

/// A variant: the traces of a log that share the same sequence of activities.
///
/// The book writes the sequence as σ. A variant is a class of traces, not a
/// single trace: its [`multiplicity`](Self::multiplicity) is the number of
/// traces that follow σ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// The sequence of activities σ that all traces of the variant follow.
    pub activities: Vec<ActivityId>,
    /// The indices of the traces that follow σ, in the order of the log.
    pub traces: Vec<TraceIdx>,
}

impl Variant {
    /// Returns the number of traces in the variant, written L(σ) in the book.
    pub fn multiplicity(&self) -> usize {
        self.traces.len()
    }
}

/// The error returned when a projection cannot be built.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProjectionError {
    /// The activity key has no keys, which would make every event the same
    /// activity.
    #[error("the activity key is empty")]
    EmptyActivityKey,
    /// An event lacks an attribute of the activity key.
    ///
    /// The message names the event by its trace and its position in the trace,
    /// as `trace 1, event 3`; both numbers count from 0.
    #[error(
        "trace {trace}, event {position}: no attribute `{key}`, which the activity key requires"
    )]
    MissingAttribute {
        /// The id of the event without the attribute.
        event: EventId,
        /// The trace of the event.
        trace: TraceIdx,
        /// The position of the event in its trace, counted from 0.
        position: usize,
        /// The key of the missing attribute.
        key: Key,
    },
}

/// A simple event log: each trace of a log reduced to its sequence of activities,
/// with equal sequences grouped into variants.
///
/// Take a log of three orders: two were accepted, paid and shipped, one was
/// accepted and cancelled. Its simple log has two variants: ⟨Accept, Pay, Ship⟩
/// with two traces, and ⟨Accept, Cancel⟩ with one. Nothing else about the events is
/// kept, which is all that many discovery algorithms need.
///
/// In the book this is the simple event log of Definition 5.5, a multiset of
/// sequences of activities.
///
/// # Examples
///
/// ```
/// use stezhka::log::{AttributeValue, EventLogBuilder, LogHeader};
/// use stezhka::projection::{ActivityKey, ProjectionParams, SimpleLog};
///
/// let mut builder = EventLogBuilder::new(LogHeader::default());
/// for trace in ["abd", "acd", "abd"] {
///     builder.begin_trace(vec![])?;
///     for activity in trace.chars() {
///         let name = AttributeValue::String(activity.to_string());
///         builder.push_event(vec![("concept:name".to_string(), name)])?;
///     }
///     builder.end_trace()?;
/// }
/// let log = builder.build()?;
///
/// let params = ProjectionParams::new(ActivityKey::new(["concept:name"]));
/// let simple = SimpleLog::build(&log, params)?;
/// assert_eq!(simple.variants.len(), 2);
/// assert_eq!(simple.labels(&simple.variants[0]), ["a", "b", "d"]);
/// assert_eq!(simple.variants[0].multiplicity(), 2);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct SimpleLog {
    /// The parameters the simple log was built with.
    pub params: ProjectionParams,
    /// The activities of the log, numbered.
    pub dictionary: ActivityDictionary,
    /// The variants, from the largest multiplicity to the smallest; variants of
    /// equal multiplicity are ordered by their sequences of activity ids.
    pub variants: Vec<Variant>,
}

impl SimpleLog {
    /// Builds the simple log of `log` under the given parameters.
    ///
    /// # Errors
    ///
    /// Returns [`ProjectionError::EmptyActivityKey`] if the activity key has no
    /// keys, and [`ProjectionError::MissingAttribute`] for the first event that
    /// lacks an attribute of the key.
    pub fn build(log: &EventLog, params: ProjectionParams) -> Result<Self, ProjectionError> {
        if params.activity.0.is_empty() {
            return Err(ProjectionError::EmptyActivityKey);
        }
        let mut dictionary = ActivityDictionary::default();
        let mut variants: Vec<Variant> = Vec::new();
        let mut variant_of: HashMap<Vec<ActivityId>, usize> = HashMap::new();

        for (trace, _) in log.traces() {
            let mut sigma = Vec::new();
            for (position, (event_id, event)) in log.trace_events(trace).enumerate() {
                let identity = identity(event, &params.activity.0).map_err(|key| {
                    ProjectionError::MissingAttribute {
                        event: event_id,
                        trace,
                        position,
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

    /// Returns the sequence of activities of a variant as labels.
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
        let log = log(&[
            &[("a", Some("complete"))],
            &[("a", Some("complete")), ("b", None)],
        ]);
        let err = SimpleLog::build(
            &log,
            ProjectionParams::new(ActivityKey::new(["lifecycle:transition"])),
        )
        .unwrap_err();
        // The id counts over the whole log, the position within the trace.
        assert_eq!(
            err,
            ProjectionError::MissingAttribute {
                event: EventId(2),
                trace: TraceIdx(1),
                position: 1,
                key: "lifecycle:transition".into()
            }
        );
        assert_eq!(
            err.to_string(),
            "trace 1, event 1: no attribute `lifecycle:transition`, which the activity key requires"
        );
    }
}
