# 0006. Traces are formed at import; the activity key is explicit

- Status: accepted
- Date: 2026-11-28

## Context

Three keys decide what an analysis sees: the **case key** (which events form a 
trace), the **order key** (in which order) and the **activity key** (what an event 
is called). In XES, classifiers can redefine traces, which would make the server 
regroup data: expensive, ambiguous given the gaps in the standard 
([xes/classifiers.md](../xes/classifiers.md)), and destructive for trace-level 
aggregates. Renaming events inside existing traces, on the other hand, is cheap and 
loses nothing.

## Decision

- The case key and the order key are parameters of the import (and, later, of a 
  database query). The core never regroups traces.
- The activity key is a parameter of the analysis (`ProjectionParams`). It is 
  always an explicit choice: there is no default, and an empty key is an error.
- The CSV import forms traces in order of the first row of each case, stable-sorts 
  events by the order key (ties keep the file order, events without a value go last 
  with a warning), and gives each trace the values of the case key as attributes.

## Consequences

- A different view of the data, such as traces per resource instead of per order, 
  is a new import or query.
- Different activity keys, such as `[concept:name]` and 
  `[concept:name, lifecycle:transition]`, can be compared on the same log without 
  importing again.
- Supporting one explicit way is simpler than supporting a default plus overrides.

## Alternatives considered

- **A "case notion" parameter of the projection** that either takes the stored 
  traces or regroups events by classifiers. It was part of an earlier draft; 
  rejected for the reasons in the context.
- **A default activity key** (`concept:name`, or the first event classifier of an 
  XES file). Rejected because it hides a choice that changes the result, and a 
  wrong default is harder to notice than a missing parameter.
