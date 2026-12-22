# Event logs

This document starts where the data starts: with the records that information 
systems keep. It explains why those records are usually not yet an event log, what 
turns them into one, and which part of that the library does. Then it describes the 
event log itself, the *simple event log* that algorithms like the alpha miner work 
on, and how both map onto the code.

## "Event" means different things

Many systems record something they call an event. A typical form is a table that 
notes what happened, when, and to which entity:

```text
occurred_at          entity      entity_id  event_type
2026-01-05 09:00:12  order       91245      created
2026-01-05 09:00:13  order_line  112345     entered
2026-01-05 09:00:13  order_line  112346     entered
2026-01-06 14:20:05  payment     P-0771     captured
2026-01-07 10:02:41  delivery    882345     attempt_failed
2026-01-08 11:15:00  delivery    882345     delivered
```

Other forms are lines of an application log, messages on a queue, the change 
history of a database, or plain timestamp columns: an `orders` table with the 
columns `created`, `paid` and `completed` holds three events per row, although no 
row is an event (the book's example in Sect. 5.5).

All of these are events in their own systems. None of them is yet an event in the 
sense of process mining.

## What process mining needs from an event

Process mining looks at a process through its *cases*, the single executions of the 
process: one order, one insurance claim, one patient visit. For that, an event must 
satisfy more than "something happened at some time" (Sect. 5.2 of the book):

- it belongs to the process under study;
- it belongs to exactly one case;
- it has an activity, or attributes from which one can be derived;
- the events of one case can be put in order.

The case and the activity, together with an order, are the bare minimum.

The raw table above shows why this does not come for free:

- **Which entity is the case?** The order, the order line, the delivery and the 
  payment are all candidates. Each choice gives a different log, which answers a 
  different question (Sect. 5.5).
- **Correlation.** The payment refers to its order only through another table, and 
  the delivery refers to order lines, not to the order.
- **One event, several entities.** A delivery attempt concerns several order lines 
  at once. Putting it into one case loses the others; putting it into all of them 
  duplicates it.
- **Activities.** "entered" means one thing for an order line and another for a 
  support ticket; an activity often has to be composed from the event type and the 
  entity.
- **Sources and quality.** Real data is spread over many tables and systems, with 
  different keys, formats and clocks, and it has gaps and errors (Sect. 5.1 and 
  5.4).

## Forming an event log is a separate task

Getting from raw records to an event log means extracting the relevant data, 
scoping it to one process, choosing a case notion, correlating records with cases, 
flattening related tables, deriving activities, ordering events and cleaning the 
result. In data warehousing this is called ETL: extract, transform, load (Sect. 
5.1, Fig. 5.1). It is driven by the questions of the analysis, so the same data 
yields different logs for different questions.

This is a task of great complexity in its own right, and supporting it is outside 
the current MVP plan 
([decision 0012](../decisions/0012-event-log-formation-out-of-scope.md)). The 
library starts where an event log already exists in a simple form:

- **a table of events** (CSV now, a database query later) in which every row is one 
  event of the process and carries its case and its activity in columns. The import 
  maps the columns to attributes, groups the rows into traces by the case key and 
  orders them by the order key. It does not join tables, correlate entities or 
  clean data;
- **an XES file**, which is an event log by definition.

What the import cannot assign to a trace is not guessed: it is returned as 
*orphans*, with a warning ([decision 0010](../decisions/0010-orphans.md)). Data in 
which one event truly belongs to several cases at once, like the delivery attempt 
above, calls for object-centric event logs (OCEL), a different model that is also 
out of scope.

## What an event log is used for

The book distinguishes three types of process mining, all working on an event log 
(Sect. 2.2, Fig. 2.5):

- **Discovery**: build a process model from the log alone. The alpha miner of this 
  library is a discovery technique.
- **Conformance checking**: compare a model with a log of the same process and find 
  where they disagree. Planned here as token-based replay (Sect. 8.2).
- **Enhancement**: extend a model with what the log shows, such as frequencies or 
  durations. Planned here as frequency annotation.

## Events and attributes

In an event log, an *event* is one thing that happened in one case: "order 42 was 
paid at 10:05 by Olha". Everything we know about it is stored in *attributes*, 
named values (Definition 5.1 of the book). Four attributes are so common that the 
XES standard defines keys for them:

| Meaning                               | XES key                |
| :------------------------------------ | :--------------------- |
| activity (what happened)              | `concept:name`         |
| timestamp (when)                      | `time:timestamp`       |
| resource (who or what did it)         | `org:resource`         |
| transaction type (start, complete, …) | `lifecycle:transition` |

None of them is mandatory, and an event may carry any other attributes: cost, 
amount, department.

In the code, an event is `log::Event`, and its attributes are `log::Attributes`: a 
list of keys and values where every key occurs at most once. Values have the types 
the standard defines (string, date-time, integer, float, boolean, UUID, list); see 
`log::AttributeValue`.

## Cases and traces

The events of one case, ordered in time, form its *trace* (Definition 5.3). Two 
properties of a proper event log matter for the design:

- every event belongs to exactly one trace;
- traces contain at least one event.

A trace can also have attributes of its own: the customer of an order, the region 
of a claim.

The book speaks of a case that *has* a trace. XES, the exchange format, has only 
the trace, which carries both the attributes and the events. This library follows 
XES: the type is `log::Trace`, and there is no separate "case" type (see 
[decision 0002](../decisions/0002-terminology-trace-and-variant.md)).

An `EventLog` in this library contains traces only. Every event has a global 
`EventId`, every trace a `TraceIdx`, and both stay valid because the log never 
changes after it is built.

## Classifiers: which events count as the same

Every event in a log is unique. When two orders are both paid, the two payments are 
still different events: they happened at different times, in different cases, 
perhaps by different people, and each has its own identity. As records, no two 
events are the same.

A process, however, is described in terms of *kinds* of events: "after an order is 
paid, it is shipped". A model has one transition for paying, not one per payment. 
To discover it, the payment in order A and the payment in order B have to be 
recognised as the same step. Every analysis therefore has to decide which events 
count as the same: which attributes define the kind of an event, and which are only 
details of one occurrence.

That decision is a *classifier* (Definition 5.2): a rule that gives every event a 
name, so that events with equal names are treated as the same kind. The data does 
not dictate the rule; it is a choice, and several choices are legitimate.

Take the four events of one order, with all their attributes:

```text
event  activity  lifecycle  resource
e1     Accept    start      Olha
e2     Accept    complete   Olha
e3     Pay       complete   Olha
e4     Ship      complete   Petro
```

Three rules give the same four events three different sets of names:

```text
rule                  e1            e2               e3            e4
activity              Accept        Accept           Pay           Ship
activity + lifecycle  Accept+start  Accept+complete  Pay+complete  Ship+complete
resource              Olha          Olha             Olha          Petro
```

The choice changes the analysis. With the first rule the order is ⟨Accept, Accept, 
Pay, Ship⟩. With the second, the start and the completion of "Accept" become 
different steps. With the third, the order is ⟨Olha, Olha, Olha, Petro⟩: the 
analysis is no longer about what was done, but about who handed the work to whom.

The book takes the activity as the default classifier. This library has no default: 
the analyst always states which attributes form an event's name. That choice is the 
`projection::ActivityKey`, and the name it gives an event is its *activity* 
([decision 0006](../decisions/0006-traces-formed-at-import.md)). Classifiers 
declared inside an XES file are kept only as metadata; see 
[xes/classifiers.md](../xes/classifiers.md).

## The simple event log

Many algorithms, the alpha miner among them, ignore everything but the order of 
activities. For them the book defines the *simple event log* (Definitions 5.4 and 
5.5): apply the classifier to every event, keep the resulting sequence of 
activities per trace, and forget everything else. Such a sequence σ is a 
*simple trace*.

Different traces often produce the same sequence, so a simple event log is a 
*multiset* of sequences: a set in which each element has a count. The book writes 
counts as exponents. The log L1 used throughout the book is

```text
L1 = [⟨a, b, c, d⟩³, ⟨a, c, b, d⟩², ⟨a, e, d⟩]
```

six traces and 3·4 + 2·4 + 3 = 23 events. L1(σ) is how often σ occurs: L1(⟨a, c, b, 
d⟩) = 2. Formally L ∈ B(A*), the multisets over sequences of activities.

In the code, `projection::SimpleLog::build` performs this transformation for a 
given `ActivityKey`.

## Variants

A *variant* is one distinct sequence σ together with the traces that follow it; its 
*multiplicity* is L(σ). The book does not define the term formally, but process 
mining tools use it widely, and so does this library.

A variant is not a trace. A trace is concrete: these events, with these attributes. 
A variant is an abstraction over traces: it forgets the events and keeps only their 
activities. It therefore depends on the activity key. The same log gives different 
variants under a different key, so variants live in the projection, never in the 
log.

`projection::Variant` stores σ and the indices of the traces that follow it, not 
just a count. The count is still there (`multiplicity()`), but the indices also 
lead back to every event, which conformance checking and enhancement need 
([decision 0005](../decisions/0005-projection-back-references.md)).

## From an event table to a simple log

A worked example with the CSV import, starting from a table that already is an 
event log: each row is one event of the ordering process, with its case and its 
activity.

```text
order_id  activity  lifecycle  time
A         Accept    start      2026-01-05 09:00
A         Accept    complete   2026-01-05 09:05
B         Accept    complete   2026-01-05 09:10
A         Pay       complete   2026-01-05 09:20
B         Pay       complete   2026-01-05 09:30
A         Ship      complete   2026-01-05 10:00
B         Cancel    complete   2026-01-05 10:05
C         Accept    complete   2026-01-05 11:00
C         Pay       complete   2026-01-05 11:10
C         Cancel    complete   2026-01-05 11:20
          Pay       complete   2026-01-05 11:30
```

1. **Import.** The CSV import does not know what the columns mean, so the analyst 
   says it: every column is mapped to an attribute key and a type.

   ```text
   column     attribute key         type
   order_id   trace:concept:name    string
   activity   concept:name          string
   lifecycle  lifecycle:transition  string
   time       time:timestamp        date-time, format %Y-%m-%d %H:%M
   ```

   The keys are free to choose; these are the standard XES keys from the table in 
   "Events and attributes" above, so other tools understand them. The prefix 
   `trace:` says that a column describes the trace rather than the event: its value 
   becomes an attribute of the trace, here `concept:name`, which is where XES keeps 
   the name of a case. The same key `concept:name` on the events holds their 
   activity. The convention is adapted from PM4Py, which writes `case:` 
   ([decision 0013](../decisions/0013-trace-columns-prefix.md)).

   In terms of these keys, the analyst also names the *case key*, 
   `[trace:concept:name]`, which decides which rows form one trace, and the 
   *order key*, `time:timestamp`, which orders the events inside it. Rows with the 
   same order id form a trace, sorted by time: A = 4 events, B = 3, C = 3. The last 
   row has no order id; it cannot be put into any trace and becomes an *orphan*. It 
   is returned separately, with a warning, instead of being silently dropped or 
   guessed ([decision 0010](../decisions/0010-orphans.md)).
2. **Projection** with the activity key `[concept:name]`, which names every event 
   by the value that came from the `activity` column:

   ```text
   A: ⟨Accept, Accept, Pay, Ship⟩
   B: ⟨Accept, Pay, Cancel⟩
   C: ⟨Accept, Pay, Cancel⟩
   ```

   Two variants: ⟨Accept, Accept, Pay, Ship⟩ with trace A, and ⟨Accept, Pay, 
   Cancel⟩ with traces B and C (multiplicity 2).
3. **Projection** with the key `[concept:name, lifecycle:transition]` turns trace A 
   into ⟨Accept+start, Accept+complete, Pay+complete, Ship+complete⟩. The log is 
   the same; only the analysis changed.

Changing the activity key is cheap: it renames events inside existing traces. 
Changing the case key means forming different traces, which is a new import 
([decision 0006](../decisions/0006-traces-formed-at-import.md)).

## Where this lives in the code

- `log::EventLog`, `log::Trace`, `log::Event`, `log::Attributes`: the event log.
- `log::EventLogBuilder`: the only way to create a log.
- `io::csv::CsvImport`: forms traces from rows; returns orphans.
- `projection::ActivityKey`: the classifier chosen by the analyst.
- `projection::SimpleLog`, `projection::Variant`: the simple event log.
