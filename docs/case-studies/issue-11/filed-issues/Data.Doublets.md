Read-only audit of `Data.Doublets` at commit `5bada02563e1a1a2aa0c9c728fcf93dfed2e0381` (main, last push 2026-11-29) for link-foundation/meta-ontology#11. The doublet record `(index: source target)`, printed by `Format` as `({index}: {source} {target})` (`ILinksExtensions.cs` line 1136), is already the issue's shape and is lino-compatible. The gaps are the closed positional API, slot-number identity, constants in host code and one unguarded recursion.

## Findings

- **(a) closed positional API.** `Link<T>` is hard-wired to `Length = 3`; queries are restricted to lengths 0-3 ("Other restriction sizes and methods are not supported."). n-ary structures must be encoded by pairwise sequences in a separate package. The arity itself matches the duplet model; the restriction is that nothing but the three slots can be queried.
- **(c) identity is the slot number.** `freeLink = header.AllocatedLinks + 1`; freed slots are reused through a free list whose pointers live in `Source/Target`; the tail is trimmed on delete. An address can therefore mean one thing before `Delete` and another after `Create`. `Exists` is `link >= InternalReferencesRange.Minimum && link <= AllocatedLinks && !IsUnusedLink(link)`; `LinksLimitReachedException` bounds the universe by the integer width. There is no name-first or structure-addressed identity.
- **(d) primitives as compile-time constants.** `Null`, `Any`, `Itself`, `Continue`, `Break`, `Skip`, part indices and the internal/external ranges come from Platform.Data as `links.Constants.*`; `IsGarbage`, `IsFullPoint` / `IsPartialPoint`, uniqueness and cascade policies are C# decorators; the 8-field `RawLink` layout co-locates tree bookkeeping with data.
- **(e) meaning in XML doc comments only.** The semantics of `0`, `Itself`, point and garbage are described in Russian/English doc comments (e.g. `ILinksExtensions.cs` line 686); nothing in the store or in `.lino` defines them.
- **(f) cycle-intolerant cascade.** `EachUsageCore` recursion is bounded only by tree height (flagged TODO); `LinksCascadeUsagesResolver` recurses through the facade with no visited set, which the Rust port documents as stack-overflowing on `a -> b -> a`; only `AppendStructure` keeps `visited`.
- **(b)** largely absent, which is good: points, `Itself`, forward self-reference and arbitrary cycles are storable.

## Proposed migration

1. Keep the doublet record and the `Any`-pattern API; add a naming layer as data (a `name: link label` doublet convention) so identity resolves name-first and slot numbers become an implementation detail.
2. In an ontology profile stop reusing freed slot numbers (tombstones or generation-tagged addresses), or expose a stable structural hash so `(source, target)` structure, not the slot, is the identity. The meta-ontology kernel's bisimulation hash shows one way to compute such a hash on cyclic data.
3. Move `Null/Any/Itself/...` out of compile-time constants into a bootstrap `.lino` prelude loaded into the store; keep only read, write and match in the host.
4. Replace recursive `EachUsageCore` and cascade deletion with iterative walkers carrying a visited set (port the doublets-rs `CascadeUsagesResolver`).
5. Write the meanings currently in doc comments as links in the same store.

## Ideas from this repository worth keeping

Points (`index == source == target`) and the `Itself` / `Null` resolvers as a bootstrap for `link: link link`; `Any` wildcard queries with `Continue` / `Break` flow and the `(before, after)` write handler as a minimal mutation protocol; the decorator stack for layering policies; `IsGarbage` / `MergeUsages` as canonicalisation primitives.

## Gap categories

The letters follow the audit brief in link-foundation/meta-ontology#11: (a) triple-only or fixed-arity schemas, (b) ZFC / well-founded / tree-only assumptions, (c) numeric-ID coupling, (d) hardcoded primitives that should be data, (e) prose-dependent definitions, (f) cycle-intolerant traversals.

## References

- Source issue: https://github.com/link-foundation/meta-ontology/issues/11 (ecosystem audit requirement; this issue is one of the cross-linked follow-ups, it does not close it)
- Consolidated audit with the migration path per repository: `docs/case-studies/ecosystem-foundation-audit.md`, delivered by https://github.com/link-foundation/meta-ontology/pull/12
- Per-file evidence (commit audited, line numbers, best ideas to reuse): `docs/case-studies/issue-11/research/` in the same pull request
- The kernel the migration targets: `meta-ontology kernel` CLI / JSON API and WASM build in the same repository; the shared seed vocabulary is `networks/kernel/bootstrap.lino`

Line numbers refer to the commit named above and drift as the repository moves. Nothing from this repository was executed during the audit; it was read only.
