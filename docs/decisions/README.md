# Decision records

Each record describes one design decision: the situation that called for it, what 
was decided, what follows from it, and which alternatives were considered and why 
they were rejected. Together the records are a log: they show not only what the 
design is, but how it came to be.

## Rules

1. **A record never changes once it is accepted.** Not its context, its decision, 
   its consequences or its alternatives, and not its status line either. A decision 
   that turns out wrong or incomplete is changed by a new record.
2. **Records are numbered in the order they are decided.** Numbers are never reused 
   or reassigned.
3. **A record refers only to earlier records.** Later records did not exist when it 
   was written. Other documentation (architecture, theory, glossary) is living text 
   and may link to any record.
4. **A new record states its relation to earlier ones** in its header, with one of 
   these words:
   - `Supersedes: NNNN`: replaces that decision completely;
   - `Amends: NNNN`: changes part of it, and says which part;
   - `Builds on: NNNN`: adds to it without changing it.
5. **This index is the only place that looks forward.** It shows the current status 
   of every record and which later records supersede, amend or build on it. Update 
   it together with every new record.

To record a decision, copy the structure of an existing record (status, date, 
relations; context, decision, consequences, alternatives considered), give it the 
next number, and add it to the index below. A decision with several parts is split 
into subsections under Decision, as in [0014](0014-monorepo.md); the four top-level 
sections stay the same in every record.

Records 0001 to 0012 are the baseline. They were written together on 2026-11-28 
from decisions made between 2026-11-26 and that day, and are ordered so that each 
builds only on earlier ones. From 0013 on, every record is written when its 
decision is made.

The log holds architectural decisions only: those that are expensive to change 
later, reach beyond one module (a public contract, a data format, a dependency, a 
quality of the whole system, a boundary of the system), had real alternatives, and 
whose reasons cannot be read from the code. A decision inside one module goes to 
the documentation of that module or to `docs/theory/`; the reasons for the way the 
alpha miner is computed, for example, are in 
[theory/alpha-miner.md](../theory/alpha-miner.md).

## Records

|  No. | Decision                                                   | Status   |
| ---: | :--------------------------------------------------------- | :------- |
| 0001 | [The core is a layered library][0001]                      | accepted |
| 0002 | [Terminology: trace, not case; variants][0002]             | accepted |
| 0003 | [Determinism and error handling][0003]                     | accepted |
| 0004 | [The event log is created only by its builder][0004]       | accepted |
| 0005 | [Projections and results refer to the log by index][0005]  | accepted |
| 0006 | [Traces are formed at import; explicit activity key][0006] | accepted |
| 0007 | [Transport model and analytical model][0007]               | accepted |
| 0008 | [All events in one arena; an event id is one number][0008] | accepted |
| 0009 | [Distinct types over checks at run time][0009]             | accepted |
| 0010 | [Orphans are returned, not kept or dropped][0010]          | accepted |
| 0011 | [Attribute values, time, unsupported XES features][0011]   | accepted |
| 0012 | [Forming event logs is outside the MVP][0012]              | accepted |
| 0013 | [Trace columns use the `trace:` prefix][0013]              | accepted |
| 0014 | [One repository for the whole system][0014]                | accepted |

Later records that change or extend earlier ones:

- 0001 is built on by [0014][0014]: all parts of the system live in one repository.
- 0004 is built on by [0009][0009]: the same approach applied to the whole model.
- 0005 is built on by [0008][0008]: how the index of an event is formed.
- 0006 is amended by [0013][0013]: the trace gets the values of `trace:` columns, 
  not the values of the case key.

[0001]: 0001-library-core-with-layers.md
[0002]: 0002-terminology-trace-and-variant.md
[0003]: 0003-determinism-and-errors.md
[0004]: 0004-log-created-only-by-builder.md
[0005]: 0005-projection-back-references.md
[0006]: 0006-traces-formed-at-import.md
[0007]: 0007-transport-and-analytical-models.md
[0008]: 0008-event-arena-and-global-ids.md
[0009]: 0009-distinct-types-over-runtime-checks.md
[0010]: 0010-orphans.md
[0011]: 0011-values-and-unsupported-xes-features.md
[0012]: 0012-event-log-formation-out-of-scope.md
[0013]: 0013-trace-columns-prefix.md
[0014]: 0014-monorepo.md

## Deferred decisions

Questions that were raised and consciously postponed:

- **Protocol between server and web interface** (REST with JSON, WebSocket for long 
  tasks, or both). Outside the library, but it affects the shape of module 
  descriptors.
- **Log filters** as `EventLog → EventLog` transformations: planned for later, not 
  part of the MVP.
- **Details of conformance checking and enhancement**, such as annotating durations 
  as well as frequencies: decided after the migration to the current model.
- **Content outside the standard in XES files**, such as value types or elements 
  that some tools write: decided with the XES import, together with the open 
  question below.
- **Import from databases**: the direction is set (a SQL query plus the CSV 
  parameters), the design is not.

## Open questions

- How do other tools (ProM, PM4Py, Disco, Celonis and others) export XES? Do they 
  write events outside traces, and how do they encode the case? The answer decides 
  whether an opt-in step that distributes such events is worth building and how 
  ([0010](0010-orphans.md)).
