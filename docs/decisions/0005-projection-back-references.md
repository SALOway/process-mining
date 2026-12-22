# 0005. Projections and results refer back to the log by index

- Status: accepted
- Date: 2026-11-26

## Context

The simple event log of the book is a multiset: each sequence of activities with a 
count. That is all discovery needs. Conformance checking and enhancement need more: 
which traces deviated, which events an arc or a duration was measured on. A 
question from the author's early notes: how can a model built from the simple log 
be related back to the log?

The question is what anything computed from a log keeps of it: a copy of the data, 
a reference into it, a count or an index. How events are stored is a separate 
question.

## Decision

- A log is not changed once it is built. A step that would change it produces a new 
  log.
- Everything derived from a log (projections now, results of analyses later) refers 
  to its traces and events by index into that log: an index of a trace, an index of 
  an event. It holds neither copies of the data nor Rust references into it.
- A `Variant` stores its sequence σ and the indices of all traces that follow it. 
  The multiplicity is the length of that list.

This record fixes only that a trace and an event can be named by an index, not how 
the index is formed.

## Consequences

- A result computed once per variant (such as a replay) can be spread to all its 
  traces, and from there to their events.
- Derived data can be stored, cached, serialized and passed between steps of a 
  workflow on its own. It is meaningful only together with the log it came from.
- The indices stay valid as long as the log exists, because the log does not change.
- A variant costs memory in proportion to its traces, not one number.

## Alternatives considered

- **A count per variant** (as in rust4pm). Smaller, but the way back to the log is 
  lost: to name the deviating traces, conformance checking would have to replay the 
  whole log again.
- **Rust references into the log** (`&'a EventLog`, `&'a Trace`). No indices 
  needed, but lifetimes spread into every type that holds a projection or a result, 
  and such values cannot be stored or sent easily.
- **Copies of traces or events in results.** Self-contained, but the data is 
  duplicated and identity is lost: two equal events can no longer be told apart.
- **A mutable log.** Filters could work in place, but every index held anywhere 
  could become wrong after any change.
