# Architecture

This document describes how the library is put together: its place in the wider 
system, the layers, the main types and the rules that hold across all of them. 
Planned parts are marked as such. The reasons behind the choices are in the 
[decision records](decisions/README.md).

## Context

The library is the core of a larger system. A Rust server will use it, and a web 
interface (not written in Rust) will let analysts compose analyses as workflows. 
Both are separate applications, developed in this repository next to the core 
([decision 0014](decisions/0014-monorepo.md)).

Upstream of the library is the formation of event logs from raw data: extracting, 
correlating, flattening and cleaning records from the systems where they live 
(ETL). That is a separate task of great complexity and outside the MVP 
([decision 0012](decisions/0012-event-log-formation-out-of-scope.md)); see 
[theory/event-logs.md](theory/event-logs.md) for why. The library's input is data 
that already forms an event log: a table with one event per row, or an XES file.

The book distinguishes three types of process mining use cases (Sect. 11.2, Fig. 
11.1). The system is layered to serve them in turn, each layer built on the 
previous one without changing it:

- **Type 1, ad hoc:** full freedom, deep knowledge needed, rarely repeated. Served 
  by the typed API of this library, called directly.
- **Type 2, repeated:** analyses composed of ready-made steps, configurable, 
  repeated now and then. Served by workflows over a uniform module contract 
  (planned).
- **Type 3, standard:** fixed views, used routinely. Served by predefined workflows 
  or reports on top of type 2 (future work).

## Data flow

```text
CSV file ──┐                     ┌──────────┐
XES file ──┼──► import ─────────►│ EventLog │  traces only, immutable
database ──┘    case key,        └────┬─────┘
 (planned)      order key             │
                   │                  ▼
                   │        SimpleLog::build  ◄── activity key
                   │                  │
                   │                  ▼
                   │        SimpleLog (variants)
                   │                  │
                   ▼                  ▼
          orphans + report     alpha::discover ──► AcceptingPetriNet
```

Traces are formed once, by the import. Everything after it works on those traces 
and never regroups them. The activity key is chosen per analysis and is cheap to 
change; the case key is not, because a different case key means different traces, 
that is, a new import.

## Layers and modules

Dependencies point downwards only. `log` and `petri` depend on nothing inside the 
crate.

| Module       | Role                       | Depends on             | State   |
| :----------- | :------------------------- | :--------------------- | :------ |
| `io`         | import: CSV now, XES later | log                    | partial |
| `alpha`      | discovery: alpha miner     | log, projection, petri | done    |
| `projection` | simple event log, variants | log                    | done    |
| `petri`      | Petri nets with markings   | nothing                | done    |
| `log`        | analytical event log       | nothing                | done    |

