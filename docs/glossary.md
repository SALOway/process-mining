# Glossary

Terms as they are used in this project, in alphabetical order. Where a term has a 
type in the code, the type is named. "The book" is van der Aalst, 
*Process Mining: Data Science in Action*, 2nd ed.

**Accepting Petri net.** A labelled Petri net with an initial marking (where a case 
starts) and a final marking (where it ends). The form in which a model is passed 
from discovery to conformance checking. `petri::AcceptingPetriNet`.

**Activity.** The class of an event under the activity key, such as "Pay" or 
"Pay+complete". Transitions of a discovered model are labelled with activities. 
`projection::ActivityId`, with its name in `projection::ActivityDictionary`.

**Activity key.** The attributes whose values form an event's activity, for example 
`[concept:name]` or `[concept:name, lifecycle:transition]`. The analyst always 
chooses it explicitly; there is no default. The book calls this a classifier 
(Definition 5.2). `projection::ActivityKey`.

**Analytical model.** The in-memory model the algorithms work on: an `EventLog` of 
traces only. Contrast with the *transport model*.

**Arc.** A directed connection in a Petri net, always between a place and a 
transition. `petri::Arc`.

**Arena.** The single vector in which an `EventLog` stores all events, trace after 
trace. A trace is a contiguous range of it.

**Attribute.** A key and a value describing a log, a trace or an event, such as 
`time:timestamp` = 2026-01-01T10:00:00Z. Keys are unique within one component. 
`log::Attributes`, `log::AttributeValue`.

**Case.** One execution of a process: an order, a claim, a patient visit. The book 
models a case that *has* a trace; this project, like XES, has only the trace. There 
is no `Case` type.

**Case key.** The attributes whose values decide which events belong to the same 
trace, such as `[trace:concept:name]`. A parameter of the import, not of the 
analysis. `io::csv::CsvImport::case_key`.

**Case notion.** The choice of what counts as a case in the data: the order, the 
order line, the delivery. Different choices give different event logs from the same 
data. Part of forming an event log, done before the data reaches the library; in 
the import it shows up as the case key.

**Causality (a → b).** a is sometimes directly followed by b, and b never directly 
by a. One of the four footprint relations.

