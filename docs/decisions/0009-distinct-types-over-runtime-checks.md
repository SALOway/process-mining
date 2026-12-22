# 0009. Distinct types over checks at run time

- Status: accepted
- Date: 2026-11-28
- Builds on: [0004](0004-log-created-only-by-builder.md)

## Context

Several things in the model have the same shape but must not be mixed up. The 
standard defines exactly two kinds of classifiers, event classifiers and trace 
classifiers; both are a name and a list of keys, but every place that uses one 
needs a specific kind (distributing XES events outside traces would need one of 
each). Places and transitions of a Petri net are both numbered nodes, but an arc 
must connect a place with a transition. Traces, events and activities are all 
referred to by index.

A rule like that can be enforced in two ways: by the compiler, so that a wrong use 
does not compile, or at run time, by a check and an error branch at every use. 
[0004](0004-log-created-only-by-builder.md) already chose the first way for the 
invariants of the log: private fields and a checked constructor.

## Decision

- Things that share a shape but differ in meaning get distinct types, not one type 
  with a "kind" field, wherever mixing them up is a plausible mistake:
  - `EventClassifier` and `TraceClassifier`, both wrapping 
    `ClassifierDef { name, keys }`, kept in `Classifiers { event, trace }` the way 
    the standard splits global attributes;
  - `PlaceId` and `TransitionId`, and an `Arc` that can only lead from a place to a 
    transition or from a transition to a place;
  - `TraceIdx`, `EventId` and `ActivityId` as separate index types.
- A value that must satisfy a rule has private fields and a constructor that checks 
  the rule, as the log and its attributes do.
- What depends on user data is still checked at run time and reported with a typed 
  error ([0003](0003-determinism-and-errors.md)). The types rule out mistakes in 
  the code, not in the data.
- The rule applies where a mix-up is plausible, not to every value: attribute keys, 
  for example, stay plain strings.

## Consequences

- Passing an event classifier where a trace classifier is expected, or drawing an 
  arc between two places, does not compile.
- Code that uses these types has no error branches for impossible cases, and they 
  need no tests.
- There are more small types, and conversions between them are explicit.
- Index types keep kinds apart, not values in range: an `EventId` of another log is 
  still an `EventId`. Accessing a log with such an id is a bug in the calling code.

## Alternatives considered

- **One struct with a "kind" field** (for classifiers: `Event` or `Trace`). 
  Expresses the closed set of kinds, but a wrong kind is detected only at run time, 
  by a check and an error branch.
- **An enum with one variant per kind** 
  (`enum Classifier { Event { .. }, Trace { .. } }`). The same guarantee as the 
  kind field: the variants have identical fields, so a `match` still needs an error 
  branch wherever one kind is expected.
- **Plain integers for all indices.** Less code, but nothing stops a trace index 
  from being used as an event index.
- **Distinct types for everything**, keys, names and labels included. Costs more 
  than it protects where a mix-up is unlikely.
