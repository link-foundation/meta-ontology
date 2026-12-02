# meta-ontology

A self-describing meta-ontology stored in [Links Notation](https://github.com/link-foundation/links-notation),
shipping as a Rust library, command-line tool, microservice, and a
WebAssembly + React.js web application — public domain.

[![License: Unlicense](https://img.shields.io/badge/license-Unlicense-blue.svg)](http://unlicense.org/)

## Status

The ontology has two layers and one notation. See the vision in
[`REQUIREMENTS.md`](REQUIREMENTS.md) and the milestones in
[`ROADMAP.md`](ROADMAP.md). What is shipped today:

**The kernel and the theories** ([issue #11](https://github.com/link-foundation/meta-ontology/issues/11))

- A frozen duplet-link trust kernel (`src/kernel/`): it stores links,
  matches patterns, proves two terms equivalent by bisimulation, and
  evaluates a goal to `true`, `false`, `both` or `unknown`.
- Everything else is `.lino` data in `networks/`: an English-seeded,
  self-defining bootstrap; RDF/RDFS, OWL 2, ZFC, AFA and dependent type
  theory; the rules, the merge policy, and the operational semantics of the
  kernel itself.
- Foundations are data too. The simple core is the default; five more are
  shipped, and the default itself can be redefined.
- The ontology proves statements about itself: eleven theorems are stored
  as data and proven by the kernel.
- Importers for nine published ontology formats and for plain text
  (`src/import/`), an exporter that writes any network back as
  `ntriples`, `nquads`, `turtle` or `jsonld` (so `kernel export` converts
  between formats), a table of prefixes that is a network and can be
  replaced, and a deterministic merge that keeps where every link came from, isolates what
  conflicts and can run on disk for dumps larger than memory.
- Parsing as rules: a chart parser written as six kernel rules
  (`networks/grammar/parser.lino`) reads text imported with
  `--format text` under a grammar that is data; English, Russian, Spanish
  and arithmetic grammars are shipped, and an ambiguous sentence has one
  parse per reading.
- Lossless rewriting of every shipped network into Russian and Spanish.
- A definition is one thing and what describes a name is another: a name
  is defined once, by the link it cannot exist without, and what describes
  it is indented under it. A type that is one of several types is defined
  with `or`. `kernel lint` reports a name that is defined twice.
- A conformance corpus that is itself `.lino`, run by Rust, WebAssembly and
  Node with parity checked in CI, and an npm package `meta-ontology-kernel`
  in `js/`.

**The dictionary** ([issue #1](https://github.com/link-foundation/meta-ontology/issues/1),
[issue #5](https://github.com/link-foundation/meta-ontology/issues/5))

- Library + CLI that load the dictionary from `data/`. It is written in the
  same notation as `networks/` and is read by the kernel's reader.
- 113 concepts: the 65 NSM semantic primes, the self-referential concepts
  (`link`, `thing`, `concept`, …) and the catalog concepts.
- Exponents of all 65 primes in English, Spanish and Russian, each in the
  script of its language.
- Cross-ontology mappings to Schema.org, OWL, RDF/RDFS, SKOS, SUMO,
  Wikidata, Cyc, Dublin Core and FOAF, under the names the importers write.
- Word-coverage check that reports words missing from the ontology.
- A versioned catalog contract with stable IDs, typed relationships,
  provenance, governance metadata, and stable validation diagnostics.
- A verified `meta-language` links network and immutable snapshots.
- Generated JSON Schema, validated JSON round trips, deterministic import
  plans, and ranked in-memory search.
- A fixture-backed ingestion contract with redacted secrets, checkpoints,
  partial-failure quarantine, dry runs, and idempotent replay.

**Not done yet.** The HTTP microservice (M3) and the React web app (M4) are
planned in `ROADMAP.md`; the WebAssembly core the web app needs exists. The
npm package is built and checked in CI but is not uploaded to the registry.

## Design

A meta-ontology is an ontology that describes itself. The dictionary
contains concepts like `link`, `thing`, `concept`, and `definition` that
reference each other — for example, `thing` is defined via `concept`,
and `concept` is defined via `thing`. This is a network with cycles, not
a tree, which is why we store it in Links Notation.

A name is defined once, by one link, and what describes it is indented
under that link:

```
thing: concept thing
  label Thing
  definition thing is something or someone
  mapping schema.Thing
```

The first line is the definition, the link `thing` cannot exist without.
Each indented line describes `thing`: it is a link of its own from `thing`
to one of its properties, and it can be added later, in this file or
in another one. The kernel knows nothing about `concept`, `label` or
`mapping`; it knows links. What a word means is said by other links, down
to a bootstrap that defines itself (`type: type type`).

The notation is defined in
[`docs/case-studies/issue-11/notation.md`](docs/case-studies/issue-11/notation.md).
The earlier forms of it, and the reason for each change, are in
[`docs/case-studies/issue-11/lessons.md`](docs/case-studies/issue-11/lessons.md).

For the deep analysis see
[`docs/case-studies/issue-1/`](docs/case-studies/issue-1/) and
[`docs/case-studies/issue-11/`](docs/case-studies/issue-11/), and the
implementation plan in [`docs/plan/`](docs/plan/).

## Quick start

```bash
# Build
cargo build

# List every concept
cargo run -- list

# Show one concept and its definitions / mappings
cargo run -- show thing

# Walk the example
cargo run --example basic_usage

# Check that every word in a path is in the ontology or allow-list
cargo run -- check-words README.md

# Show declared languages
cargo run -- langs

# Validate all catalog layers
cargo run -- validate

# Export the catalog contract or its generated JSON Schema
cargo run -- export-json
cargo run -- json-schema

# Preview a full-replacement import without applying it
cargo run -- plan-import candidate.json --format ndjson

# Search stable IDs, names, labels, aliases, and definitions
cargo run -- search "body or not a body"

# Run the fixture-backed ingestion example
cargo run --example openmetadata_fixture_ingestion

# Trust kernel: run the conformance corpus against the bootstrap and theories
cargo run -- kernel conformance networks/conformance -n networks

# Prove a goal, hash a network, render it into Russian, merge two theories
cargo run -- kernel prove "concept: type concept" -n networks/kernel
cargo run -- kernel hash -n networks/kernel
cargo run -- kernel render --base ru -l networks/lexicon -n networks/kernel/bootstrap.lino
cargo run -- kernel merge networks/theories/zfc.lino networks/theories/afa.lino --policy networks/policies/merge.lino

# Prove the eleven theorems the ontology states about itself
cargo run -- kernel entails --marked theorem \
  -n networks/kernel networks/semantics networks/foundations networks/theorems

# Report the active foundation, then another one
cargo run -- kernel foundation -n networks/kernel
cargo run -- kernel foundation --foundation kleene --foundations networks/foundations -n networks/kernel

# Read a published ontology, and merge two of them through the alignments
cargo run -- kernel import tests/fixtures/ontologies/schema.ttl
cargo run -- kernel merge tests/fixtures/ontologies/schema.ttl \
  sumo=tests/fixtures/ontologies/sumo.kif networks/alignments/upper.lino \
  --policy networks/policies/merge.lino

# Check that every name is defined once
cargo run -- kernel lint networks data

# Same kernel compiled to WebAssembly, driven from Node
cargo build --release -p meta-ontology-kernel-wasm --target wasm32-unknown-unknown
node js/conformance.mjs
node js/parity.mjs
```

## Crates we depend on

This project follows the issue's directive to use the `link-foundation`
toolchain:

- [`links-notation`](https://github.com/link-foundation/links-notation)
  — parser and serializer for the lino format used by every `.lino` file
  in `data/` and `networks/`.
- [`lino-arguments`](https://github.com/link-foundation/lino-arguments)
  — clap-style argument parser with `.lenv` config support, used by the
  CLI binary.
- [`meta-language`](https://github.com/link-foundation/meta-language)
  — canonical links-network model, full-match verification, and immutable
  snapshots shared with other Link Foundation consumers.
- [`lino-objects-codec`](https://github.com/link-foundation/lino-objects-codec)
  — feature-gated dependency for runtime object encoding (used by the
  microservice in M3 and the web app in M4).

## Repository layout

```
.
├── data/                  # the dictionary, in the notation of networks/
│   ├── primes/            # NSM semantic primes + per-language exponents
│   ├── concepts/          # core concepts with their cross-ontology mappings
│   ├── catalog.lino       # catalog concepts and relationships
│   └── allowlist*.lino    # words that intentionally have no concept
├── networks/              # everything the kernel is not
│   ├── kernel/            # self-defining bootstrap, default foundation
│   ├── foundations/       # other foundations, as data
│   ├── theories/          # RDF/RDFS, OWL 2, ZFC, AFA, dependent type theory
│   ├── rules/             # typing, membership, lists, alternatives
│   ├── semantics/         # operational semantics of the kernel
│   ├── theorems/          # what the ontology proves about itself
│   ├── alignments/        # where published ontologies say the same thing
│   ├── policies/          # merge policy
│   ├── lexicon/           # the same words in Russian and Spanish
│   └── conformance/       # the conformance corpus
├── src/
│   ├── lib.rs             # library entry point
│   ├── kernel/            # frozen trust kernel: store, match, bisimulate, evaluate
│   ├── import/            # readers of published ontology formats
│   ├── kernel_cli.rs      # `meta-ontology kernel …` subcommands
│   ├── kernel_cli/        # … their arguments and printing
│   ├── ontology.rs        # Ontology, Concept, Definition, Mapping types
│   ├── loader.rs          # reads data/ with the kernel's reader, builds the graph
│   ├── catalog.rs         # identity, validation, interchange, plans, search
│   ├── ingestion.rs       # connector, checkpoint, normalization contracts
│   ├── words.rs           # tokenizer + scanner used by check-words
│   └── main.rs            # CLI binary
├── wasm/                  # the kernel compiled to wasm32-unknown-unknown
├── js/                    # npm package: WASM loader, conformance, Rust/JS parity
├── docs/
│   ├── case-studies/      # deep research per issue
│   └── plan/              # per-slice implementation plan
├── examples/              # library, kernel and fixture-ingestion examples
├── experiments/           # measurements quoted by the case studies
├── tests/
│   ├── unit/              # unit tests
│   ├── integration/       # CLI, kernel and importer integration tests
│   └── fixtures/          # small samples of published ontologies
├── REQUIREMENTS.md        # vision and canonical requirement list
├── ROADMAP.md             # milestones from MVP through 1.0
└── Cargo.toml
```

## Documentation

- [`REQUIREMENTS.md`](REQUIREMENTS.md) — the vision and the canonical
  requirement list
- [`ROADMAP.md`](ROADMAP.md) — staged milestones
- [`docs/plan/`](docs/plan/) — per-slice implementation plan
- [`docs/case-studies/issue-1/`](docs/case-studies/issue-1/) — deep analysis
- [`docs/case-studies/issue-5/`](docs/case-studies/issue-5/) — OpenMetadata
  practice analysis and delivered implementation map
- [`docs/case-studies/issue-11/`](docs/case-studies/issue-11/) — trust
  kernel case study: architecture specification, the notation decision,
  the measured imports of published ontologies, and research notes
- [`docs/case-studies/ecosystem-foundation-audit.md`](docs/case-studies/ecosystem-foundation-audit.md)
  — audit of the link-foundation, linksplatform and link-assistant repositories

## License

Public domain — released under [the Unlicense](LICENSE).

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md). Pull requests welcome.
