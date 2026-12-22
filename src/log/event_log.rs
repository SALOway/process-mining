use std::fmt;
use std::ops::Range;

use thiserror::Error;

use super::attributes::{AttributeValue, Attributes, DuplicateKey, Key};
use super::classifier::Classifiers;

/// The identifier of an event in an [`EventLog`].
///
/// Events are numbered from 0 across the whole log, trace after trace. An id
/// stays valid as long as the log exists, because a log does not change once
/// built. An id is meaningful only for the log it came from.
///
/// [`Display`](fmt::Display) writes the number, such as `3`.
// All index types of the crate hold a `usize`, the type Rust indexes with:
// using an id needs no conversion, and creating one cannot overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(pub usize);

impl fmt::Display for EventId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The index of a trace in an [`EventLog`].
///
/// Traces are numbered from 0 in the order they were added to the log. Like an
/// [`EventId`], an index is meaningful only for the log it came from.
///
/// [`Display`](fmt::Display) writes the number, such as `3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TraceIdx(pub usize);

impl fmt::Display for TraceIdx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// An event: something that happened in one case, such as an activity being
/// performed.
///
/// Everything known about an event is in its attributes, typically the activity
/// (`concept:name`), the time (`time:timestamp`) and the resource
/// (`org:resource`). The trace of an event is not one of them: it follows from
/// where the event is in the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The attributes of the event.
    pub attributes: Attributes,
}

/// A trace: the events of one case, in order, together with attributes of the
/// trace itself.
///
/// A trace does not hold its events; the log does. They are read with
/// [`EventLog::trace_events`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trace {
    /// The attributes of the trace, such as the case id in `concept:name`.
    pub attributes: Attributes,
    /// The positions of the trace's events in the log.
    // Plain numbers rather than `Range<EventId>`: a range is iterable only over
    // types that implement the unstable `Step` trait.
    events: Range<usize>,
}

impl Trace {
    /// Returns the number of events in the trace.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns `true` if the trace has no events.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

/// The declaration of an XES extension used by a log.
///
/// An extension gives a meaning to the attributes whose keys start with its
/// prefix: the Concept extension, for example, defines `concept:name`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extension {
    /// The name of the extension, such as `Concept`.
    pub name: String,
    /// The prefix of the keys the extension defines, such as `concept`.
    pub prefix: String,
    /// The URI of the definition of the extension.
    pub uri: String,
}

/// The global attributes declared by a log.
///
/// A global attribute is promised to be present on every trace or on every
/// event of the log. Its value is a default for the case that a trace or an
/// event has to be created without one; it never stands in for a missing value
/// when a log is read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Globals {
    /// The attributes promised on every trace, with their default values.
    pub trace: Attributes,
    /// The attributes promised on every event, with their default values.
    pub event: Attributes,
}

/// Everything a log holds besides its traces and events.
///
/// The CSV import leaves the header empty. The XES import will fill it from the
/// file, so that an export can write it back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogHeader {
    /// The attributes of the log itself, such as its name.
    pub attributes: Attributes,
    /// The XES extensions the log declares.
    pub extensions: Vec<Extension>,
    /// The global attributes the log declares.
    pub globals: Globals,
    /// The classifiers the log declares.
    pub classifiers: Classifiers,
}

/// An event log: the traces of a process, each an ordered sequence of events.
///
/// A log is created with an [`EventLogBuilder`] and does not change afterwards.
/// Traces are addressed by [`TraceIdx`], events by [`EventId`]; both stay valid
/// as long as the log exists.
///
/// Every event of a log belongs to exactly one trace. Events that an import
/// could not assign to a trace are not part of the log; see
/// [`ImportResult::orphans`](crate::io::ImportResult::orphans).
// All events are stored in one vector, the arena, trace after trace; a trace is
// a contiguous range of it. This gives every event a single global id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventLog {
    /// Everything the log holds besides its traces and events.
    pub header: LogHeader,
    events: Vec<Event>,
    traces: Vec<Trace>,
}

impl EventLog {
    /// Returns the event with the given id.
    ///
    /// # Panics
    ///
    /// Panics if the log has no event with this id.
    pub fn event(&self, id: EventId) -> &Event {
        &self.events[id.0]
    }

