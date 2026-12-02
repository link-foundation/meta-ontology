---
bump: minor
---

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.
