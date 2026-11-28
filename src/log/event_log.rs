use std::ops::Range;

use thiserror::Error;

use super::attributes::{AttributeValue, Attributes, DuplicateKey, Key};
use super::classifier::Classifiers;

/// Global position of an event in the log. Stable for the lifetime of the log,
/// because the log is immutable once built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(pub u32);

/// Index of a trace in the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TraceIdx(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub attributes: Attributes,
}

/// A trace: attributes plus a contiguous range of events in the log's arena.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trace {
    pub attributes: Attributes,
    events: Range<u32>,
}

impl Trace {
    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

/// XES extension declaration (name, attribute prefix, definition URI).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extension {
    pub name: String,
    pub prefix: String,
    pub uri: String,
}

/// Global attribute declarations. Default values are only used when a trace or
/// event has to be *created*, never as a fallback when reading.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Globals {
    pub trace: Attributes,
    pub event: Attributes,
}

/// Log-level data that is not traces or events.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogHeader {
    pub attributes: Attributes,
    pub extensions: Vec<Extension>,
    pub globals: Globals,
    pub classifiers: Classifiers,
}

/// Analytical event log: traces of events. Immutable once built.
///
/// All events live in one array ("arena"), trace after trace; a trace is a
/// contiguous range in it. The arena exists to give every event a global
/// [`EventId`] that projections and algorithms can refer back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventLog {
    pub header: LogHeader,
    events: Vec<Event>,
    traces: Vec<Trace>,
}

impl EventLog {
    pub fn event(&self, id: EventId) -> &Event {
        &self.events[id.0 as usize]
    }

    pub fn trace(&self, idx: TraceIdx) -> &Trace {
        &self.traces[idx.0 as usize]
    }

    pub fn traces(&self) -> impl Iterator<Item = (TraceIdx, &Trace)> {
        self.traces
            .iter()
            .enumerate()
            .map(|(i, t)| (TraceIdx(i as u32), t))
    }

    pub fn trace_events(&self, idx: TraceIdx) -> impl Iterator<Item = (EventId, &Event)> {
        let range = self.trace(idx).events.clone();
        range.map(|i| (EventId(i), &self.events[i as usize]))
    }

    pub fn trace_count(&self) -> usize {
        self.traces.len()
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }
}

/// Where in the log a build error happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    Trace(TraceIdx),
    /// `position` is the 0-based position of the event inside its trace.
    Event {
        trace: TraceIdx,
        position: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BuildError {
    #[error("{location:?}: {source}")]
    DuplicateKey {
        location: Location,
        source: DuplicateKey,
    },
    #[error("an event can only be added to an open trace")]
    NoOpenTrace,
    #[error("the previous trace is still open")]
    TraceAlreadyOpen,
    #[error("the last trace was not closed")]
    TraceStillOpen,
}

/// The only way to create an [`EventLog`]. Guarantees the arena invariants:
/// event ids in insertion order, traces as contiguous ranges, and every event
/// inside a trace (events outside traces cannot exist in the log).
#[derive(Debug, Default)]
pub struct EventLogBuilder {
    header: LogHeader,
    events: Vec<Event>,
    traces: Vec<Trace>,
    open: Option<(TraceIdx, u32)>, // (trace, index of its first event)
}

impl EventLogBuilder {
    pub fn new(header: LogHeader) -> Self {
        Self {
            header,
            ..Self::default()
        }
    }

    pub fn begin_trace(
        &mut self,
        attributes: Vec<(Key, AttributeValue)>,
    ) -> Result<TraceIdx, BuildError> {
        if self.open.is_some() {
            return Err(BuildError::TraceAlreadyOpen);
        }
        let idx = TraceIdx(self.traces.len() as u32);
        let attributes =
            Attributes::try_from(attributes).map_err(|source| BuildError::DuplicateKey {
                location: Location::Trace(idx),
                source,
            })?;
        let start = self.events.len() as u32;
        self.traces.push(Trace {
            attributes,
            events: start..start,
        });
        self.open = Some((idx, start));
        Ok(idx)
    }

    pub fn push_event(
        &mut self,
        attributes: Vec<(Key, AttributeValue)>,
    ) -> Result<EventId, BuildError> {
        let (trace, start) = self.open.ok_or(BuildError::NoOpenTrace)?;
        let id = self.events.len() as u32;
        let attributes =
            Attributes::try_from(attributes).map_err(|source| BuildError::DuplicateKey {
                location: Location::Event {
                    trace,
                    position: id - start,
                },
                source,
            })?;
        self.events.push(Event { attributes });
        self.traces[trace.0 as usize].events.end = id + 1;
        Ok(EventId(id))
    }

    pub fn end_trace(&mut self) -> Result<(), BuildError> {
        self.open.take().map(|_| ()).ok_or(BuildError::NoOpenTrace)
    }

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
