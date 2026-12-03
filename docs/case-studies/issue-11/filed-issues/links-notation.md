Read-only audit of `links-notation` at commit `0f92313` (main, 2026-11-26) for link-foundation/meta-ontology#11. The notation is already compatible with the duplet core: ids are strings, arity is unrestricted, and `type: type type` parses. This issue records the small model gaps found plus four parser behaviours met while building the meta-ontology kernel on `links-notation` 0.13 (Rust crate), so they can be fixed or documented.

## Parser behaviours met in practice (Rust crate 0.13)

1. **Blank lines between statements are an error.** A file such as `link: link link\n\ntype: type type` fails to parse; the kernel strips blank lines before parsing as a workaround.
2. **No comment syntax** accepted by the Rust crate at this version, so `.lino` data files cannot carry explanations next to the data (the JS side gates `#` comments on separators; parity between runtimes should be confirmed).
3. **A colon inside a reference is an error**, e.g. `owl.Class` is fine but `owl:Class` is not, while the JS grammar documents inner colons (`a:b: c`). Vocabularies ported from RDF/OWL need a documented escaping rule.
4. **Compound ids are not accepted**: `(a b): c d` is rejected, so an anonymous duplet cannot be named by its own pair in the id position.

## Model findings

- **(b) forest, not graph, medium.** Parse output is a forest of trees (`LiNo`, `Link`) with unresolved string references; after parsing `(Type: Type Type)` the inner `Type` is a `Ref` string with no edge back to the link whose id is `Type`. Identity resolution and cycle semantics are out of scope for the library, which is a legitimate boundary but should be stated and complemented by a resolver layer.
- **(e) grammar documents lag, low-medium.** The EBNF and `docs/grammar/grammar.lino` are at 0.24.0 / 0.21.1 while the package is 0.32.0; behaviour is normatively defined by the JS implementation plus golden fixtures (`parity/README.md`).
- **(f) formatter has no visited set, low.** `nested_format.rs` `write()` and the PEG `nestedGroup` recurse bounded only by `maxDepth = 64`; a consumer feeding a cyclic in-memory graph to `format_links` would hit the cap rather than a cycle-aware printer.
- **(d) low.** Separator set and quoting rules live in `comments.js:33` and `references.js` while the grammar is also published as data.
- **(a)(c)** none: values are `Vec`, ids are `Option<String>`.

## Proposed migration

1. Fix or document the four parser behaviours above, with fixtures in `parity/text-fixtures.json` so every language port agrees.
2. Add an optional resolver layer (consumer side, not in the parser) that interns every id / `Ref` string into a link store and returns a graph, so `(type: type type)` becomes a self-edge.
3. Define the duplet normal form for n-ary values, `(id: a b c)` as `(id: a (b c))` or an explicit sequence link, and expose it as a `FormatOptions` flag. The meta-ontology kernel currently uses left-nesting `(a b c) = ((a b) c)` and would adopt whatever the notation standardises.
4. Bring `docs/grammar/grammar.lino` up to the current version and make it normative.
5. Keep ids as strings; never introduce numeric ids in the notation layer.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
