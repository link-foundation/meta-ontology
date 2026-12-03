# Ecosystem foundation audit

Deep audit of the `link-foundation`, `linksplatform` and `link-assistant`
repositories named in [issue #11](https://github.com/link-foundation/meta-ontology/issues/11),
against the duplet-link meta-ontology core delivered in
[pull request #12](https://github.com/link-foundation/meta-ontology/pull/12).
The per-repository evidence (file and line references, commit audited,
"best ideas to reuse") lives in the three research reports under
[`issue-11/research/`](./issue-11/research/); this document consolidates the
findings, states the migration path onto the kernel for each repository, and
records the issues filed.

All repositories were cloned read-only at the commits listed in the research
reports (2026-12-02). Nothing from them was executed.

## Gap categories

| Letter | Restriction | Why it matters for the core |
|--------|-------------|-----------------------------|
| (a) | triple-only or fixed-arity schemas | the core is `(id: source target)` with n-ary as links of links; a fixed triple or a fixed record cannot hold a link whose part is itself a link |
| (b) | ZFC / well-founded / tree-only assumptions | `type: type type` and mutual definitions are first-class; a tree model or an acyclicity check rejects them |
| (c) | numeric-ID coupling | identity must be name-first and bisimulation-invariant; slot numbers, counters and random ids are not identity |
| (d) | hardcoded primitives | every primitive beyond store / match / bisimulate / evaluate must be `.lino` data |
| (e) | prose-dependent definitions | meaning must live in links, with words attached as labels |
| (f) | cycle-intolerant traversals | every walk over links must terminate on cycles and treat them as structure |

Severity: **high** means the restriction blocks adopting the core without a
model change; **medium** means a bounded refactor; **low** means the
repository is already compatible and only needs small additions.

## Summary

| Organisation | Repository | Gaps | Severity | Issue |
|--------------|------------|------|----------|-------|
| link-foundation | relative-meta-logic | (b) high, (d) high, (e) medium, (a) low, (f) low | medium-high | [relative-meta-logic#197](https://github.com/link-foundation/relative-meta-logic/issues/197) |
| link-foundation | meta-language | (c) high, (d) high, (e) high, (b) low, (f) low | high | [meta-language#256](https://github.com/link-foundation/meta-language/issues/256) |
| link-foundation | links-notation | (b) medium, (e) low-medium, (d) low, (f) low; parser behaviours | low | [links-notation#455](https://github.com/link-foundation/links-notation/issues/455) |
| link-foundation | links-client | (a)(b)(c)(d)(f) high, (e) medium | high | [links-client#28](https://github.com/link-foundation/links-client/issues/28) |
| link-foundation | ui | (c) high, (a)(d)(e) medium, (b)(f) low | medium | [ui#299](https://github.com/link-foundation/ui/issues/299) |
| linksplatform | Data.Doublets | (a)(c)(d)(e)(f) | high | [Data.Doublets#593](https://github.com/linksplatform/Data.Doublets/issues/593) |
| linksplatform | doublets-rs | (a)(c)(d)(e), (f) partial | medium | [doublets-rs#100](https://github.com/linksplatform/doublets-rs/issues/100) |
| linksplatform | platform-rs | (a)(c)(d)(e) | low, **archived** | none (see below) |
| linksplatform | Documentation | (a)(c)(d)(e) | medium | [Documentation#36](https://github.com/linksplatform/Documentation/issues/36) |
| link-assistant | formal-ai | (a)(c)(d)(e), (b) minor | medium | [formal-ai#1687](https://github.com/link-assistant/formal-ai/issues/1687) |
| link-assistant | hive-mind | (a)(b)(c)(d)(e) | medium | [hive-mind#4226](https://github.com/link-assistant/hive-mind/issues/4226) |
| link-assistant | agent | (a)(c)(d)(e), (b) uncertain | low | [agent#347](https://github.com/link-assistant/agent/issues/347) |
| link-assistant | law | (a)(b)(c)(d)(e), (f) as missing capability | high | [law#4](https://github.com/link-assistant/law/issues/4) |

## What the core offers each repository

The kernel in `src/kernel/` (and its WASM build) gives every repository the
same four primitives as a library or as the `meta-ontology kernel` CLI / JSON
API: duplet storage with name-first identity, associative pattern matching
and rules as data, bisimulation-based canonical identity and hashing, and
context-relative four-valued evaluation. The bootstrap
`networks/kernel/bootstrap.lino` is the shared vocabulary (`link`, `type`,
`concept`, `term`, `object`, `class`, `merge`, `rule`, `lexicon`, `pattern`,
`context`, `provenance`, `label`). A repository migrates by (1) expressing
its vocabulary as `.lino` loaded through the kernel instead of host
constants, (2) treating any numeric address as a cache keyed by name or
structure, and (3) replacing recursive walks with the kernel's cycle-safe
closures or with worklists carrying visited sets.

## link-foundation

### relative-meta-logic

- **Findings.** `Node::{Leaf, List}` is a value tree keyed by its printed
  string (`key_of`), so a term cannot refer to itself except through a name
  resolved by the host and bisimulation is not expressible (b). The
  aggregator table, root-construct seeds, the three built-in foundations and
  the reserved form names live in `rust/src/full.rs` and
  `js/src/rml-links.mjs` and are duplicated in `lib/self/*.lino` (d); the
  repository's own trust statuses mark most constructs `links-described`
  rather than `self-hosted`. `(description ...)`, `reads` and the semantics
  of each foundation are fixed by `docs/FOUNDATIONS.md` prose (e). The
  evaluator pattern-matches positional triples such as `(x: x is x)` (a).
  Cycle guards reject cycles as errors (f, low).
- **Migration.** Load `lib/self/foundations.lino` as the single source of
  truth (the JS/Rust parity harness already makes this testable); replace
  `Node` with references into a shared duplet store so `key_of` becomes
  structure addressing; give `description`/`reads` label status; treat
  `(s: s is s)` as a coinductive link. Keep `(with-foundation ...)` as the
  context mechanism, which the core's `value-in`/`contexts` already mirrors.
- **Reused here.** The `(foundation ...)` registry (made dynamic and
  redefinable in [relative-meta-logic#184](https://github.com/link-foundation/relative-meta-logic/pull/184))
  became `src/kernel/foundation.rs` and `networks/kernel/foundation.lino`:
  a foundation is declared as links, `extends` another one, repeated
  declarations merge, every binding reports whether it is `host-seed`,
  `links-defined` or `user-overridden`, and an unknown foundation is an
  error rather than a fallback. The default is the simple `core` of
  issue #11. `(with-foundation ...)` corresponds to the `foundation`
  argument every kernel command takes, and relative truth to
  `value-in` / `contexts`.

### meta-language

- **Findings.** `LinkId(u64)` with a `next_id` counter in both runtimes;
  `to_lino`/`from_lino` require integer ids; hundreds of thousands of shipped
  lino lines are addressed by counters; no hash-consing or dedup (c).
  `LinkType` (15 variants), `SELF_DESCRIPTION_ROOTS` (13 roots as static
  Rust), projection role strings and `FORMER_CONCEPT_IDS` are code (d).
  `definition: Option<Arc<str>>` carries English or pseudo-lino such as the
  string `"(Type: Type Type)"` (e). Cycles survive storage but have no
  structural meaning (b, low).
- **Migration.** Canonicalise links by bisimulation on insert (the grammar
  merge already contains a partition refinement), accept named ids in
  `to_lino`/`from_lino`, move the roots into a bootstrap `.lino` shared by
  Rust and JS, and make `(Type: Type Type)` the link rather than a string on
  a link.
- **Reused here.** The bisimulation-based merge idea became
  `src/kernel/bisimulation.rs`.

### links-notation

- **Findings.** Parse output is a forest of trees with unresolved string
  references, so `(Type: Type Type)` has no edge back to its id (b, model
  limitation). The grammar documents lag the package version (e). The
  formatter has no visited set if fed a cyclic in-memory graph (f, low).
  Parser behaviours, measured on the Rust crate 0.32
  (`experiments/lino_parser_limits.rs`, twenty-nine documents): compound ids
  (`(a b): c d`) are not accepted; a tab is not read as indentation, so a
  tab-indented definition silently parses as separate top-level links; a
  parenthesised group continued on the next line reads as
  `(a: ((b) ((b) (c))))`; `//` is not a comment. Three behaviours recorded
  for 0.13 in the first version of this audit (blank lines rejected, no
  comment syntax, no colon inside a reference) no longer hold: blank lines
  and inner colons are accepted and `#` starts a comment. The filed issue
  carries the correction.
- **Migration.** Add an optional resolver layer producing a graph, define the
  duplet normal form for n-ary values, sync `grammar.lino`, and fix or
  document the parser behaviours above. Ids must stay strings.

### links-client

- **Findings.** Numeric-only `Link { id, source, target }` with insertion
  order ids and the `(\d+): (\d+) (\d+)` output regex (a, c); menu trees
  rooted at `parentId = 0` (b); type constants `1000/2000/3000/4000` in three
  languages (d, e); `delete_link_impl` and `getMenuStructure` recurse without
  guards, so `(1: 1 1)` would not terminate (f).
- **Migration.** Name-first references parsed by `links-notation`, type
  markers as a `.lino` file (`menu-item: type menu-item`), worklist
  traversals with visited sets, explicit sequence links instead of anonymous
  chains.

### ui

- **Findings.** `isAddress` requires a safe integer and names live in a
  sidecar (c); `Type`, `Extends`, `Pair`, `Nothing` and value kinds are JS
  literals (d); the `(r: 0 r)`/`(S: T S)` encodings are documented only in
  JSDoc and README (e); ui-links stores pairs with triplets via marker
  encoding (a, medium); documents forbid reference cycles by host code (b).
- **Migration.** Promote names to identity, store the marker vocabulary as a
  `.lino` bootstrap (`Type: Type Type`), express the well-founded document
  constraint as a data rule, and reuse links-view's graph model for the
  meta-ontology viewer.
- **Reused here.** The `(Type: Type Type)` self-loop idiom is the core's
  typing idiom.

## linksplatform

### Data.Doublets

- **Findings.** `Link<T>` is hard-wired to three slots and queries to lengths
  0–3 (a); identity is the slot number with free-list reuse, so an address
  can change meaning across delete/create (c); `Null`, `Any`, `Itself`,
  `Continue`, `Break`, `Skip` and the garbage/point predicates are
  compile-time constants and decorators (d); meaning exists only in XML doc
  comments (e); `LinksCascadeUsagesResolver` recurses without a visited set
  and the Rust port documents the stack overflow on `a -> b -> a` (f).
- **Migration.** Keep the doublet record and `Any`-pattern API; add a naming
  layer as data; stop reusing freed slots in the ontology profile or expose a
  structural hash; move the constants into a `.lino` prelude; port the
  visited-set cascade resolver.

### doublets-rs

- **Findings.** `[T; 3]` links and `todo!()` for other query shapes (a);
  slot-number identity documented as a contract, `source != 0` sentinel (c);
  `LinksConstants` from the external crate and host-defined `Hybrid`
  encoding, inconsistent between crates (d); docs call the model a "triple"
  (e); `CyclicSequence` is an error rather than a coinductive walk (f).
- **Migration.** `.lino` prelude for constants, data-level naming on the
  sequence layer, coinductive cycle handling reusing the `active` set,
  resolve the `Hybrid` external-zero inconsistency, explicit
  `Error::Unsupported` instead of `todo!()`.

### platform-rs (archived)

- **Findings.** Same fixed `(index, source, target)` assumptions, numeric
  ranges, host constants and `TODO`/`panic!` documentation. Superseded by the
  published `platform-data`, `platform-mem`, `platform-trees` and
  `platform-num` crates consumed by doublets-rs.
- **Decision.** No issue filed: the repository is archived and read-only on
  GitHub. The one actionable item (the `Hybrid::external_zero` discrepancy)
  is included in the doublets-rs issue.

### Documentation

- **Findings.** The only structural explanation documents the triplet
  (`Source, Linker, Target`) model, not the doublet model the code implements
  (a); examples bake in sequential addresses and a 64-bit width (c);
  timestamp and referer-tree fields are presented as core (d); all
  definitions are Russian prose in `.txt`/`.htm`/`.odp` (e).
- **Migration.** Add a doublet-era explanation showing how
  `(id: source target)` encodes the old triple, re-express the bootstrap
  example (`Null`, `Is a`, `Link`, `Thing`) as `.lino`, and record the design
  axioms in English alongside the originals.

## link-assistant

### formal-ai

- **Findings.** `SemanticStatement { subject, predicate, object }` and a
  fixed field chain in `memory_event_to_link_record` (a); link-cli addresses
  are `usize` with a persisted sidecar map and record ids include a position
  (c); `MemoryEvent` field names, `Aggregator`/`SourceTier`/`Stance`,
  semantic roles, facet keys and 256 generated `include_str!` constants are
  code (d); `FormalSystem.axioms: BTreeSet<String>` and prose preconditions
  (e). Store-level self-loops (`link / defined-by link`) already exist (b,
  minor); traversals are guarded (f not found).
- **Migration.** Duplet encoding for statements, `.lino` definitions for the
  vocabulary and roles loaded through the core, position-free record
  identity, one embedded registry file, axioms as links.

### hive-mind

- **Findings.** The bot-state lino codec only represents strings, ordered
  objects and arrays of strings (a); every lino use is a strict tree (b);
  tasks use random uuids and `q-1` keys (c); statuses, modes, labels and
  option names are JavaScript (d); the whole product definition is prose
  prompts (e).
- **Migration.** Task vocabulary as `.lino` links validated through the core,
  prompt templates as named links over formal statements, codec extended to
  composite duplets, case-study template as a lino skeleton.

### agent

- **Findings.** Messages, parts, sessions and permissions are fixed zod
  shapes (a); session → message → part is a strict tree (b, bodies not
  read); `Identifier.create` ids are time-ordered with a monotonic counter
  (c); the tool catalogue and prefix table are code (d); tool semantics are
  English `.txt` prompts (e).
- **Migration.** Publish the tool catalogue as `.lino` for formal-ai,
  structure-addressed ids, sessions as duplet links allowing cross-session
  references, one shared configuration vocabulary with hive-mind.

### law

- **Findings.** `LawUnit` is a fixed seven-field record with one `kind` and
  one `parent` (a); `validateDocument` rejects a unit whose parent has not
  appeared earlier, so forward references and multiple parents are
  impossible (b, high); collision repair appends a counter and identity
  depends on parse order and a numeral normaliser (c); jurisdictions,
  formats, kinds and HTML profiles are JavaScript constants (d);
  `legal.basis` and the norm text are prose (e); cycles cannot even be
  represented (f as missing capability).
- **Migration.** Duplet links for `(unit parent)`, `(unit kind)`, cross
  references `(article-7 refers-to article-5)` and amendments, a
  language-neutral law node with labels per language, vocabulary as `.lino`,
  structural ids.

## Cross-cutting observations

1. Every repository that stores links natively (meta-language, Data.Doublets,
   doublets-rs, links-client, ui-links) uses integer slot identity. The core
   shows the alternative: names first, bisimulation colours as the content
   address, integers at most as an index.
2. Every repository with a "self-describing" ambition keeps the seed
   vocabulary in host code (RML tables, `SELF_DESCRIPTION_ROOTS`, ui markers,
   formal-ai roles). `networks/kernel/bootstrap.lino` is a drop-in seed that
   all of them can load.
3. Prose definitions are the most common gap (e). The lexicon mechanism
   (`ru.type: тип type`) demonstrates how words attach to concepts without
   becoming identity, and the `render`/`lossless` check demonstrates how to
   verify that a translation changed nothing.
4. Cycle handling is either an error (RML proofs, doublets-rs sequences, ui
   documents) or absent (links-client, Data.Doublets cascade). The core's
   partition refinement and visited-set closures are reusable as libraries
   through the WASM build without porting Rust.

## Filed issues

Each issue cites the file/line evidence from the research report, lists the
gap categories, states the migration path and links back to issue #11 and
this audit. None uses a closing keyword for issue #11.

| Repository | Issue |
|------------|-------|
| link-foundation/relative-meta-logic | [relative-meta-logic#197](https://github.com/link-foundation/relative-meta-logic/issues/197) |
| link-foundation/meta-language | [meta-language#256](https://github.com/link-foundation/meta-language/issues/256) |
| link-foundation/links-notation | [links-notation#455](https://github.com/link-foundation/links-notation/issues/455) |
| link-foundation/links-client | [links-client#28](https://github.com/link-foundation/links-client/issues/28) |
| link-foundation/ui | [ui#299](https://github.com/link-foundation/ui/issues/299) |
| linksplatform/Data.Doublets | [Data.Doublets#593](https://github.com/linksplatform/Data.Doublets/issues/593) |
| linksplatform/doublets-rs | [doublets-rs#100](https://github.com/linksplatform/doublets-rs/issues/100) |
| linksplatform/Documentation | [Documentation#36](https://github.com/linksplatform/Documentation/issues/36) |
| link-assistant/formal-ai | [formal-ai#1687](https://github.com/link-assistant/formal-ai/issues/1687) |
| link-assistant/hive-mind | [hive-mind#4226](https://github.com/link-assistant/hive-mind/issues/4226) |
| link-assistant/agent | [agent#347](https://github.com/link-assistant/agent/issues/347) |
| link-assistant/law | [law#4](https://github.com/link-assistant/law/issues/4) |
