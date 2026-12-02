# Requirements → Solutions (issue #11)

Every requirement stated or implied in issue #11, with the prior art that was
considered, the solution implemented in this pull request, and where it is
verified. Identifiers K1–K22 are also used in [`REQUIREMENTS.md`](../../../REQUIREMENTS.md)
(as R18–R25 groups) and in [`ROADMAP.md`](../../../ROADMAP.md) milestone M6.

Paths are relative to the repository root. "Suite" means a file under
`networks/conformance/` executed by `meta-ontology kernel conformance` and by
`node js/conformance.mjs`.

## A. Vision and architectural invariants

### K1 — Frozen microscopic trust kernel

- **Requirement.** Host code (Rust and JS/WASM) hardcodes only duplet
  storage/indexing, associative pattern matching, cycle-safe
  bisimulation/canonical normalisation and context-relative evaluation.
- **Prior art.** LCF/de Bruijn small trusted kernels (Isabelle, HOL, Lean 4
  kernel); `relative-meta-logic` has a "typed kernel" but loads foundations
  from Rust tables; `meta-language` has a bisimulation-based grammar merge.
  See `research/online-research.md` §5.
- **Solution.** `src/kernel/mod.rs` declares exactly four capabilities:
  `network` (storage), `pattern` + `rules` (matching, rule interpretation),
  `bisimulation` (partition refinement and hashing), `prover` (evaluation).
  `merge`, `rewrite`, `conformance` and `api` are *libraries over the kernel*
  that contain no theory knowledge: the merge module reads its policy from
  data, the rewriter reads lexicons from data, the conformance runner only
  dispatches queries. No string such as `owl`, `zfc`, `Class` or `subClassOf`
  appears in `src/kernel/`; the only reserved names are `rule`, `and`, `not`,
  `pattern`, `lexicon`, `exclusive`, `functional`, `provenance`, `isolated`,
  `conflict` and the `$` variable prefix, all of which are declared in
  `networks/kernel/bootstrap.lino` or `networks/semantics/operational.lino`.
- **Verification.** `grep -rn "owl\|zfc\|rdfs" src/kernel/` returns only
  documentation comments; `tests/integration/kernel.rs` runs the corpus with
  the kernel alone.

### K2 — Everything else as `.lino` data

- **Requirement.** Set theories, type theories, OWL/RDF, merge/conflict
  policies, inference rules and lexicons are mutable `.lino` graphs.
- **Solution.** `networks/theories/{rdf,owl2,zfc,afa,dtt}.lino`,
  `networks/rules/{typing,membership,lists}.lino`,
  `networks/policies/merge.lino`, `networks/lexicon/{ru,es}.lino`,
  `networks/semantics/operational.lino`. Rules use the data idiom
  `r: rule r` / `r: (premises) (conclusions)`.
- **Verification.** Changing a theory changes conformance results without
  recompiling: e.g. removing `exclusive: zfc.regularity afa.anti-foundation`
  from the policy makes the `merge` suite fail (`merge-conflicts` expectation).

### K3 — English-seeded, language-independent core

- **Requirement.** English symbolic names as the default seed; every human
  word is an attachable label link, never identity.
- **Solution.** `networks/kernel/bootstrap.lino` declares the seed vocabulary
  and an English lexicon `en: lexicon en` with entries `en.type: type type`
  (word `type` labels concept `type`), making English one base among others.
  `label: pattern label` / `label: ($label: $word $concept)` is the
  associative type of every lexicon entry.
- **Verification.** Suite `bootstrap.lino`, case
  `words-are-labels-not-identity`; `(conforms (en.type: type type) label) true`.

### K4 — Lossless isomorphic rewriting into other language bases

- **Requirement.** Any ontology, proof or knowledge base is losslessly
  rewritable into another natural or formal language base without altering
  topology or proofs.
- **Prior art.** BCP 47 labelling, Wikidata label/alias practice
  (`research/online-research.md` §12).
