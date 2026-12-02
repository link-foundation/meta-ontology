# link-assistant ecosystem audit for the duplet-link meta-ontology (issue #11)

Read-only audit of four `link-assistant` repositories, performed as research for
[link-foundation/meta-ontology#11](https://github.com/link-foundation/meta-ontology/issues/11)
(an unrestricted, self-defining duplet-link meta-ontology core).

Method: fresh clones of the default branch of each repository were read with
`grep`/`sed` only. No code from the clones was executed, nothing was installed,
and no remote was modified. Every claim below points at a file (and where
useful a line number) in the clone; anything that was inferred rather than read
is marked **uncertain**.

| Repository | Default branch (verified via `origin/HEAD`) | Audited commit |
| --- | --- | --- |
| `link-assistant/formal-ai` | `main` | `40752e93d` |
| `link-assistant/hive-mind` | `main` | `284977c` |
| `link-assistant/agent` | `main` | `2c39973` |
| `link-assistant/law` | `main` | `74f0761` |

Permalink pattern used throughout: `https://github.com/link-assistant/<repo>/blob/main/<path>`.
Line numbers refer to the audited commits; they drift as the repositories move.

Gap categories (from the issue):

- **(a)** triple-only / fixed-arity schemas
- **(b)** ZFC / tree-only (well-founded, acyclic) restrictions
- **(c)** numeric-ID coupling
- **(d)** hardcoded primitives in host code that should be data
- **(e)** prose-dependent definitions
- **(f)** cycle-intolerant traversals

---

## 1. formal-ai (Rust)

### Purpose

A local, inspectable symbolic assistant: input is normalised into Links
Notation, grounded against Wikidata/Wiktionary/WordNet, matched against seed
rules, and answered from an append-only memory that is mirrored into a
doublets store. It exposes OpenAI-compatible HTTP routes consumed by `agent`
and `hive-mind`.

### Key facts

Scale: 3.4 GB clone, ~134k files, `rust/src` = 111,230 lines, 5,435 `.lino`
files (`data/seed` 270, `data/view/en` 961, `data/cache/wordnet/en` 713,
`data/cache/wikidata/entity` 435, `data/meta/self-ast/src` 248).

Link-foundation dependencies (`rust/Cargo.toml`, lines 59-62, 95, 105):
`lino-arguments 0.4.0`, `lino-objects-codec 0.8.0`, `links-notation 0.23.0`,
`link-calculator 0.22.0`, `link-cli 1.0.0` (optional, enabled by the default
`doublets-native` feature).
<https://github.com/link-assistant/formal-ai/blob/main/rust/Cargo.toml>

**What a statement is.** Two different things, depending on layer:

1. *Formalization triple* (Wikidata-grounded):
   `rust/src/translation/formal_statement.rs` — "Natural and formal surfaces
   are concrete syntaxes of one semantic triple";
   `pub struct SemanticStatement { subject, predicate, object: String }`;
   `meaning()` renders `statement:{predicate}({subject},{object})`;
   surface templates come from
   `embedded/data/seed/formal-language-projections.lino` with slots
   `{subject} {predicate} {object}`.
   `docs/architecture/formalization-and-selection.md` shows the lino shape
   `subject_q "wikidata:Q14660" / predicate_p "wikidata:P31" / object_q ...`.
   <https://github.com/link-assistant/formal-ai/blob/main/rust/src/translation/formal_statement.rs>
   <https://github.com/link-assistant/formal-ai/blob/main/docs/architecture/formalization-and-selection.md>
2. *World-model statement* (truth-bearing):
   `rust/src/world_model.rs` line ~115
   `pub struct Statement { id, text, prior: TruthValue, evidence: Vec<RelativeEvidence>, dependencies: Vec<Dependency>, truth: TruthValue }`
   where `id = stable_id("world_statement", &text)` — a statement *is its text*,
   content-addressed.
   <https://github.com/link-assistant/formal-ai/blob/main/rust/src/world_model.rs>

**Truth / uncertainty.** `rust/src/relative_meta_logic.rs` (modelled on
link-foundation/relative-meta-logic, issue #535): `pub struct TruthValue(f64)`
in [0,1] with `FALSE`/`TRUE`/`UNKNOWN = 0.5`, `negate()`,
`ASSUMED_TRUE_PRIOR = 0.6`, `TRUTH_VALUE_DECIMALS = 6`;
`enum Aggregator { Min, Max, Average, Product, ProbabilisticSum }` (line 106);
`enum SourceTier { OriginalFirstParty, OriginalJournalism, IndependentCorroboration, Unoriginal }` (186);
`enum Stance { Supports, Contradicts, Neutral }` (246);
`struct RelativeEvidence` (269); `struct StatementAssessment` (344).
Selection among candidates uses temperature softmax
(`P(c_i) = exp(score_i/T) / Σ exp(score_j/T)`, `rust/src/probability.rs`), and
`probability_evidence` records carry (target, observation, weight, model,
provenance).
<https://github.com/link-assistant/formal-ai/blob/main/rust/src/relative_meta_logic.rs>

**Identity.** `engine::stable_id(prefix, text)` (delegates to
`web_engine_core::stable_id`) = FNV-1a 64-bit over text, rendered as
`<prefix>_<16 hex>`; the same hash is in `rust/src/event_log.rs:8`.
`data/seed/derivation-schema.lino` states
`answer_id "content-addressed: stable_id over the answer text, shaped answer_<16 hex digits>"`.
Identity is therefore name/content-first — close to what issue #11 wants.
<https://github.com/link-assistant/formal-ai/blob/main/data/seed/derivation-schema.lino>

**How lino is used.** The lino text is "the deterministic projection for
inspection, backup, recovery, and migration" (`docs/architecture/memory.md`);
the authoritative runtime graph is a link-cli doublets store
(`rust/src/link_store.rs:315`
`type NativeLinkCliStorage = link_cli::DoubletsStorage<usize, link_cli::FileMappedUnitStore<usize>>`).
`links_notation::` is imported directly in only two files:
`rust/src/structured_log.rs` and `rust/src/lino_adapters/links_notation.rs`
(the latter is a 0.23 adapter that keeps the unflattened tree and *rejects*
nested inline groups: `unsupported("unsupported_nested_group")`). The seed
corpus is parsed by the repository's own `seed::parser`
("Corpus adoption remains gated on the explicit conformance audit").
<https://github.com/link-assistant/formal-ai/blob/main/rust/src/lino_adapters/links_notation.rs>
<https://github.com/link-assistant/formal-ai/blob/main/docs/architecture/memory.md>

**It already contains a self-defining ontology root in data.**
`data/seed/meanings-ontology.lino`:

```
meanings
  link
    defined-by link
    defined-by link-action
    defined-by any-of-reference
    role ontology_root
    notation links_notation_format
    annotation semantic_gloss
    denotation relation
    connotation concept
    ...
  type
    defined-by link
    defined-by type
    role ontology_type
    self-equation type
```

and `data/seed/meanings-links-root.lino` defines the lino grammar in lino
(`reference: reference-action link`, `reference-action: makes reference point-at link`,
`link-action: makes link from any-of-reference`, `any-of-reference: reference repeatable-from-zero`,
`any-of-link: link repeatable-from-zero`, all with `role links_root`).
`rust/src/seed/roles/language.rs:150-159` documents the stance: "the whole
lexicon is one connected graph rooted at `link` (the relative-meta-logic
'everything is a link' stance). Exactly one meaning carries this role."
`rust/src/seed/meanings.rs:769-795` `reaches_root` walks `defined_by` with a
`seen: BTreeSet` and says explicitly "cycles are expected".
<https://github.com/link-assistant/formal-ai/blob/main/data/seed/meanings-ontology.lino>
<https://github.com/link-assistant/formal-ai/blob/main/data/seed/meanings-links-root.lino>
<https://github.com/link-assistant/formal-ai/blob/main/rust/src/seed/roles/language.rs>
<https://github.com/link-assistant/formal-ai/blob/main/rust/src/seed/meanings.rs>

**Formal vs prose definitions.** `rust/src/formal_system.rs`:
`pub struct FormalSystem { name, universe, interpretation: String, axioms: BTreeSet<String> }`
with the comment "the type does not embed a preferred logic or ontology" — but
axioms are opaque strings. `docs/philosophy.md` states the principle
"Everything is a link" / "A link is a fractal of links".
<https://github.com/link-assistant/formal-ai/blob/main/rust/src/formal_system.rs>
<https://github.com/link-assistant/formal-ai/blob/main/docs/philosophy.md>

**Term census in `rust/src` + `data` + `docs`:** `meta-ontology` appears only in
two benchmark JSON fixtures; `bisimulation` 0; `coinduct` 0;
`relative-meta-logic` 120 files; `meta-language` 297; `ontology` 75;
`triple` 101; `well-founded` 4 (`rust/src/reasoning_standard/trust.rs`,
`rust/src/coding/program_ir.rs`, two seed lino files).

### Foundational gaps

**(a) Fixed-arity schemas.** The formalization layer is subject/predicate/object
only: `SemanticStatement { subject, predicate, object }`
(`rust/src/translation/formal_statement.rs`),
`rust/src/search_fusion_grammar.rs:5 const DEFAULT_ORDER: [&str; 3] = ["subject","predicate","object"]`,
`rust/src/agentic_coding/lexicon.rs:60` "A recognised subject–predicate–object triple",
`rust/src/translation/free_sentence.rs:227 "{subject} {predicate} {object}"`.
The doublets store accepts any link, but the reduction into it is a fixed
chain: `rust/src/link_store.rs:184-258 memory_event_to_link_record` emits
`push_doublet(record_id,"Type"); ("Type","MemoryEvent"); ("MemoryEvent","SubType"); ("SubType",subtype); (subtype,"Value")`
and then one doublet per *named field*. n-ary or nested statements cannot be
expressed without first being flattened to a triple or a field list.

**(b) Well-founded / tree assumptions.** Mostly absent at the store level
(`defined-by link` under `link` is a self-loop; `type / defined-by type`).
Residual: `data/seed/meanings-proof.lino:115` induction
`precondition "a claim ranges over the natural numbers or another well-founded order"` is
a prose precondition, and `rust/src/world_model.rs:~70`
`const MAX_RECALCULATION_PASSES_PER_STATEMENT: usize = 4` bounds dependency
recursion by a constant rather than by a semantic fixpoint criterion.

**(c) Numeric-ID coupling.** The link-cli store addresses links by `usize`;
`rust/src/link_store.rs:329/346 nodes: BTreeMap<String, usize>` and
`fn node_id(&mut self, node: &str) -> Result<usize,_>` (753-763) creates a
`create(0, 0)` point link per string and remembers the address. The map is
persisted as a sidecar because rebuilding it "measured 46.8 seconds of a
47.2-second projection" (comment at 520-560, issue #1106). Record identity also
mixes in a position: `record_id = stable_id("memory_event", &format!("{sequence}:{}:{canonical}", source_id))`
(line ~190) — the same event in a different position gets a different id.

**(d) Hardcoded primitives.** `rust/src/memory.rs:66 pub struct MemoryEvent`
is a closed Rust struct (`id, kind, role, intent, tool, inputs, outputs, content, sent_at, demo_label, conversation_id, conversation_title, evidence, access_count, write_count` + `unknown_fields`);
`link_store.rs` hardcodes the field names `"id","kind","role","intent","tool","inputs","outputs","content","sentAt","demoLabel","conversationId","conversationTitle","evidence","accessCount","writeCount"`.
`rust/src/seed/embedded_registry.rs` is generated from
`data/meta/seed-registry.lino` into 256 `include_str!` constants (e.g.
`AGENT_INFO_LINO`), so adding a seed file is a code regeneration, not a data
change. `relative_meta_logic.rs` fixes `Aggregator`, `SourceTier`, `Stance` as
Rust enums; `engine.rs:97 KNOWLEDGE_SCHEMA_VERSION: &str = "0.2.0"` versions
the schema in code. Semantic roles are Rust constants
(`rust/src/seed/roles/*.rs`, e.g. `ROLE_ONTOLOGY_ROOT = "ontology_root"`),
and the accepted facet keys are a Rust list
(`rust/src/seed/meanings/parse.rs:165-171`, which ends in `"self-equation"`).

**(e) Prose-dependent definitions.** `FormalSystem.axioms: BTreeSet<String>`;
`Statement.text` is the identity of a world-model statement; many seed fields
are prose (`precondition "..."`, `grounding "https://www.w3.org/TR/rdf-schema/#ch_subclassof"` in
`data/seed/formalization-relations.lino`); the architectural source of truth
is markdown (`ARCHITECTURE.md`, `docs/architecture/*.md`,
`docs/source-representation.md`), not lino. Parser constraints of the seed
registry are prose too ("A comment line may not contain a colon").

**(f) Cycle-intolerant traversals.** Not found where it matters: `reaches_root`
is guarded (`seen`), `Context::recalculate` keeps `visited` snapshots and calls
`collapse_cycle` (`world_model.rs:392-404`), and `defined_by` lookups in
`rust/src/solver_handler_units.rs:54-60`, `rust/src/concepts.rs:157`,
`rust/src/skill_compiler.rs:734-743` are single-hop (`iter().find`), so they
cannot loop. **Uncertain:** 43 Rust files contain `visited`; not all were read,
and `rust/src/concept_lookup.rs` uses a `depth: usize` cutoff (lines 66, 192,
245) rather than a visited set.

### Best ideas to reuse

- `data/seed/meanings-ontology.lino`: `link / defined-by link` — a self-defining
  root already expressed as data, with `type / self-equation type`. This is a
  concrete precedent for issue #11's "circular/self definitions allowed".
- `data/seed/meanings-links-root.lino`: Links Notation's own grammar written in
  Links Notation (`reference: reference-action link`).
- Content-addressed identity: `stable_id(prefix, text)` FNV-1a; no sequential
  numbers in any user-facing id.
- `rust/src/world_model_cycles.rs`
  `collapse_truth_cycle(ids, cycle: &[BTreeMap<String, TruthValue>]) -> Option<BTreeMap<..>>`:
  a cycle of truth states is collapsed to its mean as the fixpoint — a
  practical coinductive treatment of circular dependencies.
- `TruthValue` in [0,1] with pluggable aggregators and `UNKNOWN = 0.5`
  (relative-meta-logic): truth as a link property, not a boolean.
- `data/meta/seed-registry.lino` as the manifest of all seeds ("so the
  structure is data, not Rust" in `derivation-schema.lino`).
- Lino as the human-reviewable projection with a binary `.links` sidecar;
  "everything reduces to a link" (`docs/associative-tech-stack.md`).
- `SemanticFacet { kind, meanings }` where the facet kind is itself a meaning
  slug ("This keeps the meta-language recursive", `rust/src/seed/meanings.rs`).

### Migration path onto meta-ontology

- Replace `SemanticStatement {subject, predicate, object}` with a duplet
  encoding (`(statement: (subject predicate) object)` or whatever #11 settles
  on) and drive `formal-language-projections.lino` from arbitrary link shapes
  instead of three named slots.
- Move `MemoryEvent` field names, `Aggregator`/`SourceTier`/`Stance`,
  semantic roles and the facet-key list from Rust constants into `.lino`
  definitions that the meta-ontology core loads; keep only the parser and the
  doublets kernel in Rust.
- Make record identity position-free (drop `sequence` from
  `memory_event_to_link_record`) and treat link-cli `usize` addresses as a
  cache keyed by content/name, never as identity.
- Replace the generated `include_str!` registry with a single embedded
  `seed-registry.lino` loaded through the meta-ontology (one constant instead
  of 256).
- Express `FormalSystem.axioms` and the proof `precondition` fields as links
  rather than strings; then `reaches_root`/`collapse_truth_cycle` become
  generic bisimulation utilities offered by the core.

---

## 2. hive-mind (JavaScript)

### Purpose

An orchestrator that runs Claude Code / Codex / `agent` (and `formal-ai`) in
Docker to solve GitHub issues end-to-end, plus a Telegram bot and a
hive-manager that schedules and recovers tasks.

### Key facts

- `package.json`: `@link-assistant/hive-mind` v2.51.1; deps
  `@link-foundation/sensitive-data-sanitizer ^1.0.0` (line 95),
  `lino-arguments ^0.4.1` (104), `lino-i18n ^0.6.1` (105).
  `lino-objects-codec` is `require`d lazily in
  `src/hive-manager/task/lib/read-execution-store.mjs:52` and
  `src/hive-manager/task/lib/record-repair.mjs:119` to decode start-command's
  `executions.lino`.
  <https://github.com/link-assistant/hive-mind/blob/main/package.json>
- `.lino` files: `locales/{en,hi,ru,zh}.lino` (851 lines each),
  `locales/prompts/{en,hi,ru,zh}.lino`, `locales/prompts/templates.en.lino`
  (320), `live.en.lino` (97), `recovery.en.lino` (72), `additional.en.lino`
  (93). Shape is a nested key tree with `{{param}}` placeholders, e.g.
  `en / prompt / templates / agent-prompts / buildUserPrompt / text2 "Issue to solve: {{value1}}"`.
  `locales/README.md`: "`src/locale-catalogs.lib.mjs` recursively merges these
  files using the existing `lino-i18n` parser" and rejects conflicting keys.
  <https://github.com/link-assistant/hive-mind/blob/main/locales/prompts/templates.en.lino>
  <https://github.com/link-assistant/hive-mind/blob/main/locales/README.md>
- Bot state is dual-stored in lino **and** a link-cli doublets store:
  `src/bot-state-store.lib.mjs:4-16` — "`<stateDir>/hive-mind-state.lino`:
  indented Links Notation ... `<stateDir>/hive-mind-state.links`: a link-cli
  (`clink`) doublets store with the transactions log enabled. Writes go to
  `.lino` first, then to link-cli". `src/bot-state-lino.lib.mjs` encodes a
  "string tree" (string | ordered object | array of strings) with a `~b64_`
  escape.
  <https://github.com/link-assistant/hive-mind/blob/main/src/bot-state-store.lib.mjs>
  <https://github.com/link-assistant/hive-mind/blob/main/src/bot-state-lino.lib.mjs>
- Task state is JSON: `src/hive-manager/task/recover-failed.mjs` checks
  `task.uuid` against a UUID pattern and `task.status` in
  `'executed' | 'executing' | 'failed'`; `src/hive-manager/storage/cleanup.mjs`
  uses `readJson`/`save` (`JSON.stringify` + fsync + rename). No
  `*.schema.json` exists; grep for `ontology` / `knowledge graph` in `src` and
  `docs` returned nothing.
- Prompts are built in `src/*.prompts.lib.mjs` and `src/solve.*.lib.mjs`
  (e.g. `src/solve.auto-pr.lib.mjs:137 "Issue to solve: ${issueUrl}"`) from
  the lino catalogs; the system vocabulary (statuses, flags, labels such as
  `formal-ai-draft`) is JavaScript constants.
- formal-ai integration: `src/formal-ai-sidecar.lib.mjs` (leases, Docker
  internal network, persistent `hive-mind-formal-ai-memory` volume),
  `Dockerfile.formal-ai`, `docs/FORMAL-AI-DRAFTS.md` (every opened issue gets
  one `solve --model formal-ai` attempt; commits carry `Formal-AI-Session`,
  `Formal-AI-Model`, `Formal-AI-Evidence`, `Formal-AI-Pull-Request` trailers).
  <https://github.com/link-assistant/hive-mind/blob/main/docs/FORMAL-AI-DRAFTS.md>
- Documentation (`docs/VISION.md`, `docs/FEATURES.md`, `docs/flow.md`,
  `case-studies/`) is prose markdown in four languages.

### Foundational gaps

**(a)** No triple schema; but the lino codec in `bot-state-lino.lib.mjs` is
restricted to "a string, an object (ordered keys) or an array of strings" —
links whose source or target is itself a composite link are not representable
("A container whose children are all leaves is an array; otherwise it is an
object").

**(b)** All lino uses are strict trees: i18n key paths, prompt template keys,
bot state. No cross-references between keys exist, so cycles are impossible by
construction rather than by handling.

**(c)** Tasks are identified by `uuid` (random) and GitHub numbers; bot state
rows by `q-1`-style keys. Not sequential-numeric, but not structure-addressed
either — nothing can be looked up by what it *is*.

**(d)** Task statuses, modes, labels, CLI option names and the shape of a
"task" live in JavaScript (`recover-failed.mjs`, `cleanup.mjs`,
`src/cli-arguments.lib.mjs` via `lino-arguments` yargs). Only the *strings*
moved into lino; the *vocabulary* did not.

**(e)** High. The whole product definition is prose: prompts
(`templates.en.lino` text1..textN are opaque English sentences), the
case-study template, `docs/VISION.md`, `docs/FEATURES.md`. A prompt such as
"Fix every failing check, including failures that also happen on the default
branch" has no formal counterpart that `formal-ai` could consume.

**(f)** No graph traversals found (JSON/tree only). Not applicable.

### Best ideas to reuse

- Dual store `.lino` + link-cli with "lino written first, link-cli repaired on
  next write" (`bot-state-store.lib.mjs`): a concrete transactional pattern for
  a lino-authoritative system.
- Four-language catalogs where "the locale header, rather than the filename,
  identifies the language" (`locales/README.md`): labels are data, keys are
  language-neutral — exactly #11's "words are only labels".
- Strict-merge of lino catalogs that rejects conflicting keys (vs upstream
  last-file-wins).
- Formal-AI commit trailers and evidence bundles as provenance links.

### Migration path onto meta-ontology

- Define the hive-mind task vocabulary (task, status values, modes, labels,
  flags) as `.lino` links loaded by a meta-ontology core; have
  `recover-failed.mjs`/`cleanup.mjs` validate against it instead of literal
  string comparisons.
- Turn `templates.en.lino` `textN` leaves into named links whose targets are
  semantic statements (the same `SemanticStatement`-free shape formal-ai
  adopts), so prompts become projections of formal requirements with English
  as one label set.
- Extend `bot-state-lino.lib.mjs` from "string tree" to arbitrary duplet links
  (allow composite sources/targets) so the link-cli copy stores structure, not
  only strings.
- Express the case-study template (`case-studies/`) as a lino skeleton with
  links to requirement ids, replacing markdown headings as the schema.

---

## 3. agent (JavaScript / Bun, Rust WIP)

### Purpose

"A minimal, public domain AI CLI agent compatible with OpenCode's JSON
interface" (`README.md`); the JS implementation under `js/` is production, the
Rust one under `rust/` is work in progress.

### Key facts

- `js/package.json:108 lino-arguments ^0.4.1`, `:109 lino-objects-codec ^0.9.5`.
  `rust/Cargo.toml` has no lino or doublets dependency (clap, serde, tokio,
  reqwest, ...).
  <https://github.com/link-assistant/agent/blob/main/js/package.json>
- lino usage: configuration via `makeConfig`/`getenv` from `lino-arguments`
  (`js/src/config/config.ts:23`, `js/src/index.js:880-918`,
  `js/src/mcp/index.ts:104`), and the provider response cache
  (`js/src/provider/cache.ts:6-58`: "Cached responses are stored using Links
  Notation format (.lino files)" via `encode`/`decode` from
  `lino-objects-codec`, path `CACHE_ROOT/provider/model/<key>.lino`).
  <https://github.com/link-assistant/agent/blob/main/js/src/provider/cache.ts>
  <https://github.com/link-assistant/agent/blob/main/js/src/config/config.ts>
- No `.lino` files are committed; `data/` holds only
  `data/tests/prompts/{system-override,append-message}.txt`.
- Identity: `js/src/id/id.ts` — prefixes `ses`/`msg`/`per`/`usr`/`prt`,
  `LENGTH = 26`, monotonic timestamp + counter + `randomBase62`
  (`let lastTimestamp = 0; let counter = 0;`).
  <https://github.com/link-assistant/agent/blob/main/js/src/id/id.ts>
- Storage: `js/src/storage/storage.ts` — JSON files under
  `storage/session/message/*/*.json` with a `MIGRATIONS: Migration[]` list;
  schemas are zod objects in TypeScript.
- Tool definitions are prose: `js/src/tool/{bash,batch,codesearch,edit,glob,grep,ls,multiedit,patch,read,task,todoread,todowrite,webfetch,websearch,write}.txt`
  (e.g. `todowrite.txt`: "Use this tool to create and manage a structured task
  list..."). Permissions are JSON-driven (`docs/permissions.md`).
- formal-ai integration: `docs/formal-ai.md` — selectors `formal-ai`,
  `formal-ai/formal-ai`, `@link-assistant/formal-ai`, `formalai/formal-ai`,
  all sent as model id `formal-ai` to the OpenAI-compatible server.
  <https://github.com/link-assistant/agent/blob/main/docs/formal-ai.md>
- No formal ontology or knowledge representation of its own was found.

### Foundational gaps

**(a)** Messages, parts, sessions and permissions are fixed zod/TypeScript
shapes (OpenCode-compatible JSON); no generic link type exists.

**(b)** Session → message → part is a strict tree; `session/compaction.ts`,
`summary.ts` and `revert.ts` operate on that tree (**uncertain**: bodies were
not read, only file names).

**(c)** `Identifier.create` ids are time-ordered random tokens with a
*monotonic counter* (`counter` in `id.ts`) — ordering-coupled identity, the
opposite of structure-addressing.

**(d)** The tool vocabulary (16 tools) and the `prefixes` table are code; a
new tool is a new `.ts` + `.txt` pair.

**(e)** High. All tool semantics are English `.txt` prompts; permission
semantics are markdown + JSON.

**(f)** No graph traversal found. Not applicable.

### Best ideas to reuse

- Response cache in `.lino` via `lino-objects-codec` with a normalisation
  layer for older schema versions (`cache.ts:81`).
- Explicit storage migrations list (`storage.ts MIGRATIONS`) — the same idea
  can version a lino corpus.
- `lino-arguments` precedence "CLI args > env vars > .lenv > defaults"
  (`index.js:918`) as the single config entry point.

### Migration path onto meta-ontology

- Publish the tool catalog (`js/src/tool/*.txt` + parameter schemas) as
  `.lino` links so `formal-ai` (which `agent` already drives via
  `docs/formal-ai.md`) can read the tools formally rather than as prose.
- Replace `Identifier` monotonic ids for messages/parts with content/structure
  addressing where possible (keep time as a link property, not in the id).
- Represent the session/message/part tree as duplet links in the same
  `.lino` cache directory, enabling cross-session links (a part referencing a
  prior session) that the current tree forbids.
- Share one `lino` configuration vocabulary with hive-mind (both use
  `lino-arguments`), defined once as data.

---

## 4. law (JavaScript)

### Purpose

A static laws browser (<https://link-assistant.github.io/law/>) that mirrors or
links to primary legal sources (US, EU in 24 languages, CN, IN, RU, GE),
converts them into one unified unit model, and publishes `laws/<key>.json.gz`
plus HTML with stable anchors.

### Key facts

- `package.json` name is still `@link-foundation/example-package-name`
  v0.11.31 (template repository re-used); `bin law → bin/law.js`; `files`
  includes `data/registry.lino`.
  <https://github.com/link-assistant/law/blob/main/package.json>
- Registry and catalog are lino. `data/registry.lino` (249 lines) has a
  `sources:` block (e.g. `us-olrc`, `eu-cellar`, `cn-npc blocked`,
  `in-indiacode blocked`) each with `jurisdiction`, `homepage`, `terms`,
  `cors`, and `legal: { status, mirror, basis '<prose>', basisUrl, attribution }`,
  and a `documents:` block (`us/constitution`, `eu/treaties`,
  `eu/gdpr celex 32016R0679`, `eu/ai-act celex 32024R1689`) with
  `source/title/languages/format/profile/selector/url/sourceUrl/priority`.
  `data/catalog.lino` (1585 lines, CI-written) lists
  `documents: / cn/constitution/zh: / title / jurisdiction CN / language zh / source / mode mirror / status ok / units 157 / sha256 / updated / sourceUrl`.
  <https://github.com/link-assistant/law/blob/main/data/registry.lino>
  <https://github.com/link-assistant/law/blob/main/data/catalog.lino>
- Unified model, `src/law/model.js:1-31`: "A document is a flat, ordered list
  of units. Hierarchy is carried by `parent` (unit id) and `level` (0 = top).
  Every unit id is unique inside its document and doubles as the HTML anchor,
  so `<document url>#<unit id>` is a stable reference." `LawUnit = { id, kind, num?, heading?, text?, parent, level }`;
  `LawDocument = { id, jurisdiction, source, language, title, sourceUrl, version?, retrievedAt?, sha256?, units }`;
  `MODEL_VERSION = 1`.
  <https://github.com/link-assistant/law/blob/main/src/law/model.js>
- Identity of a unit: `unitId(kind, num) = `${slug(kind)}-${slug(num)}``;
  `src/law/text.js:153` "Normalize a unit number for use in ids: Roman/Chinese/words → Arabic".
  Collisions are renamed in `finalizeUnits` (`model.js:53-79`):
  `id = parent ? `${parent}-${item.id}` : item.id; ... id = `${base}-${counter}``.
- Lino parsing: `src/law/lino.js:fromLino` uses `new Parser().parse(text)`
  from `links-notation` and `encode` from `lino-objects-codec`; it maps
  `key:` + children to objects and `k v` to key/value, with `listKeys`
  (`LIST_KEYS = ['languages','pages']` in `registry.js:8`) to force arrays.
  `src/law/site.js:289` "Links Notation references are single-line."
- Hierarchy is built by rule profiles (`src/law/convert/structure.js`,
  `profiles.js`) from HTML blocks; `JURISDICTIONS = ['US','EU','CN','IN','RU','GE']`
  and `FORMATS = ['html','uslm','ecfr','pdf']` are constants in
  `src/law/registry.js:10-12`.
- Multilingual: one document key per language (`documentTargets` →
  `key: `${id}/${lang}``, `registry.js:118-143`); `ISO3` map for the EU
  Publications Office; the EU AI Act is 24 parallel documents with no link
  between the `article-5` of `eu/ai-act/en` and of `eu/ai-act/fr` other than
  the shared anchor string.
- Cross references: grep for `href|anchor|reference|cite` in
  `src/law/render.js` shows only parent/child anchors, contents lists, the
  `legal.basisUrl` and `sourceUrl`. No citation/cross-reference field exists in
  the model.
- `docs/case-studies/issue-1/README.md`: R13 "all metadata as Links Notation
  parsed with `links-notation`"; "The flat parent/level list is the same shape
  as a links network (unit → parent)".
  <https://github.com/link-assistant/law/blob/main/docs/case-studies/issue-1/README.md>

### Foundational gaps

**(a)** `LawUnit` is a fixed seven-field record; a provision that is
simultaneously an amendment of another law, a definition, and a transitional
rule has exactly one `kind` and one `parent`.

**(b)** High. The model is a single-parent tree: `parent: string|null`,
`level: number`; `validateDocument` (`model.js:112-124`) rejects a unit whose
parent has not appeared *earlier in the list* ("unit ${item.id} has unknown
parent ${item.parent}"), so forward references and shared/multiple parents
are structurally impossible. Real law is a graph (definitions referenced from
many articles, "Article 5 applies mutatis mutandis", amendments pointing at
other acts, recitals ↔ articles); none of this can be stored.

**(c)** Medium. Ids are human-readable slugs, but collision repair appends a
*counter* (`${base}-${counter}`), and the number normaliser rewrites
Roman/Chinese numerals to Arabic — identity depends on the parse order and on
a normaliser, not on structure. Also `MODEL_VERSION = 1` is a numeric schema
version in code.

**(d)** `JURISDICTIONS`, `FORMATS`, `CONVERTIBLE`, `ISO3`, `LIST_KEYS`, unit
`kind` vocabulary (`title | part | chapter | section | article | …`) and the
HTML profiles are JavaScript constants. `registry.lino` names a `profile`
but its rules live in `src/law/convert/profiles.js`.

**(e)** `legal.basis` is prose quoted in lino (e.g. the legal grounds for
mirroring each source); the legal analysis table lives in the case-study
markdown; unit `text` is the only carrier of the norm itself.

**(f)** The pipeline never traverses parents recursively (flat list with
`level`), so no infinite loop is possible, but for the same reason a cycle
(a unit that is its own ancestor via references) cannot even be represented.
Not applicable as a bug; applicable as a missing capability.

### Best ideas to reuse

- All metadata in lino (`registry.lino`, `catalog.lino`) with the browser and
  CI reading the same file.
- Stable anchors as identity (`<document url>#<unit id>`), and a `sha256` of
  the source bytes on every document — provenance as data.
- Per-source legal `status/mirror/basis/basisUrl/attribution` block: every
  dataset carries its own licence link.
- "Document key = `<jurisdiction>/<law>/<lang>`": the law itself is a
  language-neutral id; languages are labels (half-way to #11's principle).

### Migration path onto meta-ontology

- Replace `parent`/`level` with duplet links `(unit parent)`, `(unit kind)`,
  `(unit num)` so a unit can have several structural and semantic parents and
  forward references become legal.
- Add cross-reference links `(article-7 refers-to article-5)`,
  `(amendment-x amends eu/gdpr/article-17)` and let the viewer render them;
  this is the single biggest capability unlock and directly needs cycle
  tolerance (bisimulation over mutual references).
- Make the language-neutral law node the identity and attach
  `(eu/ai-act/article-5 label-en "...")`, `(... label-fr "...")` as labels,
  instead of 24 parallel documents.
- Move `JURISDICTIONS`, `FORMATS`, `kind` vocabulary and conversion profiles
  into `.lino` so a new jurisdiction is a data change.
- Derive unit ids from structure (law + position + kind) rather than from a
  counter-suffixed slug, and drop `MODEL_VERSION` in favour of a versioned
  ontology link.

---

## Summary table

| repo | gaps found (letters) | severity | recommended issue title |
| --- | --- | --- | --- |
| formal-ai | a, c, d, e (b minor; f not found, partially uncertain) | medium | "Generalise SemanticStatement triples and MemoryEvent fields to duplet links; load roles/aggregators/seed registry from .lino instead of Rust constants" |
| hive-mind | a (lino string-tree codec), b (trees only), c, d, e | medium | "Define task/status/flag vocabulary and prompt templates as meta-ontology links; extend bot-state lino codec to composite duplet links" |
| agent | a, b (uncertain), c, d, e | low | "Publish tool catalog and session/message model as .lino duplet links consumable by formal-ai" |
| law | a, b, c, d, e (f as missing capability) | high | "Replace single-parent unit tree with duplet links to support cross references, multiple parents and language-neutral law identity" |

Severity reflects how much the repository's *purpose* is limited by the gap:
`law` cannot represent real legal cross references at all; `formal-ai` already
holds a self-defining `link` root in data but still bottlenecks on triples and
Rust-side primitives; `hive-mind` and `agent` are operational tools whose
knowledge is almost entirely prose, so the meta-ontology would add capability
rather than remove a blocker.

## Cross-repository observations

- `formal-ai` is the only repository with an explicit ontology, and it already
  encodes the issue #11 stance in data (`link / defined-by link`,
  `type / self-equation type`, `reaches_root` with "cycles are expected"). A
  meta-ontology core should be validated against
  `data/seed/meanings-ontology.lino` and `meanings-links-root.lino` first.
- Three of four repositories depend on `lino-arguments`; two on
  `lino-objects-codec`; two (`formal-ai`, `hive-mind`) mirror lino into a
  link-cli doublets store. The ecosystem already treats lino as the portable
  projection and doublets as the kernel, which matches the issue's "tiny host
  kernel, everything else is `.lino` data".
- The words `bisimulation` and `coinduction` do not appear in any of the four
  repositories; `meta-ontology` appears only in two formal-ai benchmark
  fixtures. The vocabulary of issue #11 is new to the ecosystem.
- Nothing in any repository was executed; all findings are from reading
  files at the audited commits.
