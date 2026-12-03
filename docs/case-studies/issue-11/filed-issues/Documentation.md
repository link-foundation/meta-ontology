Read-only audit of `Documentation` at commit `11943c152ddcf72640d4c7f285bcc8c6d69e3c9b` (main, last push 2022-11-29) for link-foundation/meta-ontology#11. The early notes already state the two principles the issue builds on: labels are only labels ("the same example with numbers and no text labels") and "all logic described inside the database itself". The documentation has not been brought to the doublet model that the code implements, and none of its definitions exists as machine-readable data.

## Findings

- **(a) triplet-era structure.** The only structural explanation documents the triplet (`Source, Linker, Target` / `Subject, Copula, Object`) model, not the doublet model of Data.Doublets and doublets-rs; no document explains how doublets subsume triplets or n-ary links.
- **(c) sequential addresses baked into examples.** Examples use sequential numeric addresses (`[0]..[4]`) and the FAQ pins the address width to 64-bit Intel.
- **(d) host fields presented as core.** Timestamp and referer-tree fields are presented as part of the core record.
- **(e) Russian prose only.** All definitions live in `.txt` / `.htm` / `.odp` files; nothing is expressed in lino except one unrelated employee example. The stated vision "all logic described inside the database itself" is not realised in the documentation itself.
- **(b)** none: the notes explicitly want points that become links and self-defining `Is a = (Is a, Is a, Link)`.
- **(f)** not applicable (no algorithms), though "Задача о возвращении курсора" shows that cycle and ownership questions were recognised early.

## Proposed migration

1. Add a doublet-era structure explanation (or convert the `.htm`) showing how `(id: source target)` encodes the old `Source / Linker / Target` triple and how n-ary links become links of links.
2. Re-express the bootstrap example (`Null`, `Is a`, `Link`, `Thing`) as a `.lino` file so the documentation itself is data; the meta-ontology bootstrap `networks/kernel/bootstrap.lino` (`link: link link`, `type: type type`, ...) is the same idea and can be cited or reused.
3. Record the design axioms from `Net - основы.txt` and `По Ассоциативной структуре данных.txt` in English alongside the Russian originals so the other repositories can link to them.
4. Answer the early question "do three values suffice?" with the answer the codebase gives today (doublets plus sequences).

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