- **Solution.** `src/kernel/rewrite.rs`: a `Lexicon` is read from any network
  (`ru.type: тип type`), `render` renames consistently, `check` renders back
  and compares the duplet sets, reporting the structural and named hashes;
  `lossless` means round-trip identity and no two concepts sharing a word,
  `complete` means no name without an entry.
  CLI `kernel render --base ru -l networks/lexicon`; API `render`.
- **Verification.** Suite `bootstrap.lino` renders into `ru` and `es`
  (English plus two other bases); `tests/integration/kernel_cli.rs`
  `render_rewrites_into_another_language_base_losslessly`;
  `js/test/kernel.test.mjs` "rendering into another language base is
  lossless"; `rewrite.rs` unit tests cover ambiguity and missing words.

## B. Core technical requirements

### K5 — Single duplet primitive, n-ary as links of links, zero unary nodes

- **Solution.** `src/kernel/term.rs`: `Term::{Name, Pair, Link}` and
  `Duplet { id, source, target }`. Lists fold left (`(a b c)` =
  `((a b) c)`), so a triple is one pair of pairs. `id: v` is `(id: v v)`
  (a point), never a unary node.
- **Verification.** `term.rs` and `network.rs` unit tests;
  `networks/semantics/operational.lino` records `nesting.left: (a b c) ((a b) c)`
  and suite `semantics.lino` checks it.

### K6 — Self-definition and unrestricted circular definitions

- **Solution.** No well-foundedness check anywhere; `supertypes` and the
  bisimulation use visited sets / partition refinement, so
  `link: link link`, `type: type type`, `a: b a / b: c b / c: a c` all
  terminate.
- **Verification.** Suite `bootstrap.lino` cases `bootstrap-is-self-defining`
  and `circular-definitions-terminate`; `pattern.rs`
  `multiple_inheritance_and_cyclic_closure`.

### K7 — Complete formal encodings: RDF/RDFS, OWL 2, ZFC, AFA, dependent type theory

- **Prior art.** RDF 1.1 Semantics entailment rules, OWL 2 RL rule table,
  ZFC axiom list, Aczel's AFA, Martin-Löf type theory
  (`research/online-research.md` §7–9).
- **Solution.** `networks/theories/rdf.lino` (vocabulary + rdfs2/3/5/7/9/11
  style rules), `owl2.lino` (vocabulary + OWL 2 RL rules: subclass/subproperty
  transitivity, equivalence, inverse, symmetric/transitive properties,
  domain/range, same-as, disjointness contradiction), `zfc.lino` (nine axiom
  schemas as formulas-as-data plus derived membership rules),
  `afa.lino` (anti-foundation and strong extensionality, which axioms it
  replaces/keeps, bisimilar decorations), `dtt.lino` (judgments as links,
  demand-driven bidirectional checking of Π, λ, application, Nat, Bool,
  universes). No prose: the only free text is `note` links that are themselves
  duplets.
- **Verification.** Suites `rdf.lino`, `owl2.lino`, `zfc.lino`, `afa.lino`,
  `dtt.lino`; all five theories load into one network together with the
  bootstrap (`tests/integration/kernel.rs` and the `hash` parity request over
  `networks/`).

### K8 — Native multiple inheritance

- **Solution.** `Network::types_of` returns one type per `x: t x` fact;
  `supertypes` is the cycle-safe closure.
- **Verification.** Suite `bootstrap.lino` case
  `multiple-inheritance-is-native`; suite `owl2.lino` subclass cases.

### K9 — Deterministic, provenance-preserving merge with context isolation

- **Prior art.** PROMPT, SKOS mapping properties, PROV-O, RDF datasets
  (`research/online-research.md` §11).
- **Solution.** `src/kernel/merge.rs`: inputs are `(context, network)` pairs
  merged in order; policy `exclusive: a b` and `functional: p` read from
  data; a conflicting fact is kept under its context-prefixed name
  (`theories.zfc.zfc.regularity`) with `isolated:` and `conflict:` records;
  every output fact gets `provenance: (fact) context`. Output ordering is
  deterministic (input order, then fact order).
