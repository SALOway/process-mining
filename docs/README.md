# Documentation

This folder explains what the library does, the theory it rests on and why it is 
built the way it is. Each document answers one kind of question.

- [vision.md](vision.md): why does the system exist, for whom, and what is in 
  scope? (draft)
- [name.md](name.md): what does the name Stezhka mean?
- [srs.md](srs.md): what exactly must the first release do? (draft)
- [glossary.md](glossary.md): what exactly does a term mean here?
- [theory/event-logs.md](theory/event-logs.md): what are an event log, a trace and 
  a variant?
- [theory/petri-nets.md](theory/petri-nets.md): what is the model the library 
  produces?
- [theory/alpha-miner.md](theory/alpha-miner.md): how does discovery work, and 
  where does it fail?
- [xes/standard.md](xes/standard.md): what does the XES standard require?
- [xes/classifiers.md](xes/classifiers.md): why are XES classifiers only metadata 
  here?
- [architecture.md](architecture.md): how is the library put together?
- [decisions/](decisions/README.md): why was it built this way?
- [related-work.md](related-work.md): how does it compare to existing work?

## Reading order

**New to process mining.** Read the theory first, in order: 
[event logs](theory/event-logs.md), [Petri nets](theory/petri-nets.md), 
[alpha miner](theory/alpha-miner.md). Keep the [glossary](glossary.md) open. Then 
[architecture](architecture.md) shows how the theory maps onto code.

**Contributing code.** [AGENTS.md](../AGENTS.md), the [vision](vision.md), then 
[architecture](architecture.md), then the [decision records](decisions/README.md) 
for the part you are about to change. The theory documents explain the test cases.

**Reading for the thesis.** The [vision](vision.md), 
[architecture](architecture.md), the [decision records](decisions/README.md) (each 
lists the alternatives that were rejected and why), [related work](related-work.md) 
and the [classifier analysis](xes/classifiers.md).

## Conventions

- "The book" is W. M. P. van der Aalst, *Process Mining: Data Science in Action*, 
  2nd ed., Springer, 2016. Definitions, sections and figures are cited by their 
  numbers in that edition.
- "The standard" is IEEE 1849-2016 (XES).
- Example logs are written as in the book: `[⟨a, b, c, d⟩³, ⟨a, e, d⟩]` is a log 
  with three traces ⟨a, b, c, d⟩ and one trace ⟨a, e, d⟩. In tests the same log is 
  `[("abcd", 3), ("aed", 1)]`.
- Statements about planned features are marked as such. Everything else describes 
  the code as it is.
