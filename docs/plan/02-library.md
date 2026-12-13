# 02 — Library

Goal: a small, well‑documented Rust library that its consumers (the CLI, the
WebAssembly module, the planned microservice) can use without surprises.

## Layout

```
src/
├── lib.rs            // public re-exports
├── kernel/           // the frozen trust kernel (see 08-trust-kernel.md)
├── import/           // readers of published ontology formats
├── ontology.rs       // Ontology, Concept, Definition, Mapping + queries
├── loader.rs         // reads data/ with the kernel's reader
├── catalog.rs        // identity, validation, interchange, plans, search
├── ingestion.rs      // connector, checkpoint, normalization contracts
├── words.rs          // tokenizer and scanner used by check-words
├── kernel_cli.rs     // `meta-ontology kernel …`
├── kernel_cli/       // … its arguments and printing
└── main.rs           // CLI binary
```

## Types of the dictionary

```rust
/// Distinguished unit of meaning — a node in the ontology graph.
pub struct Concept {
    /// Stable identity of the catalog contract.
    pub id: ConceptId,
    /// Canonical lowercase identifier, e.g. "thing".
    pub name: String,
    /// Human‑readable label (English by default), e.g. "Thing".
    pub label: String,
    /// Origin tag: "nsm", "lino", "openmetadata", … — used for provenance.
    pub origin: String,
    /// NSM category, where there is one.
    pub category: String,
    pub allolexes: Vec<String>,
    pub aliases: Vec<String>,
    /// All definitions, in the order they are written.
    pub definitions: Vec<Definition>,
    /// Cross‑ontology mappings.
    pub mappings: Vec<Mapping>,
    /// Language code → the word of that language, in its own script.
    pub exponents: BTreeMap<String, String>,
    pub provenance: Provenance,
    pub governance: Governance,
}

pub struct Definition {
    /// The words of the definition; each is a concept or an allowed word.
    pub words: Vec<String>,
}

pub struct Mapping {
    /// The name an importer writes for the foreign term, e.g. "schema.Thing".
    pub external: String,
    /// "~" equivalent (default), "<" narrower than, ">" broader than,
    /// or "value_of" for values named by an external property.
    pub kind: String,
}
```

## Loader

- Walks `data/` recursively in sorted order, picking up `*.lino` files.
- Reads each file with `kernel::notation::parse_document`, the reader the
  networks are read with; the grammar is in
  [`04-ontology-data.md`](./04-ontology-data.md).
- A definition that states `concept <name>` declares a concept. Statements
  about a name that is declared elsewhere are attached to it.
- Exponents are collected while reading and attached when every file has
  been read, so no file has to come before another.
- Files in the earlier record spelling, `(thing (label Thing) …)`, still
  load and mean the same; a file may mix both spellings.
- Cycles between definitions are expected and are not an error.

## Word scanner

`words::scan_path` supports the CI check (R6):

- Walks a file or a folder, skipping `.git`, `.github`, `target`,
  `node_modules`, `data`, `scripts`, `experiments`, `examples`,
  `changelog.d`, `tests` and `ci-logs`.
- Reads Markdown files; skips code blocks and spans, images, link targets
  and addresses; keeps prose and the text of links.
- Lowercases each word and tries trivial English lemmas (plural, `-ed`,
  `-ing`, `-ly`).
- Returns `(word, file, line)` for every word that is neither a concept nor
  an allowed word.

## Tests

- `rust/tests/unit/ontology.rs` — parse, lookup, a cycle is present.
- `rust/tests/unit/dictionary.rs` — definition and description, the earlier record spelling, the seed
  words, the mappings, the scripts of the exponents, no word that is both a
  concept and an allowed word.
- `rust/tests/unit/words.rs` — tokenizer fixtures.
- `rust/tests/unit/openmetadata.rs`, `rust/tests/unit/ingestion.rs` — the catalog and
  ingestion contracts.
- `rust/tests/integration/cli.rs` — end‑to‑end CLI tests.
- `rust/tests/integration/kernel.rs`, `kernel_cli.rs`, `import.rs` — the kernel,
  its commands and the importers.

## Open questions

- **Lemmatisation depth** — the scanner strips trivial English endings; a
  proper lemmatiser behind a feature flag is on the M1 list.
- **Multilingual word scanning** — English only. The lexicons already name
  every word in Russian and Spanish, so the scanner can check prose in those
  languages once M1 extends it.
