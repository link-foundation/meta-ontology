Read-only audit of `links-client` at commit `f778627` (main, 2026-11-16) for link-foundation/meta-ontology#11. Of the five link-foundation repositories audited, this one carries every restriction the issue wants the ecosystem to escape: numeric-only identity, host-code type constants, tree-only menus and unguarded recursion.

## Findings

- **(a)(c) numeric-only duplets, high.** `Link { id, source, target }` is `number` / `u64` / `int` in every signature; ids are insertion-order (`nextId = 1`, `idCounter = 1000000`) or hash-derived integers (`js/src/services/auth-storage-service.js:84`). n-ary input is destructively rewritten into anonymous chains (`recursive-links.js:114-167`) and the output regex `(\d+): (\d+) (\d+)` cannot read anything else. There is no name layer.
- **(b) tree-only, high.** `rust/src/api/recursive_links.rs:26-31` `pub struct LinkNode { pub link: Link, pub children: Vec<LinkNode> }`; the menu structure is a tree rooted at `parentId = 0` (`js/src/services/menu-storage-service.js:143-148`).
- **(d)(e) type constants in code, high / medium.** Type markers `1000/2000/3000/4000` and `Any = 0` live in host code in three languages; `UNIVERSAL_API.md`, `README.md` and docstrings are the only place where `target === 1000` is given a meaning. Whether clink reads `0` as wildcard or as NULL was not verified.
- **(f) unguarded recursion, high.** `delete_link_impl` (`rust/src/api/recursive_links.rs:145-159`) recurses over `get_children` with neither a depth guard nor a visited set; `build_tree_impl` (`:103-127`) has only `max_depth: 100`; JS `getMenuStructure` (`menu-storage-service.js:161`) and `deleteMenuItem` (`:211-214`) recurse without guards. A link `(1: 1 1)` or a two-cycle among menu links would not terminate.

## Proposed migration

1. Replace the numeric `Link {id, source, target}` with name-first references parsed by `links-notation` (the parser already accepts `(a: b c)` with any string ids) and drop the `\d+` regex.
2. Move the `menu`, `user`, `token`, `password` type markers into a `.lino` file loaded at start-up (`menu-item: type menu-item`) instead of `1000/2000/3000/4000`; the meta-ontology bootstrap `networks/kernel/bootstrap.lino` provides `type: type type` and `label` for this.
3. Replace recursive delete / `getMenuStructure` with worklist traversals that carry a visited set, and treat self-referential and cyclic links as legal data.
4. Keep n-ary input as explicit sequence links rather than anonymous chains with synthetic ids.

## Ideas from this repository worth keeping

The universal read form `((($i: $s $t)) (($i: $s $t)))` and the restriction/substitution pair as the only mutation language; the ILinks-compatible surface as a minimal kernel API; test gating when the external binary is absent.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