- **Verification.** Suite `merge.lino`; CLI test
  `merge_isolates_conflicts_with_provenance`; JS test "merge isolates
  conflicting foundations with provenance"; the parity request merges ZFC and
  AFA identically in both runtimes.

### K10 — Associative pattern type system

- **Prior art.** Williams' Associative Model of Data; Links Theory
  (`research/online-research.md` §10).
- **Solution.** `t: pattern t` plus shape facts `t: ($x: $y $x)`;
  `Network::conforms` matches a term against the shapes of `t` (or of any
  subtype reaching `pattern`), falling back to declared typing.
- **Verification.** Suite `bootstrap.lino` (`label`, `duplet`), suite
  `semantics.lino` (premise shapes), `pattern.rs` `pattern_types_match_by_shape`.

### K11 — Cycle-safe equivalence and provenance prover

- **Prior art.** Kanellakis–Smolka / Paige–Tarjan partition refinement,
  Dovier–Piazza–Policriti bisimulation for non-well-founded sets, co-LP
  (`research/online-research.md` §2–3).
- **Solution.** `src/kernel/bisimulation.rs`: `Partition::refine` iterates
  colour refinement to the coarsest stable partition (structural or named
  mode); `prove_equivalent` returns a `Proof` with `proven`/`refuted` and a
  trace of the colour computation. `Derivation::explain` gives provenance
  chains for derived facts, cycle-safe.
- **Verification.** Suites `bootstrap.lino` (`equivalent link type` proven
  structurally, refuted by name), `afa.lino` (bisimilar hypersets);
  CLI `equivalent`; `bisimulation.rs` unit tests.

### K12 — Circularity and infinite descent

- **Solution.** AFA semantics are data (`afa.lino`); the engine tables facts
  (a fact is derived once), and term growth is cut by `max_depth` with an
  explicit `truncated` count.
- **Verification.** Suite `afa.lino`; suite `paradoxes.lino` case
  `depth-cut-is-reported`; `rules.rs` `unbounded_growth_stops_at_bound`.

### K13 — Paradoxes and contradictions

- **Prior art.** Belnap FOUR, Fitting bilattices, Kripke/Visser fixed points
  (`research/online-research.md` §4).
- **Solution.** `src/kernel/prover.rs`: evidence for and against give
  `true`/`false`/`both`/`neither`; `evaluate_in` restricts to contexts.
  The liar yields `neither` (ungrounded) or `both` when asserted, and never
  pollutes unrelated facts.
- **Verification.** Suite `paradoxes.lino` cases `liar-*` and
  `russell-set-is-relative-to-its-context`; `prover.rs`
  `liar_is_quarantined_not_exploded`.

### K14 — Gödel / Turing undecidability

- **Solution.** `prove` returns `unknown` with reason
  `not-derivable-within-axioms` at a fixed point and `resource-bound` when a
  bound stops the run; bounds are explicit (`--max-facts`, `--max-rounds`,
  `--max-depth`), so the kernel never hangs.
- **Verification.** Suite `paradoxes.lino` case
  `goedel-and-turing-are-explicit`; suite `zfc.lino` case
  `zfc-undecidable-statements-return-unknown`; CLI test
  `prove_prints_trace_and_distinguishes_unknown`; JS test "paradoxes and
  undecidable goals return explicit values".

## C. Portability, identity, self-hosted verification

### K15 — Name-first, namespace-scoped identity; no sequential numeric ids

- **Solution.** `Term::Name(String)` is the only identifier; `Fact.serial` is
  an internal ordinal used only for semi-naive deltas and never serialised.
  Namespaces are dotted names (`owl.Class`, `theories.zfc.zfc.regularity`).
