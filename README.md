# Stezhka

Stezhka is an open-source process mining system ([about the name](docs/name.md)); 
its goals and scope are in the [vision](docs/vision.md). This repository holds its 
core library, written in Rust. The library turns event data (what happened, in 
which case, in which order) into a process model, and is designed to grow towards 
checking data against a model (conformance) and enriching a model with what the 
data shows (enhancement).

The project is the groundwork for a bachelor's thesis in software engineering, with 
a plan to continue it at master's level. The focus is the system rather than new 
algorithms: clear boundaries, explicit contracts, deterministic results and room to 
grow.

## Status

| Area                                            | State        |
| :---------------------------------------------- | :----------- |
| Analytical event log model                      | done         |
| CSV import                                      | done         |
| Projection to a simple event log (variants)     | done         |
| Labelled Petri nets with markings               | done         |
| Discovery: alpha miner                          | done         |
| XES import and export                           | planned      |
| Conformance checking: token-based replay        | planned      |
| Enhancement: frequency annotation               | planned      |
| Module contract and registry for workflows      | planned      |
| Rust server and web GUI (separate applications) | planned      |
| Forming event logs from raw data (ETL)          | out of scope |

The library expects data that already is an event log: a table with one event per 
row, carrying its case and activity, or an XES file. Turning raw records from 
source systems into such a log is a separate, complex task outside the current 
plan; [docs/theory/event-logs.md](docs/theory/event-logs.md) explains why.

Details and the reasons behind each design choice are in [docs/](docs/README.md).

## Quick start

Requires a recent stable Rust toolchain (edition 2024).

```sh
cargo test                                        # unit, integration and doc tests
cargo run --example alpha -- data/sample-02.csv   # discover a model from a CSV log
```

The example prints the places of the discovered Petri net with their input and 
output transitions:

```text
data/sample-02.csv: 13 traces, 80 events
start: {} → {a}
   p1: {a, f} → {b}
   p2: {a, f} → {c}
   p3: {b} → {d, e}
   p4: {c} → {d, e}
   p5: {e} → {f}
  end: {d} → {}
```

## Using the library

```rust
use stezhka::alpha::discover;
use stezhka::io::csv::{ColumnMapping, CsvImport, ValueKind};
use stezhka::projection::{ActivityKey, ProjectionParams};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // One row is one event. The analyst says which columns mean what.
    let import = CsvImport {
        columns: vec![
            // The `trace:` prefix puts the value on the trace, not on each event:
            // in XES the case id is the trace's `concept:name`.
            ColumnMapping::new("case_id", "trace:concept:name", ValueKind::String),
            ColumnMapping::new("activity_name", "concept:name", ValueKind::String),
            ColumnMapping::new("timestamp", "timestamp", ValueKind::Int),
        ],
        // Rows with the same case id form one trace...
        case_key: vec!["trace:concept:name".into()],
        // ...and its events are ordered by this key.
        order_key: Some("timestamp".into()),
    };
    let result = import.read_path("data/sample-01.csv")?;
    // Rows that could not be put into a trace are returned, not silently lost.
    println!("orphans: {}", result.orphans.len());

    // Which attributes make an event's activity is always an explicit choice.
    let params = ProjectionParams::new(ActivityKey::new(["concept:name"]));
    let model = discover(&result.log, params)?;
    println!("{} places", model.net.places().count());
    Ok(())
}
```

A variant of this example, with the CSV data inline, runs as a doc test in 
[src/lib.rs](src/lib.rs), so it cannot drift away from the code.

## Repository layout

| Path                | Contents                                   |
| :------------------ | :----------------------------------------- |
| `src/log.rs`        | analytical event log; parts in `src/log/`  |
| `src/io.rs`         | import: CSV now, XES planned; in `src/io/` |
| `src/projection.rs` | simple event log: activities, variants     |
| `src/petri.rs`      | labelled Petri nets with markings          |
| `src/alpha.rs`      | alpha miner; footprint in `src/alpha/`     |
| `tests/alpha.rs`    | end-to-end tests on the example logs       |
| `examples/alpha.rs` | command-line example                       |
| `data/`             | sample logs L1 and L2 from the book        |
| `docs/`             | theory, architecture, decisions, glossary  |
| `AGENTS.md`         | guidance for AI coding agents              |

The repository is meant to hold the whole system. When work on the server starts, 
the Rust code moves into a Cargo workspace under `crates/` and the web interface 
goes to `web/` ([decision 0014](docs/decisions/0014-monorepo.md)).

## Documentation

Start with [docs/README.md](docs/README.md). It suggests a reading order for 
newcomers to process mining, for contributors and for readers of the thesis. AI 
agents should read [AGENTS.md](AGENTS.md) first.

## References

- W. M. P. van der Aalst, *Process Mining: Data Science in Action*, 2nd ed., 
  Springer, 2016. Referred to as "the book" throughout the documentation.
- IEEE 1849-2016, "IEEE Standard for eXtensible Event Stream (XES) for Achieving 
  Interoperability in Event Logs and Event Streams".
