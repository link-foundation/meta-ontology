Read-only audit of `doublets-rs` at commit `33c92430bde6349be44f2bb469eae43240c75d23` (main, last push 2026-11-26) for link-foundation/meta-ontology#11. Storage already tolerates points, self-reference, forward references and cycles; the gaps are in the API boundary, the identity contract, host-defined constants and the sequence layer's treatment of cycles. One item from the archived `platform-rs` is folded in here because that repository is read-only on GitHub.

## Findings

- **(a) fixed query shapes.** `Link<T>` is `[T; 3]` (`from_slice` panics on fewer than 3); `each_core` / `count_links` fall into `todo!()` for query shapes other than 0-3 elements; n-ary data must go through `BalancedVariantConverter`.
- **(c) slot-number identity as a contract.** Documented as "The link index can therefore identify a newly allocated link after reuse"; `LimitReached(T)` bounds the universe; `is_unused` relies on `source != 0` as a sentinel, so address 0 carries host-level meaning.
- **(d) host-defined constants and encodings.** `LinksConstants` (null / any / itself / continue / break / skip / error) come from the external `platform-data` crate; `is_full` / `is_partial` / `is_null`, uniqueness and usages policies, and the roles of the unicode symbol / sequence markers are Rust code. The `Hybrid` external-number encoding is host-defined and inconsistent between crates: the doublets-rs notes remark that platform-data 2.0's `Hybrid` "does not encode external zero correctly", while platform-rs `data/src/hybrid.rs` defines `external_zero() = half() - 1`.
- **(e) prose contracts.** The `lib.rs` doc calls the model a "triple"; the meaning of constants and the deletion / mutation contracts live in `docs/*.md`, not in the store.
- **(f) cycle as error.** Cascade deletion and `delete_query_with` carry visited sets (good), but `RightSequenceWalker` detects a cycle and returns `CyclicSequence` instead of interpreting it coinductively; `each_usages_core` remains recursive, bounded by tree height.
- **(b)** essentially none in storage.

## Proposed migration

1. Promote `LinksConstants` into a `.lino` bootstrap prelude; the host keeps only read / match / write over `(id: source target)`.
2. Add a naming convention as data (`name: link label-sequence`) on top of the unicode sequence layer, and resolve lookups by name or `(source, target)` structure before falling back to slot numbers.
3. Change `CyclicSequence` from an error into a coinductive walk (yield the back-edge as a link and stop expanding), reusing the walker's `active: HashSet<T>` path tracking.
4. Fix or remove the `Hybrid` external-zero inconsistency, or drop hybrid numbers in favour of digits and symbols as links.
5. Replace `todo!()` for non-0..3 query shapes with an explicit `Error::Unsupported` and document the fixed arity as an intentional kernel boundary.

## Ideas from this repository worth keeping

`CascadeUsagesResolver` with threaded `visited`; the split store's external / internal index swap as a mechanism for lazily-defined entities; zero-sized policy types; `docs/deletion.md` / `docs/mutation.md` route tables as a model for a precise, testable operational semantics (the meta-ontology kernel's self-hosted semantics network follows the same idea).

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
