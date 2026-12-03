Read-only audit of `agent` at commit `2c39973` (main) for link-foundation/meta-ontology#11. agent already stores its response cache in `.lino` through `lino-objects-codec` and drives formal-ai (`docs/formal-ai.md`); the tool catalogue and the session model are still code and prose.

## Findings

- **(a) fixed shapes.** Messages, parts, sessions and permissions are fixed zod / TypeScript shapes (OpenCode-compatible JSON); no generic link type exists.
- **(b) strict tree.** Session -> message -> part is a strict tree; `session/compaction.ts`, `summary.ts` and `revert.ts` operate on it (bodies not read, only file names, so this part is uncertain).
- **(c) ordering-coupled ids.** `Identifier.create` ids are time-ordered random tokens with a monotonic `counter` (`id.ts`), the opposite of structure addressing.
- **(d) tool vocabulary in code.** The 16-tool catalogue and the `prefixes` table are code; a new tool is a new `.ts` plus `.txt` pair.
- **(e) semantics in prose, high.** All tool semantics are English `.txt` prompts; permission semantics are markdown plus JSON.
- **(f)** not applicable: no graph traversal found.

## Proposed migration

1. Publish the tool catalogue (`js/src/tool/*.txt` plus parameter schemas) as `.lino` links so formal-ai can read the tools formally rather than as prose.
2. Replace monotonic `Identifier` ids for messages and parts with content or structure addressing where possible; keep time as a link property, not in the id.
3. Represent the session / message / part tree as duplet links in the same `.lino` cache directory, enabling cross-session links (a part referencing a prior session) that the current tree forbids.
4. Share one `lino` configuration vocabulary with hive-mind (both use `lino-arguments`), defined once as data.

## Ideas from this repository worth keeping

The response cache in `.lino` with a normalisation layer for older schema versions (`cache.ts:81`); the explicit `storage.ts MIGRATIONS` list as a way to version a lino corpus; the `lino-arguments` precedence "CLI args > env vars > .lenv > defaults" (`index.js:918`).

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
