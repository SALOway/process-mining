# 0002. Terminology: trace, not case; variant as a class of traces

- Status: accepted
- Date: 2026-11-26

## Context

The book models a *case* that has a *trace* (Definition 5.3). XES has only the 
trace, which carries the case's attributes and its events. The author's early notes 
used both words, and an early draft of the design called "the sequence of 
activities of a trace" a *variant*. In practice, a variant means something more 
abstract: the sequence of activities that several traces have in common.

## Decision

- The unit of one case is called **trace**, as in XES. It carries its own 
  attributes and its events. There is no `Case` type.
- A **sequence of activities** σ (the book's *simple trace*) is a trace with every 
  event replaced by its activity.
- A **variant** is a σ together with all traces that have it. It is an abstraction 
  over traces: it forgets the events, depends on the activity key, and therefore 
  lives in the projection, never in the log.
- An **activity** is the class of an event under the activity key.

## Consequences

- Code and documentation use these terms consistently: `log::Trace`, 
  `projection::Variant`, `projection::ActivityId`. The [glossary](../glossary.md) 
  is the reference.
- "Case" still appears where it is the natural word for the real-world thing (an 
  order, a claim), and in "case key".

## Alternatives considered

- **A separate `Case` type wrapping a trace.** Closer to the book, but XES has no 
  such element, and the wrapper would add nothing the trace does not already carry.
- **Calling a single trace's activity sequence a variant.** Rejected as confusing: 
  a variant is by its nature shared by traces.
