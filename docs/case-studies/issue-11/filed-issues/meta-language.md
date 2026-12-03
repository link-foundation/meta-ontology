Read-only audit of `meta-language` at commit `9d34061` ("chore: release v2.1.1", main, 2026-11-30) for link-foundation/meta-ontology#11, which asks for name-first, bisimulation-invariant identity and a seed vocabulary that lives in `.lino` instead of host constants. meta-language already contains the key algorithm (greatest bisimulation by partition refinement in the grammar merge) and the 13 self-description roots; they are not yet applied to link identity.

## Findings

- **(c) numeric-ID coupling, high.** `LinkId(u64)` with a `next_id` counter in both runtimes; `to_lino` / `from_lino` require integer ids; hundreds of thousands of shipped `.lino` lines are addressed by counter ids; the `terms` index is secondary and last-writer-wins. There is no structure-addressed identity, hash-consing or dedup of structurally identical links.
- **(d) hardcoded primitives, high.** `LinkType` (15 variants), `SELF_DESCRIPTION_ROOTS` (13 roots as `&'static` Rust), `LinkFlags` bit layout, translation-rule vocabulary constants, projection role strings (`rust/src/network_projection.rs:30-57`), `FORMER_CONCEPT_IDS` (`rust/src/concept_ontology.rs:28-42`) and lino meta keys `t/n/term/def/lang` are code. The repository's own `docs/case-studies/issue-3/proposed-issues/12-self-description-roots.md` acknowledges the roots are "not yet materialized as a seeded network".
- **(e) prose-dependent definitions, high.** `definition: Option<Arc<str>>` carries English or pseudo-lino strings: `"(Type: Type Type)"` is a string built by `definition_expression`; `insert_field` (`rust/src/link_network.rs:614-624`) writes "A field label names a relation between links."; the JSON-like data encoding stores every scalar as `def:` text. This contradicts `docs/vision.md` ("None of them lives in ... an opaque string payload").
- **(b) cycles without meaning, low.** No acyclicity check; points are self-loops; cycles survive storage but have no structural meaning because no bisimulation runs on links.
- **(f) partially uncertain.** Guarded recursions in `rust/src/transform.rs:620-658`, `js/src/translation-renderer.js:44-50, 96-102`, `js/src/substitution.js:160-166`; `query.rs`, `substitution.rs`, `network_projection.rs` and `js/src/query.js` show no cycle vocabulary and were not read in full.
- **(a)** none: the core is n-ary.

## Proposed migration

1. Canonicalise links by bisimulation on insert, lifting the partition refinement already implemented for grammar merge (`rust/src/grammar/merge/group.rs:734`, `GRAMMAR_MERGE_METHOD = "recursive-structural-bisimulation"` in `rust/src/grammar/merge/mod.rs:34`, `js/src/grammar-merge.js:496`) from grammar rules to links, and make `LinkId` an implementation detail behind name/structure lookup.
2. Let `to_lino` / `from_lino` emit and accept named ids (`Type: Type Type`) in addition to integers.
3. Move `SELF_DESCRIPTION_ROOTS` into a bootstrap `.lino` loaded by `self_describing()` and shared by Rust and JS; `networks/kernel/bootstrap.lino` in meta-ontology is a drop-in seed with the same roots (`link`, `type`, `concept`, `term`, `object`, `class`, ...).
4. Make `(Type: Type Type)` the link rather than a string on a link; keep human text only as attached labels.
5. Turn `LinkType`, translation-rule vocabulary and projection roles into links in the same network.
6. Add explicit cycle tests for the `query` / `substitution` traversals, or document them as flat.

## Ideas from this repository already reused by the kernel

The bisimulation-based merge became the kernel's `bisimulation.rs`; the self-description roots, `insert_typed_point` as identity anchor, and the lossless `to_lino` / `from_lino` isomorphism contract are recorded in the audit as best ideas to keep.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