- **Verification.** `kernel normalize` output contains no numbers that were
  not in the input; the `named` hash mode is stable across file order
  (`to_sorted_lino`).

### K16 — Bisimulation-invariant structural identity with optional content hash

- **Solution.** `Partition::network_hash` (sha256 over sorted stable colours)
  gives the `hash` command its value; identical graphs hash identically
  regardless of names (structural mode) or of storage order (both modes).
- **Verification.** Suite `bootstrap.lino` pins the hash of a 3-cycle;
  the same constant is asserted by `tests/integration/kernel_cli.rs` and
  `js/test/kernel.test.mjs`, which is the Rust/JS parity anchor.

### K17 — Self-hosted operational semantics

- **Solution.** `networks/semantics/operational.lino` describes the kernel's
  four capabilities, inputs/outputs, variable prefix, left nesting, rule and
  premise shapes, derivation steps, bounds and verdict vocabulary as duplets,
  and suite `semantics.lino` checks the kernel against that description.
- **Verification.** Suite `semantics.lino`.

### K18 — Language-agnostic conformance corpus verifiable by any runtime

- **Solution.** `networks/conformance/*.lino` with `case:`/`given:`/`include:`
  /`bounds:`/`expect:`; query vocabulary `contains`, `count`, `is-a`,
  `supertypes`, `conforms`, `equivalent`, `same-shape`, `hash`, `render`,
  `lossless`, `missing`, `prove`, `reason`, `value`, `value-in`, `derived`,
  `stop`, `truncated`, `merge-contains`, `merge-conflicts`. Executed by Rust
  (`tests/integration/kernel.rs`, `kernel conformance`) and by Node
  (`js/conformance.mjs`) through the identical JSON request.
- **Verification.** CI job "Kernel Parity (Rust/WASM/JS)".

### K19 — Rust + JS/WASM library and CLI with full parity

- **Solution.** `wasm/` compiles `src/kernel` to `wasm32-unknown-unknown`
  (zero imports, no binding generator) exposing `kernel_run_json`;
  `js/kernel.mjs` loads it; `js/parity.mjs` sends 25 requests covering every
  command (including every conformance suite) to both `meta-ontology kernel api`
  and the WASM build and requires identical responses. `KERNEL_VERSION` is a
  constant shared by all hosts; the host crate version is reported separately.
- **Verification.** `node js/parity.mjs` → `25 requests, 0 differences`;
  CI job.

## D. Ecosystem audit

### K20 — Identify foundational restrictions across thirteen repositories

- **Solution.** Three research reports under `research/` (one per
  organisation) with file/line evidence for categories (a)–(f) per
  repository, severity, and a recommended issue title.

### K21 — Audit report in `docs/case-studies/ecosystem-foundation-audit.md`

- **Solution.** [`../ecosystem-foundation-audit.md`](../ecosystem-foundation-audit.md)
  consolidates the findings, the migration path onto the kernel for each
  repository, and the table of filed issues.

### K22 — Concrete, cross-linked issues in every affected repository

- **Solution.** One issue per affected repository, each citing the file/line
  evidence, the gap categories, the migration path and the link back to
  issue #11 and the audit; the audit table lists their URLs. `platform-rs` is
  archived and receives no issue (documented in the audit).

## E. Process requirements from the issue text

| Requirement | Where |
|-------------|-------|
| Collect data to `docs/case-studies/issue-11` | this folder |
| Deep case study with online research | `research/online-research.md` |
| List every requirement, propose solutions and plans | this file; `docs/plan/08-trust-kernel.md` |
| Check existing components and libraries | `research/online-research.md` §13 (pinned versions) and the "prior art" lines above |
| Prefer fewer parentheses, indented nested style in `.lino` | all files under `networks/` |
| Copy only the best ideas from other repositories | `(Type: Type Type)` self-loops from `ui`/RML, bisimulation merge idea from `meta-language`, foundation registry idea from RML; numeric ids and host tables were deliberately not copied |
