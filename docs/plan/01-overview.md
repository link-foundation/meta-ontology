# 01 — Architecture overview

Two layers, one notation. The kernel is the foundation; everything else is
data written in Links Notation, and the dictionary of concepts is one more
network read by the same reader.

```
   published ontologies                 the repository's own data
   (Turtle, RDF/XML, JSON-LD,     ┌──────────────────────────────────┐
    N-Triples, N-Quads, KIF,      │ networks/**/*.lino               │
    Wikidata JSON, ConceptNet,    │   kernel/      bootstrap, core   │
    FrameNet XML)                 │   foundations/ theories/ rules/  │
            │                     │   semantics/   theorems/         │
            │                     │   alignments/  policies/         │
     src/import/  (readers)       │   lexicon/     conformance/      │
            │                     │ data/**/*.lino                   │
            │                     │   primes/ concepts/ catalog      │
            │                     │   allowlist*.lino                │
            │                     └────────────────┬─────────────────┘
            │                                      │
            └──────────────┬───────────────────────┘
                           │  one link per statement
                           ▼
             ┌───────────────────────────────────┐
             │ src/kernel/  (frozen)             │
             │   store · match · bisimulate ·    │
             │   evaluate                        │
             │   notation, rules, prover, merge, │
             │   rewrite, foundation,            │
             │   conformance, api                │
             └───┬──────────────┬────────────┬───┘
                 │              │            │
     ┌───────────▼───┐  ┌───────▼──────┐  ┌──▼───────────────────────┐
     │ dictionary    │  │ CLI          │  │ wasm/ → js/              │
     │ src/loader.rs │  │ src/main.rs  │  │ npm package              │
     │ ontology.rs   │  │ kernel_cli   │  │ meta-ontology-kernel     │
     │ catalog.rs    │  └───────┬──────┘  └──┬───────────────────────┘
     │ ingestion.rs  │          │            │
     │ words.rs      │          ▼            ▼
     └───────────────┘   HTTP server (M3)   web/ React app (M4)
```

## Crates and packages

- `meta-ontology` (this crate) — the library and the CLI binary.
- `meta-ontology-kernel-wasm` (`rust/wasm/`) — the kernel compiled to
  `wasm32-unknown-unknown`; three exported functions, no `wasm-bindgen`.
- `meta-ontology-kernel` (`js/`) — an npm package with the compiled module,
  the shipped networks and a loader that has no dependencies.
- `meta-ontology-server` (M3, planned) — the HTTP server.
- `web/` (M4, planned) — the React application.

## Why a single library crate?

1. The CLI, the WebAssembly module and the planned microservice all need
   exactly the same behaviour. They share one JSON API
   (`kernel::api::run_json`), so a request has one meaning in every host, and CI
   compares the answers byte for byte.
2. The data set is small enough to keep entirely in memory.
3. Reading `.lino`, tokenising prose and validating the catalog happen in
   one place; consumers add only what they need.

## What is frozen and what is data

The kernel does four things: it stores duplet links, matches patterns over
them, proves two terms equivalent by bisimulation, and evaluates a goal
relative to contexts. It does not know what `type`, `class`, `subClassOf` or
`∈` mean. Those are words defined by links in `networks/`, and the words the
kernel does react to (`and`, `or`, `not`, `rule`, the truth values, the
bounds) are bound by a *foundation*, which is data as well
(`networks/kernel/foundation.lino`), so they can be replaced without
touching the kernel.

The specification is
[`docs/case-studies/issue-11/architecture.md`](../case-studies/issue-11/architecture.md).

## Public Rust API

The dictionary:

```rust
pub struct Ontology { /* opaque */ }
pub struct Concept  { /* name, label, origin, definitions, mappings, … */ }

pub fn load_default() -> Result<Ontology, LoadError>;
pub fn load_from_dir(path: impl AsRef<Path>) -> Result<Ontology, LoadError>;

impl Ontology {
    pub fn find(&self, name: &str) -> Option<&Concept>;
    pub fn names(&self) -> impl Iterator<Item = &str>;
    pub fn neighbors(&self, name: &str) -> impl Iterator<Item = &Concept>;
    pub fn covers(&self, word: &str) -> bool;
    pub fn languages(&self) -> impl Iterator<Item = &str>;
}
```

The kernel is `meta_ontology::kernel` (`Network`, `Term`, `Foundation`,
`merge`, `api::run_json`, …) and the readers are `meta_ontology::import`.

Stability rule: nothing in the public API may change incompatibly without a
major‑version bump after `1.0.0`. Until then, breaking changes are allowed
between minor versions and **must** include a changelog fragment. The JSON
API of the kernel carries its own `API_VERSION`.

## Data flow of the dictionary

1. **Load**: walk the `data/` folder in sorted order; read every `*.lino`
   file with the kernel's reader (`kernel::notation::parse_document`).
2. **Absorb**: a definition that states `concept <name>` declares a concept;
   its other members are its fields. Statements about a concept may stand in
   another file. Exponents are attached after every file has been read, so
   the result does not depend on the order of the files.
3. **Query**: lookups go through a name → concept map; `neighbors` follows
   the words of the definitions, and cycles are expected.
4. **Validate and exchange**: `catalog.rs` checks the contract, builds the
   verified `meta-language` network and exports JSON with a generated schema.

## Error handling

- The loader returns `LoadError` (`thiserror`): I/O, walk and parse errors,
  each with the path of the file.
- The kernel returns its own error values and, for questions, never fails
  with a guess: a goal it cannot decide within its bounds is `unknown` with a
  reason.
- The CLI prints errors to standard error and exits non‑zero. CI consumes the
  exit code only.
