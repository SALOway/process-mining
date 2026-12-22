# 0004. The event log is created only by its builder

- Status: accepted
- Date: 2026-11-26

## Context

An event log has invariants. The standard requires attribute keys to be unique 
within a component, and the structure of the log fixes which events belong to which 
trace and in which order. Every algorithm reads logs. If any code could create a 
log, every reader would have to check the invariants again or trust a convention.

The data comes from users, so a violation is not a bug but an input error, and it 
has to be reported with its location rather than cause a panic 
([0003](0003-determinism-and-errors.md)).

## Decision

- `EventLog` has private fields. The only way to create one is `EventLogBuilder`.
- Every invariant of the log is checked in the builder, in one place. A later 
  decision that adds an invariant adds its check there.
- `Attributes` has private content too, and a single constructor, `TryFrom`, that 
  rejects duplicate keys. The builder calls it and adds the location to an error: 
  "trace 12, event 3: duplicate attribute key `concept:name`".
- How attributes and the log are represented inside is not part of this decision. 
  It is hidden behind the private fields and documented in the code.

## Consequences

- Code that reads a log never has to doubt its invariants.
- An importer cannot produce an invalid log; whatever it gets wrong is reported 
  with a location.
- The representation can change without touching any code that uses the log.

## Alternatives considered

- **Public fields and a convention** (as in rust4pm, where attributes are a public 
  `Vec` and adding one does not check for an existing key). Compact, but every 
  reader has to trust every writer.
- **Checks on use**: each algorithm checks what it needs. The same checks are 
  repeated, and errors surface far from their cause.
- **A validation function over a freely built log** (`log.validate()`). Easy to 
  forget, and the type does not say whether a log has been validated.
- **A separate `AttributesBuilder`** next to the log builder. A factory of 
  factories: it adds nothing over `TryFrom`, because an importer has all attributes 
  of an event at once, and the location of an error is added by the log builder 
  anyway.
