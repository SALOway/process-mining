# 0012. Forming event logs from raw data is outside the MVP

- Status: accepted
- Date: 2026-11-28

## Context

What systems call an event is usually not an event in the sense of process mining. 
Audit tables, application logs, message queues and timestamp columns record that 
something happened to some entity at some time. Process mining needs each event to 
belong to one process and exactly one case, to have an activity, and to be ordered 
within its case (Sect. 5.2 of the book).

Getting from raw records to such a log means extracting and scoping the data, 
choosing a case notion among several candidates, correlating records with cases 
across tables, flattening related tables, deriving activities, ordering events and 
cleaning the result (Sect. 5.1, 5.4 and 5.5). Sources are heterogeneous, and the 
right log depends on the question being asked. This is ETL, and it is a task of 
great complexity in its own right.

The author's sketch of an import pipeline has four stages: a source adapter reads 
the data, a source representation holds it, transformations (trace grouping, event 
ordering, trace and event filtering) shape it, and the event log is constructed at 
the end.

## Decision

The library does not form event logs from raw data. Its inputs already are event 
logs in a simple form:

- tables of events (CSV now, results of database queries later) in which every row 
  is one event and carries its case and its activity in columns;
- XES files.

From the pipeline above, the import implements only the narrowest form of the last 
stages: mapping columns to typed attributes, grouping rows into traces by an 
explicit case key, ordering them by an explicit order key, and building the log. 
Joining tables, correlating entities, choosing among case notions, deriving 
activities from several sources, deduplicating and cleaning are expected to happen 
before the data reaches the library. Filtering is planned later, as transformations 
of a finished log.

## Consequences

- The MVP concentrates on the analytical core, which is what the thesis is about.
- Analysts prepare their data upstream: with SQL views, scripts or dedicated ETL 
  tools. For database import, the query written by the analyst is where this 
  preparation happens.
- The boundary is visible: input that does not meet the assumption shows up as 
  orphans or as import errors, not as a silently wrong log 
  ([0010](0010-orphans.md)).
- An extraction component can become a separate project later, feeding this library 
  through the same import interface.

## Alternatives considered

- **Built-in ETL** (joins, a mapping language, entity correlation). A project of 
  its own; its complexity would dominate the work and blur the boundaries the 
  thesis is meant to show.
- **Heuristics that guess the case notion or the activity.** Rejected for the same 
  reason as default keys ([0006](0006-traces-formed-at-import.md)): a guess hides a 
  choice that changes the result.
- **An object-centric model** for events that belong to several cases at once. A 
  different model (OCEL); a possible direction after the MVP, not a replacement for 
  the case-centric core.
