---
bump: minor
---

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.
