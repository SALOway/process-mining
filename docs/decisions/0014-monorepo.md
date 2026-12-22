# 0014. One repository for the core, the server and the web interface

- Status: accepted
- Date: 2026-11-28
- Builds on: [0001](0001-library-core-with-layers.md)

## Context

The system has three parts: the core library (Rust), a server that uses it (Rust), 
and a web interface for analysis workflows (not Rust). They are separate 
applications ([0001](0001-library-core-with-layers.md)), but most changes cross 
them: a new module parameter or a new field in a result goes through the core, the 
server's API and a form in the interface. The contract between them is planned to 
be generated from Rust types (`serde` with `schemars`). One person develops all 
three, and the thesis assesses them as one system.

## Decision

All three parts live in this repository: the core, the server and the web interface.

### Layout

```text
Cargo.toml             virtual Cargo workspace: members = ["crates/*"]
Cargo.lock
crates/                all Rust code
  stezhka-log/         event log, attributes, classifiers, builder
  stezhka-projection/  simple event log, variants
  stezhka-petri/       Petri nets and markings
  stezhka-alpha/       alpha miner
  stezhka-io/          CSV and XES import and export
  stezhka-modules/     module contract and registry
  stezhka-server/      the server (binary)
  stezhka/             facade that re-exports the core crates
web/                   the web interface, with its own toolchain
docs/                  documentation of the whole system
data/                  sample event logs
AGENTS.md, README.md
```

- **Rust code** forms one Cargo workspace under `crates/`: the core, split into one 
  crate per layer, and the server.
- **The web interface** lives under `web/` with its own toolchain and package 
  manager. It is not part of the Cargo workspace.
- **Shared material** stays at the root: `docs/`, `AGENTS.md` and the sample data 
  in `data/` belong to the whole system.
- **The facade** `stezhka` keeps a single dependency, and the current public paths 
  (`stezhka::log::…`), for users of the library, examples and doc tests.

### Boundaries between the parts

- The rules of [0001](0001-library-core-with-layers.md) now also hold between 
  applications. The core knows nothing of the server; the server knows nothing of 
  the interface.
- The interface talks to the server only through its API. The types of the API are 
  generated from the server's Rust types, not written by hand.
- For the Rust part, Cargo enforces the direction of dependencies.
- Continuous integration filters by path: a change under `web/` does not run the 
  Rust tests, and the other way round.
- A commit limited to one part takes it as scope: `feat(core): …`, 
  `fix(server): …`, `feat(web): …`.

### Restructuring

The move happens in steps, each a separate change that builds and passes its tests. 
Nothing moves before it is needed.

1. **When work on the server starts:** turn the root into a virtual workspace and 
   move the current crate, unchanged, to `crates/stezhka/`. Sample data stays in 
   `data/` at the root; tests refer to it relative to the workspace.
2. **At the same time:** add `crates/stezhka-server/` as a binary that depends on 
   the core, and `web/` with its toolchain. Add path filters to continuous 
   integration.
3. **When the server exposes its first API:** generate the API types for `web/` 
   from the server's Rust types, and check in CI that the generated files are up to 
   date.
4. **When the layer boundaries have settled** (after XES import and token-based 
   replay at the latest): split the core into one crate per layer, as in the layout 
   above, and keep `stezhka` as a facade.
5. **If needed:** add an `AGENTS.md` under `web/` for conventions specific to the 
   interface; the root file stays the entry point.

## Consequences

- A change that crosses the parts is one commit or one branch, reviewed as a whole, 
  with no question of which version of one part works with which version of another.
- The repository holds two toolchains (Cargo and the web one), so contributors need 
  both to work on everything, but only one to work on one part.
- Publishing the core to crates.io does not require splitting the repository: 
  crates in a workspace are published one by one.
- Until the first step of the restructuring, the current layout (one crate at the 
  root) stays as it is.

## Alternatives considered

- **Separate repositories** for the core, the server and the interface. Independent 
  releases and access rights, which a single developer does not need, at the price 
  of synchronising versions and duplicating documentation and context.
- **Git submodules.** Keep repositories separate but pinned together; adds the 
  costs of both models without the benefits of either.
- **A JavaScript monorepo tool** (such as Nx or Turborepo) over the whole 
  repository. Useful for many web packages; for one interface next to a Cargo 
  workspace it adds a third build system.
- **Split the core into crates now.** The boundaries are still moving; splitting 
  early makes every change touch several manifests.