**Choice (a # b).** Neither a directly follows b nor the other way round. a # a 
means a never follows itself.

**Classifier.** In XES, a named list of attribute keys whose values give an event 
(*event classifier*) or a trace (*trace classifier*) an identity. Here classifiers 
read from a file are metadata only. `log::EventClassifier`, `log::TraceClassifier`. 
See also *activity key* and [xes/classifiers.md](xes/classifiers.md).

**Directly follows (a > b).** In some trace, b comes right after a. The only thing 
the alpha miner looks at.

**ETL.** Extract, transform, load: getting from raw records in source systems to an 
event log. Outside the library's MVP 
([decision 0012](decisions/0012-event-log-formation-out-of-scope.md)).

**Event.** In this project, an event in the sense of process mining: one thing that 
happened in one case, with an activity and a place in the order of its case, 
described by its attributes. Records that source systems call events (audit 
entries, log lines, messages) usually do not meet this yet; see 
[theory/event-logs.md](theory/event-logs.md). `log::Event`, addressed by 
`log::EventId`.

**Event log.** A collection of traces. In this project an `EventLog` holds traces 
only and is immutable once built. `log::EventLog`, built by `log::EventLogBuilder`.

**Footprint.** The matrix of relations (→, ←, ‖, #) between all pairs of activities 
of a log (Table 6.1 of the book).

**Global attribute.** An attribute that XES declares present on every trace or 
every event of a log, with a default value used only when a trace or event has to 
be created. `log::Globals`.

**Identity.** The tuple of values that a key (an activity key or a classifier) 
gives an event. Compared as a tuple; shown with the values joined by `+`. 
`projection::Identity`.

**Implicit place.** A place that can be removed without changing the behaviour of a 
net. The alpha miner may produce them (log L6 of the book).

**Import.** The step that turns external data into an `EventLog`. It forms the 
traces and returns the orphans. `io::ImportResult`.

**List attribute.** An XES attribute whose value is an ordered sequence of 
attributes, which may repeat keys. The only composite value type. Not to be 
confused with a nested attribute.

**Marking.** How many tokens each place holds; the state of a Petri net. 
`petri::Marking`.

**Multiplicity.** How many traces follow a given sequence of activities, written 
L(σ) in the book. `projection::Variant::multiplicity`.

**Nested attribute.** In XES, an attribute that describes another attribute, as the 
attributes of an event describe the event; for example the currency of an amount. 
Optional for tools; this library drops them with a warning. Not to be confused with 
the elements of a list attribute.

**Order key.** The attribute by which the events of a trace are ordered during 
import, usually a timestamp. Optional; without it, the order of the source is kept. 
`io::csv::CsvImport::order_key`.

**Orphan.** An event that the import could not assign to any trace: a CSV row 
without a case key value, or an event outside traces in an XES file. Orphans never 
enter the log; they are returned in `ImportResult::orphans` with one aggregated 
warning, as a hint that the import parameters may be wrong.

**Parallel (a ‖ b).** a sometimes directly follows b and b sometimes directly 
follows a.

**Petri net.** A process model of places, transitions and arcs (Definition 3.2). A 
*labelled* Petri net also maps each transition to an activity or to τ (Definition 
3.4). `petri::PetriNet`.

**Place.** A node of a Petri net that holds tokens; a condition between steps. 
`petri::PlaceId`.

**Projection.** A simplified view of a log that an algorithm builds for itself, 
such as the simple event log. It keeps references back to the log. 
`projection::SimpleLog`.

**Silent transition (τ).** A transition that leaves no event in the log. 
`petri::Transition` with `label: None`.

**Simple event log.** A multiset of sequences of activities, L ∈ B(A*) (Definition 
5.4), for example [⟨a, b, c, d⟩³, ⟨a, e, d⟩]. `projection::SimpleLog`.

**Simple trace, sequence of activities (σ).** A trace with every event replaced by 
its activity, such as ⟨a, b, c, d⟩.

**Soundness.** A workflow net is sound if every case can always complete, completes 
cleanly, and every transition can fire in some run (Definition 3.7).

**Stream.** In XES, a log that contains events but no traces.

**Token.** A mark in a place. Firing a transition consumes a token from each input 
place and produces one in each output place.

**Trace.** The events of one case, in order, with the trace's own attributes. A 
trace is concrete data. `log::Trace`, addressed by `log::TraceIdx`.

**`trace:` prefix.** Marks a column of an event table that describes the trace, not 
the event: `trace:concept:name` becomes the trace's `concept:name`, the case id. 
Adapted from PM4Py's `case:` 
([decision 0013](decisions/0013-trace-columns-prefix.md)).

**Transition.** A node of a Petri net that represents a step of the process. 
`petri::TransitionId`.

**Transport model.** The model of the exchange format, XES, with everything the 
standard allows (events outside traces, classifiers, globals). Handled by import 
and export; see [decision 0007](decisions/0007-transport-and-analytical-models.md).

**Variant.** The set of traces that share the same sequence of activities σ under a 
given activity key, together with σ. An abstraction over traces, not a trace: it 
depends on the activity key and lives in the projection. `projection::Variant`.

**Workflow net (WF-net).** A Petri net with one source place, one sink place, and 
every node on a path between them (Definition 3.6).

**XES.** eXtensible Event Stream, IEEE 1849-2016: the standard exchange format for 
event logs. See [xes/standard.md](xes/standard.md).

**X_L, Y_L.** In the alpha miner, X_L is the set of all valid place candidates (A, 
B) and Y_L the maximal ones; each pair in Y_L becomes a place. See 
[theory/alpha-miner.md](theory/alpha-miner.md).
