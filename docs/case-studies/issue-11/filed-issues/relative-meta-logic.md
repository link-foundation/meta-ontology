Read-only audit of `relative-meta-logic` at commit `14372da` (main, 2026-11-22) for link-foundation/meta-ontology#11, which asks for a frozen trust kernel (duplet storage, pattern matching, bisimulation, context-relative evaluation) with every other primitive living in `.lino` data. RML is the closest existing design to that goal: its `(foundation ...)` / `(with-foundation ...)` registry is the model the kernel's context-relative evaluation and merge policy follow. The remaining gaps are listed below with the evidence found.

## Findings

- **(b) tree-only value model, high.** `Node::{Leaf, List}` is a value tree keyed by its printed string (`key_of`). A term can refer to itself only through a name resolved by the host, so bisimulation / coinductive equality is not expressible and `(s: s is s)` is treated as a "declare term" side effect rather than as a link with structure.
- **(d) hardcoded primitives, high.** The aggregator table (`rust/src/full.rs:829-833`), the root-construct seed table (`rust/src/full.rs:3690-3698`, e.g. `("avg","aggregator","host-primitive",...)`), the three built-in foundations (`register_default_foundation`, `rust/src/full.rs:1638`) and the reserved form names (`js/src/rml-links.mjs:2527`) live in host code and are duplicated in `lib/self/foundations.lino`, `lib/self/evaluator.lino` and `lib/self/grammar.lino`. The repository's own trust statuses mark most constructs `links-described`, not `self-hosted`.
- **(e) prose-dependent definitions, medium.** `(description ...)`, `(trust-status host-primitive reads implemented-by-host-kernel)` and `reads` in `lib/self/foundations.lino:30-45` are labels the evaluator does not interpret; the semantics of each foundation is fixed by `docs/FOUNDATIONS.md` and `docs/CONFIGURABILITY.md` prose ("textual order, last writer wins, scope-global").
- **(a) positional triples, low.** The evaluator pattern-matches positional triples such as the self-definition check `r1 == "is" && r0 == head && r2 == head` (`rust/src/full.rs:11421`) and binary-only truth tables; `(x: x is x)` is a triplet, not the duplet `(id: source target)`.
- **(f) cycles are errors, low.** Traversals are guarded (`closure_for` at `rust/src/full.rs:3494` is a BFS with a `seen` set; proof dependencies at `:4598-4600`, template expansion at `:5647-5651`, imports at `:12849`, depth cap at `:5466`), but every guard rejects a cycle as an error instead of treating it as coinductive structure. That is right for proof dependency graphs and a restriction for a self-defining ontology.
- **(c)** none found: identity is name-first throughout.

## Proposed migration

1. Load `lib/self/foundations.lino` as the single source of truth for aggregators, root constructs and default foundations, removing the duplicated tables from `full.rs` and `rml-links.mjs`. The existing JS/Rust parity harness already makes this testable.
2. Replace `Node::{Leaf, List}` with references into a shared duplet store so `key_of` becomes structure addressing; express n-ary forms as nested duplets or explicit sequence links.
3. Give `(description ...)` and `reads` label status: duplets attached to a concept, never used for identity.
4. Treat `(s: s is s)`-style cycles as coinductive links compared by bisimulation; keep cycle errors only for proof dependency graphs.
5. Keep `(with-foundation ...)` as the context mechanism; the kernel's `value-in` / contexts already mirror it, so RML can consume the kernel through its WASM build instead of porting.

## Ideas from this repository already reused by the kernel

The foundation registry became the kernel's merge policy as data plus context-relative evaluation; the `(x: x is x)` self-definition idiom, `(truth-table ...)` operator semantics as links, and the trust/semantic status ladder as a migration metric are recorded in the audit as best ideas to keep.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
