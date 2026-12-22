# 0013. Trace columns are marked with the `trace:` prefix

- Status: accepted
- Date: 2026-11-28
- Amends: [0006](0006-traces-formed-at-import.md)

## Context

A table of events has one row per event, so everything that describes the trace 
(the case id, the customer of an order, the region of a claim) is repeated in every 
row of that trace. The CSV import has to know which columns describe the trace and 
which describe the event.

Record [0006](0006-traces-formed-at-import.md) has the import give each trace the 
values of the case key as attributes and leave everything else on the events. This 
record amends that part. The examples used the key `case:id` for the case column. 
That key was invented: its prefix looks like an XES extension, but no extension 
`case` exists. In XES, the name of a case is the `concept:name` of its trace.

PM4Py solves the same problem in its flat tables with a prefix: `case:concept:name` 
is the case id, and `case:` marks trace attributes in general 
(`CASE_ATTRIBUTE_PREFIX` in `pm4py/util/constants.py`). This project calls the unit 
a trace ([0002](0002-terminology-trace-and-variant.md)).

## Decision

- A mapped key that starts with `trace:` describes the trace. The import stores its 
  value as a trace attribute under the key without the prefix: `trace:concept:name` 
  becomes the trace's `concept:name`, `trace:region` its `region`. It does not 
  appear on the events.
- Within one trace, such a value must be the same in every row that has it. 
  Different values are an import error with line and column; an empty cell is an 
  absent value, not a conflict.
- The usual case key is `[trace:concept:name]`. A case key without the prefix still 
  groups rows, but then its values stay on the events and the trace gets no 
  attribute from it.
- The order key cannot be a trace key: within a trace all its values would be equal.
- An orphan keeps all values of its row, trace columns included, under the keys as 
  mapped.
- Examples and tests use standard XES keys where one exists and neutral keys 
  without a prefix otherwise, so that no key pretends to be standard.

## Consequences

- The case id ends up where XES expects it, so the analytical log already has the 
  shape an XES export needs.
- Trace attributes are stored once instead of once per event.
- The analyst decides explicitly which columns belong to the trace. The import 
  checks that the decision is consistent with the data, but does not aggregate or 
  guess; computing trace attributes from events (such as a total cost) is still out 
  of scope ([0012](0012-event-log-formation-out-of-scope.md)).

## Alternatives considered

- **Copy only the case key to the trace**, as in 
  [0006](0006-traces-formed-at-import.md). Every other trace attribute stayed 
  repeated on the events, and the case id was stored under an invented key.
- **PM4Py's `case:` prefix as is.** Compatible with PM4Py tables, but at odds with 
  the terminology of this project, where there is no case type.
- **A separate list of trace columns in the parameters**, instead of a prefix. 
  Equally explicit, but the prefix keeps the information in the key itself, where 
  it also survives in orphans and is familiar from PM4Py.
- **Take the first value when rows disagree.** Silent, and it would hide data 
  errors.