    /// Returns the trace with the given index.
    ///
    /// # Panics
    ///
    /// Panics if the log has no trace with this index.
    pub fn trace(&self, idx: TraceIdx) -> &Trace {
        &self.traces[idx.0]
    }

    /// Returns an iterator over the traces and their indices, in order.
    pub fn traces(&self) -> impl Iterator<Item = (TraceIdx, &Trace)> {
        self.traces
            .iter()
            .enumerate()
            .map(|(i, t)| (TraceIdx(i), t))
    }

    /// Returns an iterator over the events of a trace and their ids, in order.
    ///
    /// # Panics
    ///
    /// Panics if the log has no trace with this index.
    pub fn trace_events(&self, idx: TraceIdx) -> impl Iterator<Item = (EventId, &Event)> {
        let range = self.trace(idx).events.clone();
        range.map(|i| (EventId(i), &self.events[i]))
    }

    /// Returns the number of traces.
    pub fn trace_count(&self) -> usize {
        self.traces.len()
    }

    /// Returns the number of events, over all traces.
    pub fn event_count(&self) -> usize {
        self.events.len()
    }
}

/// The place in a log under construction where a [`BuildError`] occurred.
///
/// [`Display`](fmt::Display) writes a location as `trace 12` or
/// `trace 12, event 3`; both numbers count from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    /// A trace, by its index.
    Trace(TraceIdx),
    /// An event, by its trace and its position in the trace.
    ///
    /// The position is not an [`EventId`]: the event that caused the error is
    /// rejected and never gets an id.
    Event {
        /// The trace the event was added to.
        trace: TraceIdx,
        /// The position of the event in the trace, counted from 0.
        position: usize,
    },
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Location::Trace(trace) => write!(f, "trace {trace}"),
            Location::Event { trace, position } => write!(f, "trace {trace}, event {position}"),
        }
    }
}

/// The error returned by an [`EventLogBuilder`] when a log cannot be built.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BuildError {
    /// A key occurs twice among the attributes of a trace or an event.
    #[error("{location}: {source}")]
    DuplicateKey {
        /// The trace or event whose attributes repeat a key.
        location: Location,
        /// The repeated key.
        source: DuplicateKey,
    },
    /// An event was added, or a trace ended, while no trace was open.
    #[error("no trace is open")]
    NoOpenTrace,
    /// A trace was begun while the previous one was still open.
    #[error("the previous trace is still open")]
    TraceAlreadyOpen,
    /// The log was built while a trace was still open.
    #[error("the last trace was not closed")]
    TraceStillOpen,
}

/// A builder for an [`EventLog`], and the only way to create one.
///
/// Traces are added one at a time: [`begin_trace`](Self::begin_trace) opens a
/// trace, [`push_event`](Self::push_event) appends events to it, and
/// [`end_trace`](Self::end_trace) closes it. Once the last trace is closed,
/// [`build`](Self::build) returns the log. Every event goes to the trace that is
/// open when it is added, so a log built this way has no events outside traces.
///
/// The builder checks every rule a log has to satisfy and reports a violation as
/// a [`BuildError`]. If `begin_trace`, `push_event` or `end_trace` returns an
/// error, the builder is left unchanged.
///
/// # Examples
///
/// ```
/// use stezhka::log::{AttributeValue, EventLogBuilder, LogHeader};
///
/// let name = |s: &str| vec![("concept:name".to_string(), AttributeValue::String(s.into()))];
///
/// let mut builder = EventLogBuilder::new(LogHeader::default());
/// let trace = builder.begin_trace(name("order 1"))?;
/// builder.push_event(name("Accept"))?;
/// builder.push_event(name("Pay"))?;
/// builder.end_trace()?;
/// let log = builder.build()?;
///
/// assert_eq!(log.trace_count(), 1);
/// let activities: Vec<String> = log
///     .trace_events(trace)
///     .map(|(_, event)| event.attributes.get("concept:name").unwrap().to_string())
///     .collect();
/// assert_eq!(activities, ["Accept", "Pay"]);
/// # Ok::<(), stezhka::log::BuildError>(())
/// ```
#[derive(Debug, Default)]
pub struct EventLogBuilder {
    header: LogHeader,
    events: Vec<Event>,
    traces: Vec<Trace>,
    open: Option<(TraceIdx, usize)>, // (trace, position of its first event)
}

