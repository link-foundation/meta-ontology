Read-only audit of `law` at commit `74f0761` (main) for link-foundation/meta-ontology#11. law keeps all metadata in lino (`registry.lino`, `catalog.lino`), uses stable anchors and source hashes as provenance, and already treats the law itself as a language-neutral key (`<jurisdiction>/<law>/<lang>`). Its document model, however, is a single-parent tree that cannot hold the cross references real legislation is made of.

## Findings

- **(b) single-parent tree, high.** `LawUnit` has `parent: string|null` and `level: number`; `validateDocument` (`model.js:112-124`) rejects a unit whose parent has not appeared earlier in the list ("unit ${item.id} has unknown parent ${item.parent}"), so forward references and shared or multiple parents are structurally impossible. Definitions referenced from many articles, "Article 5 applies mutatis mutandis", amendments pointing at other acts and recital-to-article links cannot be stored.
- **(a) fixed record.** `LawUnit` is a fixed seven-field record; a provision that is simultaneously an amendment, a definition and a transitional rule has exactly one `kind` and one `parent`.
- **(c) parse-order identity, medium.** Collision repair appends a counter (`${base}-${counter}`) and the number normaliser rewrites Roman and Chinese numerals to Arabic, so identity depends on parse order and a normaliser, not on structure; `MODEL_VERSION = 1` is a numeric schema version in code.
- **(d) vocabulary in JavaScript.** `JURISDICTIONS`, `FORMATS`, `CONVERTIBLE`, `ISO3`, `LIST_KEYS`, the unit `kind` vocabulary (`title | part | chapter | section | article | ...`) and the HTML profiles are constants; `registry.lino` names a `profile` but its rules live in `src/law/convert/profiles.js`.
- **(e) norms and legal basis as prose.** `legal.basis` is prose quoted in lino; the legal analysis table lives in case-study markdown; unit `text` is the only carrier of the norm.
- **(f) cycles not representable.** The pipeline never traverses parents recursively, so no infinite loop is possible, but a unit that is its own ancestor via references cannot even be represented. This is a missing capability rather than a bug.

## Proposed migration

1. Replace `parent` / `level` with duplet links `(unit parent)`, `(unit kind)`, `(unit num)` so a unit can have several structural and semantic parents and forward references become legal.
2. Add cross-reference links `(article-7 refers-to article-5)`, `(amendment-x amends eu/gdpr/article-17)` and let the viewer render them. This is the biggest capability unlock and needs cycle tolerance; the meta-ontology kernel's bisimulation-based `equivalent` and bounded `prove` terminate on mutual references and can be used through the WASM build.
3. Make the language-neutral law node the identity and attach `(eu/ai-act/article-5 label-en "...")`, `(... label-fr "...")` as labels instead of 24 parallel documents; the kernel's lexicon and `render` / `lossless` check verify that a translation preserves structure.
4. Move `JURISDICTIONS`, `FORMATS`, the `kind` vocabulary and conversion profiles into `.lino` so a new jurisdiction is a data change.
5. Derive unit ids from structure (law, position, kind) rather than a counter-suffixed slug, and replace `MODEL_VERSION` with a versioned ontology link.

## Ideas from this repository worth keeping

Metadata in lino read by both the browser and CI; stable anchors as identity plus a `sha256` of the source bytes on every document; the per-source legal `status / mirror / basis / basisUrl / attribution` block; the language-neutral document key.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