Today the code is one crate with modules. The planned workspace, with one crate per 
layer so that the compiler enforces the direction of dependencies, is described 
under [Repository layout](#repository-layout).

## The event log (`log`)

`EventLog` is the *analytical* model: traces and their events, nothing else. 
Compliance with the XES meta-model is handled at the boundary by import and export 
([decision 0007](decisions/0007-transport-and-analytical-models.md)).

- **Arena.** All events live in one vector, trace after trace. A `Trace` is a 
  contiguous range in it plus its own attributes. Every event has a global 
  `EventId`, every trace a `TraceIdx`; both stay valid because the log is immutable 
  ([decisions 0005](decisions/0005-projection-back-references.md) and 
  [0008](decisions/0008-event-arena-and-global-ids.md)).
- **Header.** `LogHeader` holds the log's own attributes, extensions, global 
  attribute declarations and classifiers. The CSV import leaves it empty; the XES 
  import will fill it.
- **Attributes.** `Attributes` is a vector behind a private field; its only 
  constructor, `TryFrom`, rejects duplicate keys 
  ([decision 0004](decisions/0004-log-created-only-by-builder.md)).
- **Construction.** `EventLogBuilder` is the only way to create a log. It assigns 
  event ids, keeps traces contiguous, accepts events only inside an open trace, and 
  reports duplicate keys with their location.
- **Classifiers.** `EventClassifier` and `TraceClassifier` are distinct types 
  grouped in `Classifiers { event, trace }`, mirroring `Globals { trace, event }`. 
  Distinct types make it impossible to pass one where the other is expected 
  ([decision 0009](decisions/0009-distinct-types-over-runtime-checks.md)). They are 
  metadata for export; the core never regroups traces by them 
  ([decision 0006](decisions/0006-traces-formed-at-import.md)).

## Import (`io`)

Every import returns an `ImportResult`:

- `log`: the `EventLog`, traces only;
- `orphans`: every event that could not be put into a trace, in full;
- `report`: warnings, among them at most one aggregated `Orphans` warning with 
  counts per reason.

Orphans most likely mean that the import parameters are wrong, so the analyst is 
told what was lost instead of the import guessing 
([decision 0010](decisions/0010-orphans.md)).

**CSV** (`io::csv::CsvImport`) is a full parse driven by explicit parameters:

- `columns`: CSV column (found by header name) → attribute key and value kind; 
  unmapped columns are ignored;
- `case_key`: one or more keys; rows with equal values form one trace, traces in 
  order of their first row; a row without a value for any of them is an orphan;
- `order_key`: optional; events in a trace are stable-sorted by it, so ties keep 
  the file order; events without a value go last and are counted in a 
  `MissingOrderValue` warning;
- an empty cell is an absent attribute; date-times are converted to UTC; a value 
  that cannot be parsed is an error with line and column;
- a key with the prefix `trace:` describes the trace: `trace:concept:name` becomes 
  the trace's `concept:name`, the case id as XES has it. Its value must be the same 
  in every row of the trace, or the import fails with line and column 
  ([decision 0013](decisions/0013-trace-columns-prefix.md)). The order key cannot 
  be such a key.

**XES** (planned) takes the traces of a file as they are and returns events outside 
traces as orphans; see [xes/classifiers.md](xes/classifiers.md). **Database** 
import (planned direction) will be a SQL query plus the same parameters as CSV.

## Projection (`projection`)

`SimpleLog::build(log, params)` turns every trace into a sequence of activities and 
groups equal sequences into variants:

- `ActivityKey`: the attributes that make up an activity. Always given explicitly; 
  an empty key is an error.
- `Identity`: the tuple of those values. Equality compares tuples; the `+`-joined 
  text is for display only.
- `ActivityDictionary`: identity ↔ `ActivityId`, ids in order of first appearance.
- `Variant`: the sequence σ and the `TraceIdx` of every trace that follows it 
  ([decision 0005](decisions/0005-projection-back-references.md)).
- `MissingPolicy`: what to do when an event lacks an attribute of the key. Only 
  `Error` exists so far; the error names the event.

Variants are sorted by multiplicity, then by sequence.

## Petri nets (`petri`)

`PetriNet` holds places, transitions and arcs with distinct id types; `add_arc` 
rejects ids that do not exist. Transition labels are strings (`None` for silent 
transitions). `AcceptingPetriNet` adds initial and final markings. See 
[theory/petri-nets.md](theory/petri-nets.md).

## Discovery (`alpha`)

`alpha::discover(log, params)` returns an `AcceptingPetriNet`. It builds the simple 
log, the footprint, the place candidates and the maximal ones, then the net. 
Errors: `EmptyLog`, `EmptyTrace`, and projection errors passed on. See 
[theory/alpha-miner.md](theory/alpha-miner.md) for the algorithm and its 
limitations.

## Rules across all layers

- **Errors.** One error `enum` per module, built with `thiserror`. Errors carry 
  their location (line and column, `EventId`, `TraceIdx`). Library code does not 
  panic on user data; `expect` is reserved for internal invariants and states the 
  reason ([decision 0003](decisions/0003-determinism-and-errors.md)).
- **Determinism.** The same input gives the same output. Hash-based collections are 
  fine inside an algorithm; whatever leaves it is sorted or stored in a `BTree` 
  collection. This is what makes results testable and cacheable.
- **Compile-time guarantees.** Where a mistake can be made impossible by a type, it 
  is: distinct id types, distinct classifier types, private fields with a checked 
  constructor.
- **Immutability.** A log is never modified after it is built. Filters and 
  transformations, when they come, produce a new log.
- **Time.** Date-times are stored in UTC 
  ([decision 0011](decisions/0011-values-and-unsupported-xes-features.md)).

## Repository layout

The repository is a monorepo for the whole system: the core, the server and the web 
interface ([decision 0014](decisions/0014-monorepo.md)). Today it holds only the 
core, as a single crate at the root:

```text
src/          the library: log, io, projection, petri, alpha
tests/        end-to-end tests on the example logs of the book
examples/     command-line example
data/         sample event logs
docs/         documentation and decision records
```

The target layout, reached step by step:

```text
crates/       Cargo workspace
  stezhka-log/  stezhka-projection/  stezhka-petri/  stezhka-alpha/
  stezhka-io/  stezhka-modules/
  stezhka-server/     the server
  stezhka/            facade that re-exports the core crates
web/          the web interface, with its own toolchain
docs/  data/  AGENTS.md  README.md
```

The steps, each a separate change that builds and passes its tests:

1. When work on the server starts: make the root a virtual workspace and move the 
   current crate, unchanged, to `crates/stezhka/`.
2. At the same time: add `crates/stezhka-server/` and `web/`, and filter continuous 
   integration by path.
3. With the server's first API: generate the API types for `web/` from Rust types 
   and check in CI that they are up to date.
4. When the layer boundaries have settled (after XES import and token-based replay 
   at the latest): split the core into the layer crates and keep `stezhka` as a 
   facade.

The rules do not change with the layout: dependencies point downwards, the core 
knows nothing of the server, and the interface talks to the server only through its 
API.

## Planned

In the order they are expected to come:

1. **XES import and export**, with the rules in [xes/](xes/standard.md).
2. **Conformance checking by token-based replay** (Sect. 8.2 of the book): replay 
   each variant on an `AcceptingPetriNet`, counting produced (p), consumed (c), 
   missing (m) and remaining (r) tokens; fitness = ½(1 − m/c) + ½(1 − r/p). The 
   result keeps the projection, so it leads back to traces and events.
3. **Enhancement**: annotate a model with how often each transition fired and each 
   arc was used, taken from the replay result.
4. **Module contract and registry** for workflows: next to the typed functions, a 
   uniform contract (a descriptor with typed inputs, outputs and parameters, and a 
   `run` function over a closed set of data kinds), with modules registered 
   statically in one place 
   ([decision 0001](decisions/0001-library-core-with-layers.md)).
5. **`serde` support** for all public data types, behind a feature flag, so the 
   server can store and send results.

Later, without a fixed order: log filters as `EventLog → EventLog` transformations, 
an opt-in step that distributes events outside traces of an XES file, import from 
databases, and an online mode with incomplete traces (`TracePrefix`).