impl EventLogBuilder {
    /// Creates a builder for a log with the given header and no traces yet.
    pub fn new(header: LogHeader) -> Self {
        Self {
            header,
            ..Self::default()
        }
    }

    /// Opens a new trace with the given attributes and returns its index.
    ///
    /// Events added with [`push_event`](Self::push_event) go to this trace until
    /// [`end_trace`](Self::end_trace) closes it.
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::TraceAlreadyOpen`] if another trace is still open,
    /// and [`BuildError::DuplicateKey`] if a key occurs twice in `attributes`.
    pub fn begin_trace(
        &mut self,
        attributes: Vec<(Key, AttributeValue)>,
    ) -> Result<TraceIdx, BuildError> {
        if self.open.is_some() {
            return Err(BuildError::TraceAlreadyOpen);
        }
        let idx = TraceIdx(self.traces.len());
        let attributes =
            Attributes::try_from(attributes).map_err(|source| BuildError::DuplicateKey {
                location: Location::Trace(idx),
                source,
            })?;
        let start = self.events.len();
        self.traces.push(Trace {
            attributes,
            events: start..start,
        });
        self.open = Some((idx, start));
        Ok(idx)
    }

    /// Appends an event with the given attributes to the open trace and returns
    /// its id.
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::NoOpenTrace`] if no trace is open, and
    /// [`BuildError::DuplicateKey`] if a key occurs twice in `attributes`.
    pub fn push_event(
        &mut self,
        attributes: Vec<(Key, AttributeValue)>,
    ) -> Result<EventId, BuildError> {
        let (trace, start) = self.open.ok_or(BuildError::NoOpenTrace)?;
        let id = self.events.len();
        let attributes =
            Attributes::try_from(attributes).map_err(|source| BuildError::DuplicateKey {
                location: Location::Event {
                    trace,
                    position: id - start,
                },
                source,
            })?;
        self.events.push(Event { attributes });
        self.traces[trace.0].events.end = id + 1;
        Ok(EventId(id))
    }

    /// Closes the open trace.
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::NoOpenTrace`] if no trace is open.
    pub fn end_trace(&mut self) -> Result<(), BuildError> {
        self.open.take().map(|_| ()).ok_or(BuildError::NoOpenTrace)
    }

    /// Returns the finished log.
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::TraceStillOpen`] if the last trace was not closed.
    pub fn build(self) -> Result<EventLog, BuildError> {
        if self.open.is_some() {
            return Err(BuildError::TraceStillOpen);
        }
        Ok(EventLog {
            header: self.header,
            events: self.events,
            traces: self.traces,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(v: &str) -> Vec<(Key, AttributeValue)> {
        vec![(
            "concept:name".to_string(),
            AttributeValue::String(v.to_string()),
        )]
    }

    #[test]
    fn builds_traces_as_contiguous_ranges() {
        let mut b = EventLogBuilder::default();
        b.begin_trace(name("A")).unwrap();
        b.push_event(name("a")).unwrap();
        b.push_event(name("b")).unwrap();
        b.end_trace().unwrap();
        b.begin_trace(name("B")).unwrap();
        let id = b.push_event(name("c")).unwrap();
        b.end_trace().unwrap();
        let log = b.build().unwrap();

        assert_eq!(id, EventId(2));
        assert_eq!(log.trace_count(), 2);
        let second: Vec<EventId> = log.trace_events(TraceIdx(1)).map(|(id, _)| id).collect();
        assert_eq!(second, [EventId(2)]);
    }

    #[test]
    fn events_outside_traces_are_rejected() {
        let mut b = EventLogBuilder::default();
        assert_eq!(b.push_event(name("a")), Err(BuildError::NoOpenTrace));
    }

    #[test]
    fn duplicate_key_reports_its_location() {
        let mut b = EventLogBuilder::default();
        b.begin_trace(vec![]).unwrap();
        b.push_event(name("a")).unwrap();
        let mut attrs = name("b");
        attrs.extend(name("c"));
        let err = b.push_event(attrs).unwrap_err();
        assert!(matches!(
            err,
            BuildError::DuplicateKey {
                location: Location::Event {
                    trace: TraceIdx(0),
                    position: 1
                },
                ..
            }
        ));
        assert_eq!(
            err.to_string(),
            "trace 0, event 1: duplicate attribute key `concept:name`"
        );
    }

    #[test]
    fn open_trace_blocks_build() {
        let mut b = EventLogBuilder::default();
        b.begin_trace(vec![]).unwrap();
        assert_eq!(b.build().unwrap_err(), BuildError::TraceStillOpen);
    }

    #[test]
    fn empty_log_and_empty_trace_are_valid() {
        let log = EventLogBuilder::default().build().unwrap();
        assert_eq!((log.trace_count(), log.event_count()), (0, 0));

        let mut b = EventLogBuilder::default();
        let idx = b.begin_trace(vec![]).unwrap();
        b.end_trace().unwrap();
        let log = b.build().unwrap();
        assert!(log.trace(idx).is_empty());
        assert_eq!(log.trace_events(idx).count(), 0);
    }

    #[test]
    fn keeps_the_header_and_gives_access_by_id() {
        let header = LogHeader {
            attributes: Attributes::try_from(name("log")).unwrap(),
            ..LogHeader::default()
        };
        let mut b = EventLogBuilder::new(header.clone());
        b.begin_trace(name("A")).unwrap();
        let a = b.push_event(name("a")).unwrap();
        b.end_trace().unwrap();
        b.begin_trace(name("B")).unwrap();
        let c = b.push_event(name("c")).unwrap();
        b.end_trace().unwrap();
        let log = b.build().unwrap();

        assert_eq!(log.header, header);
        assert_eq!((a, c), (EventId(0), EventId(1)));
        assert_eq!(
            log.event(c).attributes.get("concept:name"),
            Some(&AttributeValue::String("c".into()))
        );
        let traces: Vec<(TraceIdx, String)> = log
            .traces()
            .map(|(i, t)| (i, t.attributes.get("concept:name").unwrap().to_string()))
            .collect();
        assert_eq!(
            traces,
            [
                (TraceIdx(0), "A".to_string()),
                (TraceIdx(1), "B".to_string())
            ]
        );
    }

    #[test]
    fn trace_lifecycle_errors() {
        let mut b = EventLogBuilder::default();
        assert_eq!(b.end_trace(), Err(BuildError::NoOpenTrace));
        b.begin_trace(vec![]).unwrap();
        assert_eq!(b.begin_trace(vec![]), Err(BuildError::TraceAlreadyOpen));
        b.end_trace().unwrap();
        assert_eq!(b.end_trace(), Err(BuildError::NoOpenTrace));
        assert_eq!(b.push_event(name("a")), Err(BuildError::NoOpenTrace));
    }

    #[test]
    fn rejected_trace_leaves_no_trace_behind() {
        let mut b = EventLogBuilder::default();
        let mut attrs = name("A");
        attrs.extend(name("B"));
        let err = b.begin_trace(attrs).unwrap_err();
        assert!(matches!(
            err,
            BuildError::DuplicateKey {
                location: Location::Trace(TraceIdx(0)),
                ..
            }
        ));
        assert_eq!(b.begin_trace(name("A")), Ok(TraceIdx(0)));
        b.end_trace().unwrap();
        assert_eq!(b.build().unwrap().trace_count(), 1);
    }

    #[test]
    fn rejected_event_leaves_the_trace_unchanged() {
        let mut b = EventLogBuilder::default();
        let trace = b.begin_trace(vec![]).unwrap();
        b.push_event(name("a")).unwrap();
        let mut bad = name("x");
        bad.extend(name("y"));
        assert!(b.push_event(bad).is_err());
        assert_eq!(b.push_event(name("b")), Ok(EventId(1)));
        b.end_trace().unwrap();
        assert_eq!(b.build().unwrap().trace(trace).len(), 2);
    }
}
