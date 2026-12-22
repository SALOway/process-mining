# Related work

This page compares the library with existing work. So far it covers one project, 
the closest one: another process mining library in Rust. It is the basis for the 
"analysis of analogues" part of the thesis.

## rust4pm

[rust4pm] (crate `process_mining`, developed since 2023) is a Rust library for 
process mining with XES and OCEL support. The comparison below is based on these 
files, read on 2026-11-26:

- `process_mining/src/core/event_data/case_centric/event_log_struct.rs`: the event 
  log model;
- `process_mining/src/core/event_data/case_centric/xes/stream_xes.rs`: the XES 
  parser;
- `process_mining/src/core/event_data/case_centric/utils/activity_projection.rs`: 
  the activity projection.

The project may have changed since; the comparison describes what was read, not a 
judgement of the project.

### Summary

The two libraries end up with a similar *internal* model: a log of traces. The 
difference is at the boundary. rust4pm restricts XES to traces and drops what does 
not fit. This library keeps XES compliance at the boundary (import and export) and 
makes every loss explicit. In the terms of 
[decision 0007](decisions/0007-transport-and-analytical-models.md), rust4pm merges 
the transport model and the analytical model; this library separates them.

### Aspect by aspect

**Events outside traces.** rust4pm's parser warns "Invalid XES format: Event 
without trace" and drops the event. The standard allows such events, and a log with 
only events is a valid *stream*. This library returns them as orphans with one 
aggregated warning ([decision 0010](decisions/0010-orphans.md)).

**Who owns events.** In rust4pm a trace owns its events (`Vec<Event>`). Here the 
log owns all events in one arena and a trace is a range in it, which gives every 
event a global id that results can point back to 
([decision 0008](decisions/0008-event-arena-and-global-ids.md)).

**Attributes.** rust4pm uses a public `Vec<Attribute>` with linear lookup; adding 
an attribute does not check for an existing key. The standard requires unique keys 
per component. This library keeps the vector (it is the right structure for a 
handful of attributes) but behind a private field whose only constructor checks the 
keys ([decision 0004](decisions/0004-log-created-only-by-builder.md)).

**Defaults of global attributes.** rust4pm falls back to the global default value 
on every read of a missing attribute. The standard says the default is significant 
only when a trace or event is created, and must not be used otherwise. A silent 
fallback can hide missing data; this library uses defaults only on creation.

**Classifiers.** rust4pm has event classifiers only. A non-string value becomes an 
empty string in the identity, and values are joined with `+`, so `("a+b", "c")` and 
`("a", "b+c")` collide. This library has both kinds as distinct types and compares 
identities as tuples of typed values 
([decision 0009](decisions/0009-distinct-types-over-runtime-checks.md)).

**Mutability.** rust4pm's log has public, mutable fields and editing helpers. This 
library's log is created only by its builder and immutable once built 
([decisions 0004](decisions/0004-log-created-only-by-builder.md) and 
[0005](decisions/0005-projection-back-references.md)).

**Projection.** rust4pm's activity projection stores variants as 
`(Vec<usize>, u64)`: a sequence and a count, sorted by frequency. It cannot lead 
back to the traces. This library stores the traces of each variant, which 
conformance checking and enhancement need 
([decision 0005](decisions/0005-projection-back-references.md)).

**Missing activity.** rust4pm substitutes the label "No Activity". This library 
reports an error naming the event, because a made-up activity would appear in the 
discovered model.

**Unparsable values.** rust4pm stores a value it cannot parse as `None`, which 
hides the data error until much later. This library rejects such a value at import, 
with line and column 
([decision 0011](decisions/0011-values-and-unsupported-xes-features.md)).

### Worth borrowing

- Attribute value types built on `chrono` and `uuid`, as this library already does.
- `serde` together with `schemars`: JSON Schema derived from Rust types could 
  describe module parameters for the web interface instead of writing the schema by 
  hand.
- Streaming XES import that yields traces one by one, for logs that should not be 
  loaded at once. Not needed for the MVP.

### What rust4pm does that this library does not (yet)

From the repository layout on 2026-11-28 (module names, not a review of their code):

- XES import and export, and object-centric event logs (OCEL) as a separate model 
  with its own discovery and conformance checking;
- discovery: directly-follows graphs, the inductive miner and Alpha+++, a successor 
  of the alpha miner that handles cases the basic one cannot;
- conformance checking: token-based replay, alignments and precision;
- analysis helpers such as dotted charts and durations, and data frame integration.

These are differences in scope, not in design, and expected for a project that has 
been developed for years. They also show which parts of this library's plan 
(token-based replay first) are well-trodden ground to compare against later.

[rust4pm]: https://github.com/aarkue/rust4pm
