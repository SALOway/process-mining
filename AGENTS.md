# AGENTS.md

Guidance for AI coding agents working in this repository. Humans are welcome to 
read it too: it is the shortest summary of how the project works and what must not 
be broken.

## What this project is

A process mining core library in Rust, written as groundwork for a bachelor's 
thesis in software engineering. It reads event data, forms traces, and discovers 
process models (Petri nets) with the alpha miner. Conformance checking and 
enhancement come next. The library is meant to be consumed by a Rust server and a 
web GUI for analysis workflows. Both will live in this repository as well, under 
`crates/stezhka-server/` and `web/` 
([decision 0014](docs/decisions/0014-monorepo.md)); until work on them starts, the 
repository holds the core only.

The thesis is judged on the system, not on new algorithms. Prefer clear boundaries, 
explicit contracts and small, well-justified types over clever code.

## Read first

1. [README.md](README.md): status and quick start.
2. [docs/vision.md](docs/vision.md): goals, users, scope, constraints (draft). A 
   design change should serve something named there.
3. [docs/srs.md](docs/srs.md): the software requirements of the first release 
   (draft).
4. [docs/glossary.md](docs/glossary.md): the terms are used precisely. In 
   particular, a *trace* is a concrete sequence of events and a *variant* is a 
   class of traces; they are not interchangeable.
5. [docs/architecture.md](docs/architecture.md): layers, data flow, invariants.
6. [docs/decisions/](docs/decisions/README.md): why things are the way they are. 
   Read the relevant record before changing a design. To change a decision, write a 
   new record; never edit an accepted one (see the rules in that index).
7. [docs/theory/](docs/theory/event-logs.md): background from the book, for anyone 
   who has not read it.

## Commands

```sh
cargo build
cargo test                       # unit, integration (tests/) and doc tests
cargo clippy --all-targets       # must stay free of warnings
cargo fmt                        # rustfmt defaults
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps   # broken doc links fail
cargo run --example alpha -- data/sample-02.csv
```

A change is done when tests pass, `cargo clippy --all-targets` reports nothing, 
`cargo fmt --check` is clean and the documentation builds without warnings.

## Rules that keep the design intact

- **Layers.** Dependencies point downwards only: `io` → `log`; `projection` → 
  `log`; `alpha` → `projection`, `petri`, `log`. `log` and `petri` depend on 
  nothing in the crate.
- **The log is immutable and holds traces only.** An `EventLog` is created only by 
  `EventLogBuilder`, which keeps the arena invariants (global `EventId`, traces as 
  contiguous ranges, no events outside traces).
- **Trace columns.** In an event table, a key with the `trace:` prefix describes 
  the trace: `trace:concept:name` is the case id and becomes the trace's 
  `concept:name`. Do not invent keys with a prefix that looks like an XES 
  extension; use standard keys or neutral ones 
  ([decision 0013](docs/decisions/0013-trace-columns-prefix.md)).
- **No ETL in the library.** The input already is an event log: a table with one 
  event per row, or XES. The import maps columns, groups rows by the case key and 
  orders them by the order key; joining tables, correlating entities, choosing a 
  case notion and cleaning data happen upstream 
  ([decision 0012](docs/decisions/0012-event-log-formation-out-of-scope.md)).
- **Traces are formed by the import, never regrouped by the core.** The case key 
  and the order key are import parameters. Regrouping in memory is out of scope (it 
  is expensive and loses trace-level aggregates).
- **The activity key is always an explicit choice.** There is no default; an empty 
  key is an error.
- **Orphans never enter the log.** Events that could not be assigned to a trace are 
  returned in `ImportResult::orphans` with one aggregated warning, because they 
  most likely point to wrong import parameters.
- **No panics on user data.** Return typed errors (one `enum` per module, via 
  `thiserror`) that say where the problem is: line and column, `EventId`, 
  `TraceIdx`. `expect` is only for internal invariants and must state the reason.
