# 0001. The core is a layered library

- Status: accepted
- Date: 2026-11-26

## Context

The project prepares a bachelor's thesis in software engineering, so the system is 
what gets assessed. The core will be used by a Rust server and by a web interface 
for analysis workflows, written in another language. The book's three types of use 
cases (Sect. 11.2) all have to be served eventually: ad-hoc analysis by experts, 
repeated analyses composed as workflows, and standard views. Modularity in the 
spirit of ProM is a goal, but Rust has no stable ABI for dynamically loaded plugins.

## Decision

- The core is a Rust library. Server and interface are separate applications that 
  depend on it.
- The library is layered, with dependencies pointing downwards only: the event log 
  at the bottom, projections and process models above it, algorithms on top, import 
  at the side.
- Every algorithm takes the canonical event log plus explicit parameters and builds 
  the projection it needs itself. All algorithms thus share one kind of input, 
  which is what a workflow engine needs.
- Computational models (a Petri net, a replay result) are separate from 
  presentation (layout, place names, JSON for the interface).
- Planned: two API layers. Typed functions such as `alpha::discover` for direct use 
  (type 1), and a uniform module contract (descriptor with typed ports and 
  parameters, a `run` function over a closed set of data kinds) with a static 
  registry for workflows (type 2). Modules are linked statically but used only 
  through the registry, as if they were plugins.

## Consequences

- The layers map onto the three types of use cases, each built on the one below 
  without changing it.
- Adding a module will mean adding code and one registration line, not changing the 
  server.
- The set of data kinds passed between modules starts closed; opening it later 
  affects only the contract layer, not the algorithms.

## Alternatives considered

- **Algorithms take their projection directly** (for example a simple event log). 
  Simpler per algorithm, but every algorithm would want a different input, and a 
  workflow could not connect them uniformly.
- **Dynamic plugins** through a C interface or WebAssembly. Possible, but a project 
  of its own, and not needed to show modularity.
- **An open type system** (`dyn Any` plus a type registry) from the start. More 
  flexible, but complex and without compile-time checks, for no benefit in the MVP.
