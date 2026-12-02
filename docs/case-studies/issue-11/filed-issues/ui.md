Read-only audit of `ui` at commit `6935d03` (main, 2026-11-29) for link-foundation/meta-ontology#11. The `(Type: Type Type)` / `(S: T S)` self-loop idiom from ui-links is exactly the typing idiom the meta-ontology kernel adopted; the gaps below concern where identity and vocabulary live.

## Findings

- **(c) numeric identity in ui-links, high.** `isAddress` requires `Number.isSafeInteger` >= 1; `memory.js` reuses freed addresses; `index.d.ts` types `id/from_id/to_id: number`; names are a side table or bit-encoded lists, never the address. `docs/spec/doublet-provider.md` specifies "sequential 1-based ids". links-view's string ids are name-first but disambiguated positionally (`~1`, `a/1`).
- **(d) vocabulary as JS literals, medium.** `'Type'`, `'Extends'`, `'Pair'`, `'Nothing'` are chosen in JS; `network-vocabulary.js` is a string literal; value kinds `string/boolean/any/...` are interpreted in `ui-core/src/vocabulary.js`, not defined by links; `deepValueKinds = ['string','number','object']`.
- **(e) encodings in prose, medium.** `(r: 0 r)`, `(z: r r)`, `(o: r z)`, `(S: T S)`, `(r: r r r)` are specified in JSDoc headers and `ui-links/README.md`, not as `.lino` definitions stored with the data; `vocabulary.lino` leans on `description` strings.
- **(a) pairs plus markers, medium.** ui-links stores pairs only (`query.js:60-63`, `lino.js:136`), triplets exist only via marker encoding; links-view chains n-ary values into `a/1`, `a/2` sub-links, a host-chosen derived encoding.
- **(b) documents forbid cycles in host code, medium.** The link layer accepts cycles, but `check.js` `reference-cycle`, `ops.js` `'cycle'`, `deep-values.js:51` (`'Cyclic Deep value'`) and `links-names.js` reject them in code rather than through a declared constraint.
- **(f) low.** Mostly guarded (`seen` sets, explicit stacks); `maxDepth = 64` is a cutoff, not a bisimulation. `ui-links/src/client.js` and `server.js` were not fully read.

## Proposed migration

1. Promote names from sidecar to identity in ui-links: let `isAddress` accept structure-addressed or named references and derive integer addresses, where a backend needs them, as an index rather than the public id.
2. Store the marker vocabulary (`Type`, `Extends`, `Pair`, `Nothing`, value kinds) as a `.lino` bootstrap (`Type: Type Type`, `Extends: Type Extends`) loaded by `typeMarkers` instead of string literals; the meta-ontology bootstrap `networks/kernel/bootstrap.lino` already carries the same roots.
3. Resolve `open-questions.md` option (a): each UI element a duplet `(id kind)`, properties as duplets to value links, children via sequence links, unifying ui-core documents with ui-links storage.
4. Express the well-founded document constraint as a data rule so cyclic documents are rejected by a declared rule rather than host code.
5. Reuse links-view's graph model ("links are also vertices", structural `linkKey` equality in `ui-core/src/links.js:43-48`) as the in-memory representation for a meta-ontology viewer.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