- **Determinism.** The same input gives the same output. `HashMap`/`HashSet` are 
  fine inside an algorithm; anything that leaves it is sorted or stored in 
  `BTreeMap`/`BTreeSet`.
- **Prefer compile-time guarantees.** Distinct types over a "kind" field (see 
  `EventClassifier` and `TraceClassifier`, `PlaceId` and `TransitionId`), private 
  fields plus a checked constructor over public fields plus a convention 
  ([decision 0009](docs/decisions/0009-distinct-types-over-runtime-checks.md)).
- **Time is UTC.** Date-time values are stored as `DateTime<Utc>`; offsets are 
  converted on import.
- **Terminology.** The type is `Trace`, as in XES; there is no `Case` type. A 
  `Variant` is the set of traces that share one activity sequence σ.
- **Module layout.** A module with submodules is a file plus a folder of the same 
  name (`src/log.rs` and `src/log/attributes.rs`), never `mod.rs`.

## Tests

- Keep the end-to-end tests in [tests/alpha.rs](tests/alpha.rs) green: they check 
  the alpha miner against the example logs L1 to L9 of Section 6.2 of the book, 
  including its documented limitations.
- Add a test for every new outcome, error variants included.
- Compare models by shape (places by their input and output labels, isolated 
  transitions, arcs, markings), not by internal ids.
- Unit tests can build small logs with `test_util::log(&[("abcd", 3), ...])`, where 
  every character is one event.

## Commits

- Conventional Commits: `feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`; 
  lowercase subject; the body explains why.
- One logical change per commit, and every commit builds and passes its tests on 
  its own.
- Once the server and the web interface exist, a change limited to one part takes 
  it as scope: `feat(core): …`, `fix(server): …`, `feat(web): …`.

## Documentation

- English. Markdown lines are at most 84 columns; a wrapped line ends with exactly 
  one space, the last line of a paragraph with none; inline code, bold text and 
  links are never split across lines; tables are padded so the pipes line up.
- Theory goes to `docs/theory/`, design decisions to `docs/decisions/` (one record 
  per decision), terms to `docs/glossary.md`.
- Each document keeps to one level of abstraction. The vision states why the system 
  exists, for whom and what it offers; requirements state what it must do, so that 
  it can be verified; architecture and decision records state how. A document 
  refers only to its own level and the levels above it.
- Documents are written as statements, not as answers: they declare what holds, 
  without explaining how it was arrived at. Reasons belong in decision records.
- Identifiers in the vision (`G-`, `U-`, `CAP-`, `QG-`, `C-`, `SC-`, `R-`, `OI-`) 
  and in the requirements specification are never renumbered or reused. A new item 
  takes the next free number, wherever it stands in the document; the number of a 
  removed item stays retired. Each document has its own prefixes, so a reference 
  such as `CAP-11` always names one item.
- Doc comments in the code follow the conventions of the Rust standard library. The 
  first sentence says what the item is or what it does; details come after it. They 
  are written for a Rust developer who does not know process mining: where a 
  concept first appears, in the module or type it belongs to, explain it in plain 
  words, with an example where it helps, and only then point to the book for the 
  formal definition. A function that returns an error or can panic has an 
  `# Errors` or `# Panics` section; the main types and entry points have 
  `# Examples`, which run as doc tests. Reasons for a design go into `//` comments 
  or decision records, not into doc comments. The crate warns on `missing_docs`, so 
  every public item needs a doc comment.
- Decision records are an append-only log. An accepted record is never edited, not 
  even its status. A new record takes the next number, refers only to earlier 
  records, and names in its header what it supersedes, amends or builds on. The 
  index `docs/decisions/README.md` is the only place that points forward, so update 
  it with every new record.

## Do not

- Do not commit or rely on `notes/`: it is the author's private scratch space and 
  is ignored by git.
- Do not add defaults that hide an analyst's choice (activity key, case key, 
  missing values).
- Do not add a dependency for something the standard library does well enough.
