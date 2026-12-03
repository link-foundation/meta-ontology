# Ecosystem audit: linksplatform repositories (Data.Doublets, doublets-rs, platform-rs, Documentation)

Read-only architectural audit for link-foundation/meta-ontology issue #11
("unrestricted, self-defining duplet-link meta-ontology core"). Clones were read
at `/tmp/audit/linksplatform/<repo>`; no code from the repositories was built or
executed, and no remote was modified.

Audit date: 2026-12-02. All four repositories use default branch `main`.

| repo | head commit audited | last push | archived |
|------|---------------------|-----------|----------|
| Data.Doublets | `5bada02563e1a1a2aa0c9c728fcf93dfed2e0381` | 2026-11-29 | no |
| doublets-rs | `33c92430bde6349be44f2bb469eae43240c75d23` | 2026-11-26 | no |
| platform-rs | `a10d43b5e345691aafe1f00b281fccb8d79d0ba4` | 2022-06-07 | **yes** |
| Documentation | `11943c152ddcf72640d4c7f285bcc8c6d69e3c9b` | 2022-11-29 | no |

Gap categories used below (from the issue #11 brief):

- (a) triple-only / fixed-arity data model
- (b) ZFC / tree-only / well-founded restrictions (no cycles or self-membership)
- (c) numeric-ID coupling (identity is a sequential machine integer)
- (d) hardcoded primitives in host code that should live in data (`.lino`)
- (e) prose-dependent definitions (meaning lives in English/Russian comments, not in links)
- (f) cycle-intolerant traversals (recursion without visited set, or cycle = error)

Permalink convention: `https://github.com/linksplatform/<repo>/blob/main/<path>`.
Line numbers refer to the head commits listed above.

---

## 1. Data.Doublets (C#)

### Purpose

Reference C# implementation of the doublets store: every link is
`(index: source target)` where all three are the same unsigned integer type,
persisted in a memory-mapped file with embedded size-balanced trees for
`(source,target)` and `(target,source)` lookups. The repository also vendors
`doublets-rs` as a git submodule (`rust`) and exposes a C FFI
(`c/ffi.h`) for the Rust store.

### Key facts

- Address type is any unsigned number:
  `public interface ILinks<TLinkAddress> : ILinks<TLinkAddress, LinksConstants<TLinkAddress>> where TLinkAddress : IUnsignedNumber<TLinkAddress>`
  — `csharp/Platform.Data.Doublets/ILinks.cs`
  (https://github.com/linksplatform/Data.Doublets/blob/main/csharp/Platform.Data.Doublets/ILinks.cs).
- `Link<T>` is a fixed 3-tuple: `private const int Length = 3;` (line 46);
  `SetValues` only accepts lists of length 3/2/1 (lines 182-204);
  `ToString => $"({index}: {source}->{target})"` (line 294) —
  `csharp/Platform.Data.Doublets/Link.cs`
  (https://github.com/linksplatform/Data.Doublets/blob/main/csharp/Platform.Data.Doublets/Link.cs).
- Constants (`Null`, `Any`, `Itself`, `Continue`, `Break`, `Skip`,
  `IndexPart/SourcePart/TargetPart`, `InternalReferencesRange`,
  `ExternalReferencesRange`) and `Point<T>.IsFullPoint/IsPartialPoint` are NOT
  in this repository; they come from the external NuGet `Platform.Data` 0.16.1
  (`csharp/Directory.Packages.props` line 33). Sequences/Unicode strings come
  from `Platform.Data.Doublets.Sequences` 0.6.5 (line 35), FFI from
  `Platform.Data.Doublets.FFI` 0.9.0 (line 34). Uncertain: exact constant
  values in Platform.Data 0.16.1 (not read; inferred from doublets-rs port,
  which documents `null=0, continue=MAX, break=MAX-1, skip=MAX-2, any=MAX-3,
  itself=MAX-4, error=MAX-5`).
- Storage record ("united" layout) is 8 fields: `Source, Target,
  LeftAsSource, RightAsSource, SizeAsSource, LeftAsTarget, RightAsTarget,
  SizeAsTarget` — `csharp/Platform.Data.Doublets/Memory/United/RawLink.cs`
  lines 17-83. Header at slot 0: `AllocatedLinks, ReservedLinks, FreeLinks,
  FirstFreeLink, RootAsSource, RootAsTarget, LastFreeLink, Reserved8` —
  `Memory/LinksHeader.cs`. Split layout: `Memory/Split/RawLinkDataPart.cs`
  (`Source, Target`) + `RawLinkIndexPart.cs` (tree fields).
- Identity assignment is sequential with free-slot reuse:
  `UnitedMemoryLinksBase.Create` (lines 518-544) takes `header.FirstFreeLink`
  if non-null, else `header.AllocatedLinks = header.AllocatedLinks + 1`, throwing
  `LinksLimitReachedException` when `AllocatedLinks >=
  Constants.InternalReferencesRange.Maximum`. `Delete` (565-590) pushes the
  slot onto the free list (`AttachAsFirst`) or trims the tail
  (`while (IsUnusedLink(header.AllocatedLinks)) ... AllocatedLinks--`).
  Free-list pointers are stored inside the deleted link's own `Source`
  (previous) and `Target` (next) fields —
  `Memory/United/Generic/UnusedLinksListMethods.cs`. File:
  `csharp/Platform.Data.Doublets/Memory/United/Generic/UnitedMemoryLinksBase.cs`
  (https://github.com/linksplatform/Data.Doublets/blob/main/csharp/Platform.Data.Doublets/Memory/United/Generic/UnitedMemoryLinksBase.cs).
  Test: `csharp/Platform.Data.Doublets.Tests/AddressLimitTests.cs` lines 29/33
  `Assert.Throws<LinksLimitReachedException<ulong>>(() => links.Create())`.
- Query shape is positional and fixed: `Count`/`Each` switch on
  `restriction.Count` 0/1/2/3 and otherwise
  `throw new NotSupportedException("Other restriction sizes and methods are not supported.")`
  (`UnitedMemoryLinksBase.cs` ~line 330 and ~356-470). Empty restriction is a
  linear scan `for (var link = GetOne(); link <= AllocatedLinks; ...)` (line ~362).
- Self-reference is first-class: `ILinksExtensions.CreatePoint` (lines
  587-610) does `links.Update(link, link, link, ...)`; decorators
  `Decorators/LinksItselfConstantToSelfReferenceResolver.cs` and
  `Decorators/LinksNullConstantToSelfReferenceResolver.cs` rewrite `Itself`/`Null`
  to the link's own address; `UInt64Links.Create` (line 62) creates points by
  default. Doc comment (`ILinksExtensions.cs` line 686): "Constants.Null - 0-я
  связь, обозначающая ссылку на пустоту, Itself - требование установить ссылку
  на себя, 1..∞ конкретный адрес другой связи".
- Garbage definition: `IsGarbage` (line 1413) = `!IsPartialPoint(link) &&
  Count(Any, link, Any)==0 && Count(Any, Any, link)==0`; `ClearGarbage` (1419).
- Structure printer `FormatStructure/AppendStructure`
  (`ILinksExtensions.cs` 1233-1339) is the only cycle-aware traversal in the
  core: it threads `HashSet<TLinkAddress> visited` and skips
  `Null/Any/Itself` constants.
- Tree traversal `EachUsageCore` is recursive, with the comment
  `// TODO: 1. Move target, handler to separate object. 2. Use stack or walker 3. Use low-level MSIL stack.`
  — `Memory/United/Generic/LinksSizeBalancedTreeMethodsBase.cs` and
  `LinksRecursionlessSizeBalancedTreeMethodsBase.cs` lines 176-217 (bodies are
  identical in both files; `Search` 62-84 and `CountUsages` 88-122 are iterative).
- `Decorators/LinksCascadeUsagesResolver.cs`: deletion cascades through the
  facade (`// Use Facade (the last decorator) to ensure recursion working
  correctly` ... `_facade.DeleteAllUsages(linkIndex, ...)`) with no visited set.
- C FFI (`c/ffi.h`): `Link_u8/u16/u32/u64 {index, source, target}`,
  `ByteUnitedMemoryLinks_New ... UInt64UnitedMemoryLinks_New(const char* path)`,
  `*_Create(this_, query, len, callback)`; callbacks `CUDCallback_*(before, after)`.
- No `Sequence`/`Unicode` implementation in this repository's core (grep hits
  only in validation/format-structure helpers); naming of links by text is
  entirely outside the core.

### Foundational gaps

- **(a) fixed arity** — `Link<T>` is hard-wired to `Length = 3`; queries are
  restricted to lengths 0-3 (`"Other restriction sizes and methods are not
  supported."`). n-ary structures must be encoded by pairwise sequences in a
  separate package. Note: this is a *doublet* model (2 payload slots + address),
  which matches issue #11's `(id: source target)` shape, so the gap is the
  closed positional API rather than the arity itself.
- **(b) well-founded restrictions** — largely absent (good): points,
  `Itself`, forward self-reference and arbitrary cycles are storable. The only
  tree-only assumption is in traversal (see f).
- **(c) numeric-ID coupling** — identity *is* the slot number:
  `freeLink = header.AllocatedLinks + 1`; freed slots are reused via a free
  list whose pointers live in `Source/Target`; tail is trimmed on delete. An
  address can therefore mean one thing before `Delete` and another after
  `Create`. `Exists` is `link >= InternalReferencesRange.Minimum && link <=
  AllocatedLinks && !IsUnusedLink(link)`. There is no name-first or
  structure-addressed identity, and `LinksLimitReachedException` bounds the
  universe by the integer width.
- **(d) hardcoded primitives** — `Null`, `Any`, `Itself`, `Continue`, `Break`,
  `Skip`, part indices and the internal/external ranges are compile-time
  constants in an external assembly (Platform.Data), consumed as
  `links.Constants.*`; `IsGarbage`, `IsFullPoint/IsPartialPoint`, uniqueness and
  cascade policies are C# decorators, not links. The 8-field `RawLink` layout
  (tree bookkeeping co-located with data) is also host-defined.
- **(e) prose-dependent definitions** — the semantics of `0`, `Itself`, point,
  garbage are described only in XML doc comments (Russian/English), e.g.
  line 686 of `ILinksExtensions.cs`. No `.lino` or in-store definition exists.
- **(f) cycle-intolerant traversals** — `EachUsageCore` recursion (stack depth
  bounded by tree height, acceptable for balanced trees but flagged TODO);
  `LinksCascadeUsagesResolver` recurses through the facade with no visited
  set, which the Rust port documents as stack-overflowing on `a -> b -> a`;
  only `AppendStructure` keeps `visited`.

### Best ideas to reuse

- The doublet record `(index: source target)` with same-typed address and
  payload is already the issue #11 shape; `Format` prints exactly
  `$"({index}: {source} {target})"` (line 1136), i.e. lino-compatible.
- Points (`index == source == target`) and `Itself`/`Null` resolvers give a
  principled bootstrap for `link: link link`.
- `Any` wildcard pattern queries with `Continue/Break` flow and the
  `(before, after)` write handler are a clean, minimal mutation protocol.
- Decorator stack (uniqueness, usages, cascade, existence validation,
  transactions) shows how policies can be layered without touching storage.
- `IsGarbage` / `ClearGarbage` and `MergeUsages`/`MergeAndDelete` are useful
  canonicalisation primitives for a structure-addressed store.

### Migration path (toward issue #11)

- Keep the doublet record and `Any`-pattern API; add a symbolic naming layer
  as *data* (a `name: link label` doublet convention) so identity can be
  resolved name-first and numeric slots become an implementation detail.
- Stop reusing freed slot numbers in the "ontology" profile (tombstone or
  generation-tag addresses) or expose a stable structural hash so
  `(source,target)` pairs, not slot numbers, are the identity.
- Move `Null/Any/Itself/...` out of compile-time constants into a bootstrap
  `.lino` prelude loaded into the store; keep only read/write/match in the host.
- Replace recursive `EachUsageCore` and cascade deletion with iterative walkers
  that carry a visited set (port the doublets-rs `CascadeUsagesResolver`).
- Write the meanings currently in XML doc comments (line 686 etc.) as links in
  the same store, so the definitions are machine-readable.

---

## 2. doublets-rs (Rust)

### Purpose

Rust port and current primary implementation of the doublets store
(`doublets` crate 0.23.0, rust-version 1.85) with unit and split memory layouts,
decorators, transactions, sequences/unicode strings and a C FFI; it builds on
the `platform-*` crates that superseded platform-rs.

### Key facts

- `doublets/src/lib.rs` lines 1-16: "Doublets stores data as a graph of typed
  links, each represented as a triple `(index, source, target)`" — the data model
  is a doublet with an address, described as a triple in prose.
  (https://github.com/linksplatform/doublets-rs/blob/main/doublets/src/lib.rs)
- `doublets/src/data/link.rs` lines 19-96: `Link<T>` is `repr(C)` with
  `index, source, target`; `from_slice` panics if `slice.len() < 3`; `as_slice`
  transmutes to `[T; 3]`; `is_full` = `index == source && index == target`;
  `is_partial` = `index == source || index == target`; `point(v) = new(v,v,v)`.
- `doublets/src/data/traits.rs`: `trait Links<T: LinkReference>` with
  `constants`, `count_links(&[T])`, `create_links(query, handler)`,
  `each_links`, `update_links(query, change, handler)`, `delete_links`;
  `ReadHandler = &mut dyn FnMut(Link<T>) -> Flow`,
  `WriteHandler = &mut dyn FnMut(Link<T>, Link<T>) -> Flow`;
  `Doublets::create_point` (318-325): `let new = self.create()?; self.update(new, new, new)`;
  `search` (389-395) = `find([any, source, target])`.
  (https://github.com/linksplatform/doublets-rs/blob/main/doublets/src/data/traits.rs)
- Constants (from `platform-data 2.0.0`, external crate): `index_part=0,
  source_part=1, target_part=2, null=0, continue=MAX, break=MAX-1, skip=MAX-2,
  any=MAX-3, itself=MAX-4, error=MAX-5, internal_range=1..=MAX-6`, optional
  `external_range`. Uncertain: exact code not in this repo; values taken from
  doc comments in `doublets/src/sequences/mod.rs` and tests.
- Unit store `doublets/src/mem/unit/store.rs`: `is_unused` (222-234) =
  `size_as_source == 0 && source != 0`; `exists` (236-243); `each_core`
  handles query length 0/1/2/3 and then `todo!()` (line 354); `count_links`
  for other shapes is `todo!()` (line 466); `create_links` (469-501) is
  free-list-or-increment with `Error::LimitReached`; `release_unchecked`
  (577-602); `update_unchecked` (614-665).
  (https://github.com/linksplatform/doublets-rs/blob/main/doublets/src/mem/unit/store.rs)
- Split store `doublets/src/mem/split/store.rs` lines 29-47: "References to
  absent IDs use external indexes. Creating those IDs moves the entries to
  internal indexes"; `is_virtual` = `is_unused` (397-413); `search_pair(source,
  target, virtual_source, virtual_target)` (444-466) picks among
  `external_sources/internal_targets/external_targets/internal_sources` trees;
  `const USE_LIST: bool = true` selects an O(1) circular list over trees.
- Forward references are allowed: `examples/forward_references.rs` does
  `store.update(b, 3, b)` before address 3 exists; after `c = create_point()`
  (== 3) `each_by([any, c, b])` yields `[b]` in both layouts.
  `tests/split_self_reference.rs`: `update(a, b, a)` then `count_by([any, any, a]) == 1`.
- Identity reuse is documented, not accidental: `docs/deletion.md` — "A
  released interior slot can be reused immediately... The link index can
  therefore identify a newly allocated link after reuse." `docs/mutation.md` —
  "The new endpoints are unconstrained. They may be zero, the link itself,
  other live links, or unallocated addresses (the split layout indexes the
  latter externally)."
  (https://github.com/linksplatform/doublets-rs/blob/main/doublets/docs/deletion.md)
- Cycle handling: `doublets/src/decorators/usages.rs` lines 60-130,
  `CascadeUsagesResolver` doc: "# Deviation from C#: C# recurses through the
  facade and keeps no record of what it has already visited, so a reference
  cycle (`a` → `b` → `a`) makes it recurse until the stack overflows. This port
  threads a visited set through the cascade, so cyclic graphs terminate."
  `fn cascade(&mut self, index, visited: &mut Vec<T>, handler)`.
  `Doublets::delete_query_with` (traits.rs 254-276) also keeps a `HashSet` of seen indexes.
  (https://github.com/linksplatform/doublets-rs/blob/main/doublets/src/decorators/usages.rs)
- Tree usage walk is still recursive:
  `doublets/src/mem/unit/generic/sources_recursionless_size_balanced_tree.rs`
  `each_usages_core` lines 176-208; sibling file
  `links_recursionless_size_balanced_tree_base.rs` line 10:
  `// TODO: why is there so much duplication in OOP!!! FIXME`.
- Sequences (`doublets/src/sequences/`): `BalancedVariantConverter`
  (`converters.rs` 76-96) folds an n-ary sequence into pairwise doublets;
  `RightSequenceWalker` (`walkers.rs` lines 44, 65, 84) is iterative with an
  `active: HashSet<T>` path and returns `SequenceError::CyclicSequence(T)`
  ("cycle at sequence link {0}", `error.rs` 28-29). Unicode: symbol =
  `(raw UTF-16 unit as hybrid external number, symbol_marker)`, string =
  `(balanced root, sequence_marker)`; markers are caller-supplied points
  (`unicode.rs`, `examples/unicode_strings.rs`). Hybrid encoding note in
  `sequences/mod.rs`: zero = `MAX/2+1`, positive v = `MAX - v + 1`, with a
  remark that platform-data 2.0's `Hybrid` "does not encode external zero
  correctly" (inconsistent with platform-rs `external_zero() = half - 1`).
- Decorators (`doublets/src/decorators/`): `constants.rs`
  (`ItselfConstantToSelfReferenceResolver` returns `Continue` without
  iterating when the query contains `itself`; `NullConstantToSelfReferenceResolver`
  makes `create` produce points), `policy.rs` (zero-sized `Validate`,
  `Resolve`, `CascadeResolve`), uniqueness, existence validators,
  `NonNullContents` resolver, `CheckedMutation`/`CheckedRelease`, transactions.
- Errors `data/error.rs`: `NotExists, NonNullContents(Link), HasUsages(Vec<Link>),
  AlreadyExists(Doublet), LimitReached(T), AllocFailed, Other`.
- Repo also contains `doublets-ffi/` (excluded from the workspace),
  `integration/`, `experiments/`, `STABLE_RUST.md`, `RUST_STABILITY_FIX.md`,
  `docs/case-studies/{issue-47,issue-49,issue-52}`.

### Foundational gaps

- **(a) fixed arity** — `Link<T>` is `[T; 3]` (`from_slice` panics on fewer
  than 3); `each_core`/`count_links` fall into `todo!()` for query shapes other
  than 0-3 elements. n-ary data must go through `BalancedVariantConverter`.
- **(b) well-founded restrictions** — essentially none in storage (points,
  self-reference, forward references, cycles all storable). However, the
  sequence layer treats a cycle as an *error* (`CyclicSequence`), i.e. it is
  rejected, not interpreted coinductively.
- **(c) numeric-ID coupling** — same slot-number identity as C#, now
  documented as a contract ("The link index can therefore identify a newly
  allocated link after reuse"). `LimitReached(T)` bounds the universe.
  `is_unused` relies on `source != 0` as a sentinel, so address 0 has
  host-level meaning.
- **(d) hardcoded primitives** — `LinksConstants` (null/any/itself/continue/
  break/skip/error) come from the external `platform-data` crate; `is_full` /
  `is_partial` / `is_null`, uniqueness/usages policies and the unicode
  symbol/sequence markers' *roles* are Rust code. The `Hybrid` external-number
  encoding is also host-defined (and currently inconsistent between crates).
- **(e) prose-dependent definitions** — the `lib.rs` doc calls the model a
  "triple"; constants' meaning and the deletion/mutation contracts live in
  `docs/*.md`, not in the store.
- **(f) cycle-intolerant traversals** — mostly fixed: cascade deletion and
  `delete_query_with` carry visited sets; `RightSequenceWalker` detects cycles
  but errors out; `each_usages_core` remains recursive (bounded by tree height).

### Best ideas to reuse

- `CascadeUsagesResolver` with threaded `visited: &mut Vec<T>` and the
  explicit "Deviation from C#" documentation style.
- Forward references and the split store's external/internal index swap
  ("References to absent IDs use external indexes") — a ready mechanism for
  name-first or lazily-defined entities.
- Zero-sized policy types (`Validate`/`Resolve`/`CascadeResolve`) for
  compile-time selection of uniqueness and usage behaviour.
- `Flow` handlers (`Continue/Break`) and `WriteHandler(before, after)`.
- Sequence walker's `active: HashSet<T>` path tracking (a starting point for
  bisimulation-style cycle handling instead of `CyclicSequence` errors).
- `docs/deletion.md` / `docs/mutation.md` route tables as a model for a
  precise, testable operational semantics.

### Migration path (toward issue #11)

- Promote `LinksConstants` into a `.lino` bootstrap prelude; the host keeps
  only `read/match/write` over `(id: source target)`.
- Add a naming convention as data (e.g. `name: link label-sequence`) on top of
  the existing unicode sequence layer, and let lookups resolve by name or by
  `(source,target)` structure before falling back to slot numbers.
- Change `CyclicSequence` from an error into a coinductive walk (yield the
  back-edge as a link and stop expanding), reusing the `active` set.
- Fix or remove the `Hybrid` external-zero inconsistency, or drop hybrid
  numbers in favour of digits/symbols as links.
- Replace `todo!()` for non-0..3 query shapes with an explicit
  `Error::Unsupported` and document the fixed arity as an intentional kernel
  boundary.

---

## 3. platform-rs (Rust, archived)

### Purpose

Archived (2022-06-07) nightly-Rust prototype workspace of the building blocks
later published as separate crates: `data` (`platform-data 0.1.0-aplha.0`),
`num`, `treesmethods`, `mem`; edition 2018, LGPL-3.0. README content is just
`# platform-rs`.

### Key facts

- Requires nightly features `default_free_fn`, `associated_type_bounds`,
  `try_trait_v2` (e.g. `data/src/flow.rs` implements nightly `Try`).
- `data/src/constants.rs`: `full_new` (`// TODO: refactor this`) builds
  internal range `one()..=Hybrid::half()` when externals are enabled, else
  `one()..=T::MAX`; external range `Some(Hybrid::external_zero()..=T::MAX)`.
  `data/src/hybrid.rs`: `external_zero() = half() - 1` (differs from the
  doublets-rs sequence doc `MAX/2+1`).
  (https://github.com/linksplatform/platform-rs/blob/main/data/src/constants.rs)
- `data/src/point.rs`: `Point<T>{index, size}`;
  `assert!(iter.len() >= 2, "cannot determine link's pointless using only its identifier")`;
  `Index` impl is `panic!("TODO: POINT")`.
- `data/src/links.rs`: trait `Links` with slice-based handlers (ancestor of
  doublets-rs `Links<T>`); `data/src/query.rs`, `data/src/converters.rs`.
- `treesmethods/src/trees/size_balanced_tree_base.rs`: trait
  `SizeBalancedTreeBase<T: Num>` (left/right/size getters/setters, rotations,
  iterative `get_rightest/get_leftest/contains`);
  `trees/recursuionless_size_balanced_tree.rs` (filename typo) with iterative
  `attach_core/detach_core`; `lists/*` absolute/relative circular doubly linked lists.
- `mem/src/mem_traits.rs`: `trait RawMem { ptr, alloc, allocated, occupy, occupied }`
  with `#[deprecated] HOPE_PAGE_SIZE = 8*1024`.
- `num/src/{lib,imp}.rs`: `LinkType` alias over unsigned integer types.

### Foundational gaps

- (a) same fixed `(index, source, target)` assumptions (`Point` requires
  `len() >= 2`); (c) `LinkType` is an unsigned machine integer, ranges are
  numeric; (d) constants and `Hybrid` encoding are host code; (e) only
  `TODO`/`panic!` comments document intent. (b) and (f) not applicable at this
  layer (trees are iterative). Severity low because the repository is archived.

### Best ideas to reuse

- Iterative (recursionless) size-balanced tree `attach_core/detach_core`.
- `RawMem` abstraction separating address arithmetic from storage medium.

### Migration path

- Archived; superseded by the published crates consumed by doublets-rs:
  `platform-data 2.0.0`, `platform-mem 0.4.0`, `platform-trees 0.3.4`,
  `platform-num 0.8.0`. No work recommended here beyond resolving the
  `Hybrid::external_zero` discrepancy in the successor crate.

---

## 4. Documentation

### Purpose

"Documentation and support root repository for all LinksPlatform projects"
(repo description); in practice a small archive of early design notes
(Russian, 2010s), a triplet-era structure explanation, bibliographic notes,
and a JSON/XML/LiNo comparison example. Last push 2022-11-29.

### Key facts

- `README.md` is 90 bytes.
- `doc/Links Structure Explanation.htm` (charset windows-1251) describes a
  **triplet** record: fields `Source, Linker, Target`, a reference to the root
  of the referer tree "по Source/Linker/Target", left/right subtree references,
  referer counts, and "Отметка времени" (timestamp); alternative naming
  `FirstRefererBySource/Linker/Target`, `NextSiblingRefererBy*`,
  `PreviousSiblingRefererBy*`, `ReferersBy*Count`, `Timestamp`. Sample links:
  `(Null [0])`, `(Is a [1])`, `(Is not a [2])`, `(Link [3])`, `(Thing [4])`,
  with `Is a = (Is a, Is a, Link)`, followed by "Тот же самый пример, с
  адресами / числами без текстовых пометок" (the same example with numbers and
  no text labels).
  (https://github.com/linksplatform/Documentation/blob/main/doc/Links%20Structure%20Explanation.htm)
- `doc/Platform.Links.Database.Core.Triplets_mm.odp` and `_new.odp`
  (binary, 18-19 KB) — triplet-era slides; content not inspected (uncertain).
- `doc/Archive/По Ассоциативной структуре данных.txt`: "1. Весь код по
  максимуму должен быть описан внутри базы данных, иными словами вся логика по
  работе с собой же, будет записана внутри себя. 2. Все внешние интерфейсы
  будут заниматься исключительно запуском выполнения с определённого
  фиксированного адреса внутри этой базы данных." (All code should live inside
  the database; external interfaces only start execution at a fixed address.)
  (https://github.com/linksplatform/Documentation/blob/main/doc/Archive/%D0%9F%D0%BE%20%D0%90%D1%81%D1%81%D0%BE%D1%86%D0%B8%D0%B0%D1%82%D0%B8%D0%B2%D0%BD%D0%BE%D0%B9%20%D1%81%D1%82%D1%80%D1%83%D0%BA%D1%82%D1%83%D1%80%D0%B5%20%D0%B4%D0%B0%D0%BD%D0%BD%D1%8B%D1%85.txt)
- `doc/Archive/Net - основы.txt`: requirements "1. смысловая точка",
  "1.1 любая смысловая точка рано или поздно может стать связью" (any semantic
  point may eventually become a link), "2. смысловая связь", "3. доступ ко всем
  ссылающимся связям"; the chicken-and-egg origin problem; "Задача о
  возвращении курсора" (delete children first, or mark-as-meaningless);
  structure `Value / FirstChildByValue / NextSiblingByValue` generalised to
  `Subject, Copula, Object, FirstChildBySubject/Copula/Object,
  NextSiblingBySubject/Copula/Object`; open question "может быть смысловых
  значений должно быть 4, а может быть 5... Действительно ли всё уложится в
  структуру с 3-мя значениями?" and "важен не порядок, а то что эти три понятия
  не разрывны" (SOV/SVO order is irrelevant; the three are inseparable).
- `doc/Archive/Net operations.txt`: `goto/get/set source|verb|target`,
  "create link from [source] { to [current] } by [verb]".
- `doc/faq.txt`: "Q: 32-bit support? A: Нет. Надо жёстко фиксироваться на 64
  бита... Ориентируемся жестко на Intel-архитектуру, 64 бита." Kernel as a
  shared library; connect via mono.
- `doc/Examples/json_xml_lino_comparison/LiNo`: indentation-based lino
  (`empinfo / employees / 1 / name (James Kirk) / age 40 ...`) next to JSON/XML
  equivalents — the only lino artefact in the four repos.
  (https://github.com/linksplatform/Documentation/blob/main/doc/Examples/json_xml_lino_comparison/LiNo)
- `doc/Dependencies/Platform.Data.Doublets.dot`; images
  `sqlite_vs_doublets_*.png`, `CSV export of doublets.png`, `CSV export of sequences.png`.
- `doc/def-informatics.txt` (1991 dictionary excerpts on information,
  semantic information, interpretation); `doc/biblio.txt` (Sedgewick,
  Aho/Hopcroft/Ullman, C99).

### Foundational gaps

- **(a)** The only structural explanation documents the *triplet*
  (`Source, Linker, Target` / `Subject, Copula, Object`) model, not the
  doublet model that the code implements; no doc explains how doublets subsume
  triplets or n-ary links.
- **(b)** None; the notes explicitly want points that become links and
  self-defining `Is a = (Is a, Is a, Link)`.
- **(c)** Examples bake in sequential numeric addresses (`[0]..[4]`) and the
  FAQ fixes the address width to 64-bit Intel.
- **(d)** Timestamp and referer-tree fields are presented as part of the core
  record (host-level primitives).
- **(e)** All definitions are Russian prose in `.txt`/`.htm`/`.odp`; nothing
  is expressed in lino except one unrelated employee example. The vision "all
  logic described inside the database itself" is stated but not realised.
- **(f)** Not applicable (no algorithms), though "Задача о возвращении
  курсора" shows cycle/ownership questions were recognised early.

### Best ideas to reuse

- The self-defining bootstrap example `Is a = (Is a, Is a, Link)`,
  `Link = (Link, Is a, Link)`-style with "the same example with numbers and
  no text labels" — exactly the labels-are-only-labels stance of issue #11.
- "Any semantic point may eventually become a link" and "all logic inside the
  database, host only starts execution at a fixed address" as design axioms.
- The explicit question whether 3 values suffice — the answer in the codebase
  (doublets + sequences) should be written down.

### Migration path

- Add a doublet-era structure explanation (or convert the `.htm`) that shows
  how `(id: source target)` encodes the old `Source/Linker/Target` triple.
- Re-express the bootstrap example (`Null`, `Is a`, `Link`, `Thing`) as a
  `.lino` file so the documentation itself is machine-readable data.
- Record the design axioms from `Net - основы.txt` and `По Ассоциативной
  структуре данных.txt` in English alongside the Russian originals, and link
  them from the meta-ontology case study.

---

## Summary table

| repo | gaps found (letters) | severity | recommended issue title |
|------|----------------------|----------|-------------------------|
| Data.Doublets | a, c, d, e, f | high | Add a data-level naming layer, visited-set cascade deletion, and a `.lino` constants prelude to the C# doublets core |
| doublets-rs | a, c, d, e (f partial) | medium | Make sequence cycles coinductive, move `LinksConstants` to data, and resolve the `Hybrid` external-zero inconsistency |
| platform-rs | a, c, d, e | low (archived) | Archive notice: point readers to platform-data/platform-mem/platform-trees/platform-num |
| Documentation | a, c, d, e | medium | Replace the triplet-era structure explanation with a doublet `.lino` bootstrap and translate the core design axioms |

Uncertain items: exact `LinksConstants`/`Point` source in `Platform.Data`
0.16.1 and `platform-data` 2.0.0 (external packages, not cloned); contents of
the two `.odp` slide decks; whether the C# `LinksCascadeUsagesResolver`
actually overflows on cycles (claimed by doublets-rs docs, not reproduced here
since no code was executed).
