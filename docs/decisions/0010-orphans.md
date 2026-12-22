# 0010. Orphans are returned, not kept or dropped

- Status: accepted
- Date: 2026-11-28

## Context

Some events cannot be put into a trace: a CSV row without a value of the case key, 
or an event outside traces in an XES file. For the latter, the standard does not 
say unambiguously how to distribute it: which event classifier names the case is 
not defined, and two traces may share an identity. Most often such events mean that 
the analyst gave wrong import parameters. Since 
[0007](0007-transport-and-analytical-models.md), the analytical log holds traces 
only, so these events need a place outside it.

## Decision

- An **orphan** is an event that the import could not assign to any trace.
- Orphans never enter the `EventLog`. They are returned in full in 
  `ImportResult::orphans`.
- The report carries **one** aggregated `Orphans` warning with the counts per 
  reason (`free_events` for XES, `no_case_value` for CSV), not one message per 
  event.
- The import does not fail because of orphans.
- The XES import does not distribute events outside traces at all: an ambiguous 
  file is a defect of the transport layer (whoever produced the file), not 
  something the library repairs with extra parameters.
- Later, an explicit opt-in step may distribute such events by a trace classifier 
  and an event classifier ([0009](0009-distinct-types-over-runtime-checks.md)) 
  chosen by the analyst, following the rule of the standard (one matching trace: 
  append; none: new trace; several: stays an orphan). Before building it, it has to 
  be checked how other tools export XES; this is an open question.

## Consequences

- Nothing is lost silently, and nothing is guessed.
- The analyst sees what was lost and can fix the parameters or the source.
- Algorithms never have to deal with events without a trace.

## Alternatives considered

- **Keep orphans in the log**, at the end of the arena. Rejected: case-centric 
  algorithms cannot use them, and they are a biased remainder of a failed grouping, 
  not a meaningful set of events.
- **Analyse orphans as case-less data.** Analyses without cases exist (event 
  correlation, episode mining, event-level statistics), but they need a whole log 
  without cases, not the leftovers of one grouping.
- **Drop them with a warning per event**, or treat valid XES as invalid (rust4pm). 
  Either silent in effect or too noisy to read.
- **Fail the import.** One bad row would block a whole analysis.
- **Distribute free events with import parameters.** Rejected for the MVP: it moves 
  the repair of a transport defect into the library.
