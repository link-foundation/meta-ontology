Read-only audit of `hive-mind` at commit `284977c` (main) for link-foundation/meta-ontology#11. hive-mind moved many strings into `.lino` (i18n catalogs, prompt templates, bot state) and its locale catalogs already treat words as labels over language-neutral keys. The vocabulary that gives those strings meaning, however, still lives in JavaScript, and the lino codec can only hold string trees.

## Findings

- **(a) string-tree codec.** The lino codec in `bot-state-lino.lib.mjs` represents "a string, an object (ordered keys) or an array of strings"; a link whose source or target is itself a composite link is not representable ("A container whose children are all leaves is an array; otherwise it is an object").
- **(b) strict trees everywhere.** i18n key paths, prompt template keys and bot state are trees without cross-references; cycles are impossible by construction rather than by handling.
- **(c) random and positional keys.** Tasks are identified by random `uuid` and GitHub numbers; bot state rows by `q-1`-style keys. Nothing can be looked up by what it is.
- **(d) vocabulary in JavaScript.** Task statuses, modes, labels, CLI option names and the shape of a "task" live in `recover-failed.mjs`, `cleanup.mjs` and `src/cli-arguments.lib.mjs` (via `lino-arguments` yargs). Only the strings moved into lino; the vocabulary did not.
- **(e) product defined in prose, high.** Prompts (`templates.en.lino` text1..textN are opaque English sentences), the case-study template, `docs/VISION.md` and `docs/FEATURES.md`. A prompt such as "Fix every failing check, including failures that also happen on the default branch" has no formal counterpart that formal-ai could consume.
- **(f)** not applicable: no graph traversals found.

## Proposed migration

1. Define the task vocabulary (task, status values, modes, labels, flags) as `.lino` links loaded through the meta-ontology kernel, and have `recover-failed.mjs` / `cleanup.mjs` validate against it instead of literal string comparisons.
2. Turn `templates.en.lino` `textN` leaves into named links whose targets are formal statements, so prompts become projections of requirements with English as one label set; the kernel's lexicon mechanism (`ru.type: тип type`) and `render` / `lossless` check show how to verify that a translation changed nothing.
3. Extend `bot-state-lino.lib.mjs` from string trees to arbitrary duplet links (composite sources and targets) so the link-cli copy stores structure, not only strings.
4. Express the case-study template as a lino skeleton with links to requirement ids, replacing markdown headings as the schema.

## Ideas from this repository worth keeping

The dual store "lino written first, link-cli repaired on next write" (`bot-state-store.lib.mjs`); locale catalogs where "the locale header, rather than the filename, identifies the language" (`locales/README.md`); strict merge of lino catalogs that rejects conflicting keys; Formal-AI commit trailers and evidence bundles as provenance.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
