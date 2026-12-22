# 0003. Determinism and error handling

- Status: accepted
- Date: 2026-11-26

## Context

Analyses will be composed into workflows, cached, compared and tested against known 
results. That only works if the same input always gives the same output. And the 
library will run inside a server that must not crash because of one malformed file.

## Decision

- **Determinism.** Hash-based collections may be used inside an algorithm; anything 
  that leaves it is sorted or kept in a `BTreeMap`/`BTreeSet`. Activity ids follow 
  the order of first appearance, variants are sorted by multiplicity and sequence, 
  the arcs of a net are kept sorted, places are added in a fixed order.
- **Errors.** Each module has its own error `enum`, built with `thiserror`. An 
  error says where the problem is: line and column for an import, `EventId` and 
  `TraceIdx` for a projection, `TraceIdx` for discovery.
- **No panics on user data.** `unwrap` and `expect` are used only for internal 
  invariants, and `expect` states the reason.

## Consequences

- Results can be compared byte for byte, cached and snapshot-tested. A test checks 
  that discovery gives the same net twice, even though hash sets inside it are 
  seeded randomly.
- Callers can match on error variants and show precise messages.

## Alternatives considered

- **Dynamic errors** (`Box<dyn Error>` or `anyhow` in the library). Shorter to 
  write, but callers could no longer tell errors apart.
- **Allowing any iteration order** and sorting only in tests. Cheaper, but every 
  consumer would have to remember to sort.
