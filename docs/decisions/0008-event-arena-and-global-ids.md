# 0008. All events in one arena; an event id is one number

- Status: accepted
- Date: 2026-11-28
- Builds on: [0005](0005-projection-back-references.md)

## Context

Since [0005](0005-projection-back-references.md), projections and results name 
traces and events by index. For a trace the index is simply its position in the 
log. For an event there is a choice: it can be numbered within its trace, as a pair 
(trace, position), or within the whole log, as one number. Which one is possible 
depends on how events are stored.

The order of events inside a trace must be kept, and since 
[0007](0007-transport-and-analytical-models.md) every event of the analytical log 
belongs to a trace. The layout was first sketched on 2026-11-26, with events 
outside traces stored at the end; this record states it as decided after 0007.

## Decision

- All events of a log are stored in one vector, the *arena*, trace after trace.
- A `Trace` holds its attributes and a contiguous range of the arena.
- An `EventId` is the position of an event in the arena; a `TraceIdx` the position 
  of a trace.
- `EventLogBuilder` is the only way to fill the arena; it keeps the ranges 
  contiguous and accepts events only inside an open trace.

## Consequences

- An event is named by a single number, whatever trace it belongs to.
- The events of a trace are a slice of the arena. They are read through the log 
  (`log.trace_events(idx)`), not through a field of the trace.
- An importer that has to add events to traces out of order (such as an opt-in 
  distribution of XES events outside traces) must collect each trace completely 
  before passing it to the builder.

## Alternatives considered

- **Each trace owns its events** (`Vec<Event>`, as in rust4pm), with an event 
  addressed as (trace, position). The simplest structure, but every reference to an 
  event has two parts to keep consistent and is twice the size.
- **Events outside traces at the end of the arena** (the first sketch). Not 
  compatible with [0007](0007-transport-and-analytical-models.md): the analytical 
  log holds traces only.
