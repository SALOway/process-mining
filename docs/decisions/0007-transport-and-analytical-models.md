# 0007. Transport model and analytical model

- Status: accepted
- Date: 2026-11-28

## Context

The XES meta-model allows more than traces: a log may hold events outside any trace 
(a log of such events alone is a *stream*), and classifiers can redefine which 
events form a trace. The standard was designed around desktop tools for which the 
file is the whole data set, regrouped in memory as needed.

The algorithms of the MVP (discovery, conformance checking, enhancement) are 
case-centric: they all rely on the order of events inside a case. An event without 
a trace has no predecessor and no successor, so they cannot use it.

A first version of the design mirrored the meta-model inside the library: events 
outside traces were kept at the end of the event arena, and projections could 
regroup events by classifiers. See the alternatives below.

## Decision

Two models are kept apart:

- the **transport model** is XES. Import and export follow the standard fully; this 
  is where compliance lives;
- the **analytical model** is `EventLog`: traces of events, and nothing else.

## Consequences

- The model the algorithms see is small and has no special cases.
- Whatever the analytical model cannot hold has to be handled at the boundary, by 
  the import: events outside traces, and classifiers that would regroup events. 
  Forming the traces already belongs to the import 
  ([0006](0006-traces-formed-at-import.md)).
- This separation is the main point of the comparison with rust4pm 
  ([related work](../related-work.md)): internally both hold traces only, but 
  rust4pm treats valid XES as invalid and drops events, while this library stays 
  compliant at the boundary and reports losses.
- Analyses that need no cases (event correlation, episode mining, event-level 
  statistics) would need a different input model, a stream of events; they are 
  outside the MVP.

## Alternatives considered

- **Mirror the XES meta-model** (the first version): events outside traces kept in 
  the log, traces derived by classifiers in the projection. Rejected because 
  algorithms cannot use such events, regrouping on the server is expensive and, 
  given the gaps in the standard, ambiguous, and trace-level aggregates (such as a 
  total cost) cannot survive regrouping.
- **Traces only, dropping everything else** (as rust4pm does). Rejected because 
  losses go unnoticed and valid input is treated as invalid.
