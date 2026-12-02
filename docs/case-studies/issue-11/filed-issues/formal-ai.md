Read-only audit of `formal-ai` at commit `40752e93d` (main) for link-foundation/meta-ontology#11. formal-ai already has self-defining roots as data (`link / defined-by link`, `type / self-equation type` in `data/seed/meanings-ontology.lino`) and content-addressed ids (`stable_id`), so most of the issue's principles are present. The gaps are a triple-only formalisation layer, position-dependent record identity, a large vocabulary kept in Rust, and axioms as strings.

## Findings

- **(a) subject / predicate / object only.** `SemanticStatement { subject, predicate, object }` (`rust/src/translation/formal_statement.rs`); `rust/src/search_fusion_grammar.rs:5` `DEFAULT_ORDER: [&str; 3]`; `rust/src/agentic_coding/lexicon.rs:60`; `rust/src/translation/free_sentence.rs:227`. The reduction into the doublets store is a fixed chain: `rust/src/link_store.rs:184-258` `memory_event_to_link_record` emits `Type -> MemoryEvent -> SubType -> subtype -> Value` and one doublet per named field, so nested statements must first be flattened.
- **(c) addresses and positions in identity.** link-cli addresses are `usize` with a persisted sidecar map (`rust/src/link_store.rs:329/346` `nodes: BTreeMap<String, usize>`, `node_id` at 753-763, rebuild cost discussed at 520-560 and issue #1106). `record_id = stable_id("memory_event", &format!("{sequence}:{}:{canonical}", source_id))` (around line 190) includes a position, so the same event in a different position gets a different id.
- **(d) vocabulary in Rust.** `rust/src/memory.rs:66` `MemoryEvent` is a closed struct and `link_store.rs` hardcodes its field names; `rust/src/seed/embedded_registry.rs` is generated from `data/meta/seed-registry.lino` into 256 `include_str!` constants; `relative_meta_logic.rs` pins `Aggregator` / `SourceTier` / `Stance` as enums; `engine.rs:97` `KNOWLEDGE_SCHEMA_VERSION`; semantic roles in `rust/src/seed/roles/*.rs`; the accepted facet keys are a Rust list (`rust/src/seed/meanings/parse.rs:165-171`).
- **(e) axioms and preconditions as prose.** `FormalSystem.axioms: BTreeSet<String>`; `Statement.text` is the identity of a world-model statement; `precondition "..."` and `grounding "https://..."` strings in `data/seed/formalization-relations.lino` and `data/seed/meanings-proof.lino:115`; the architectural source of truth is markdown.
- **(b) minor.** `MAX_RECALCULATION_PASSES_PER_STATEMENT = 4` (`rust/src/world_model.rs` around line 70) bounds dependency recursion by a constant rather than a semantic fixpoint criterion.
- **(f)** not found where it matters: `reaches_root` is guarded, `Context::recalculate` keeps `visited` and calls `collapse_cycle` (`world_model.rs:392-404`). `rust/src/concept_lookup.rs` uses a `depth` cutoff (lines 66, 192, 245) rather than a visited set; 43 files contain `visited` and not all were read.

## Proposed migration

1. Replace `SemanticStatement {subject, predicate, object}` with a duplet encoding, for example `(statement: (subject predicate) object)`, and drive `formal-language-projections.lino` from arbitrary link shapes.
2. Move `MemoryEvent` field names, `Aggregator` / `SourceTier` / `Stance`, semantic roles and the facet-key list from Rust constants into `.lino` definitions loaded through the meta-ontology kernel; keep only the parser and the doublets kernel in Rust.
3. Make record identity position-free (drop `sequence` from `memory_event_to_link_record`) and treat link-cli `usize` addresses as a cache keyed by content or name.
4. Replace the generated `include_str!` registry with one embedded `seed-registry.lino` loaded through the kernel.
5. Express `FormalSystem.axioms` and proof preconditions as links; `reaches_root` / `collapse_truth_cycle` then become generic bisimulation utilities the kernel offers (its `equivalent` and `prove` commands already return `proven` / `refuted` / `unknown` on cyclic input).

## Ideas from this repository worth keeping

`link / defined-by link` as a self-defining root in data; `data/seed/meanings-links-root.lino` (Links Notation's grammar in Links Notation); `collapse_truth_cycle` as a practical coinductive treatment of circular dependencies; `TruthValue` in [0,1] with `UNKNOWN = 0.5`; `SemanticFacet` whose kind is itself a meaning slug.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
