# Requirements → Solutions (issue #11)

Every requirement stated or implied in issue #11 and in the review of pull
request #12, with the prior art that was considered, the solution implemented
in this pull request, and where it is verified. Identifiers K1–K32 are also
used in [`REQUIREMENTS.md`](../../../REQUIREMENTS.md) (as groups R18–R32) and
in [`ROADMAP.md`](../../../ROADMAP.md) milestone M6.

K1–K22 come from the issue text. K23–K27 come from the first review comment
on the pull request, which asked for redefinable foundations, proofs about
the ontology itself, import and merge of the published ontologies, one
definition per name in the notation, and one consistent vision across the
repository. K28 and K29 come from the second review comment, which asked
that a definition and a description not be mixed, that a union type be
defined with `or`, and that everything done wrong in this pull request be
documented as bad, better and best. K30–K32 come from the third review
comment, which asked that everything be configurable and replaceable, that
the ontologies of every popular format be imported, converted and merged in
full, and that the meta ontology be a basis for deep formal and
natural-language parsing.

Paths are relative to the repository root. "Suite" means a file under
`networks/conformance/` executed by `meta-ontology kernel conformance` and by
`node js/tests/conformance.mjs`. Design details are in
[`architecture.md`](architecture.md).

## A. Vision and architectural invariants

### K1 — Frozen microscopic trust kernel

- **Requirement.** Host code (Rust and JS/WASM) hardcodes only duplet
  storage/indexing, associative pattern matching, cycle-safe
  bisimulation/canonical normalisation and context-relative evaluation.
- **Prior art.** LCF/de Bruijn small trusted kernels (Isabelle, HOL, Lean 4
  kernel); `relative-meta-logic` has a "typed kernel" and a `(foundation ...)`
  registry; `meta-language` has a bisimulation-based grammar merge.
  See `research/online-research.md` §5.
- **Solution.** `src/kernel/mod.rs` declares exactly four capabilities:
  storage (`term`, `network`, read and written by `notation`), matching
  (`pattern`, driven by `rules`), bisimulation and hashing (`bisimulation`),
  evaluation (`prover`). `foundation`, `merge`, `rewrite`, `conformance` and
  `api` are *libraries over the kernel* that contain no theory knowledge: the
  foundation is read from links, the merge module reads its policy from data,
  the rewriter reads lexicons from data, the conformance runner only
  dispatches queries. The importers of foreign formats are a separate module,
  `src/import`, outside the kernel: they can only produce links.
  No word is hardcoded either. The words the kernel reacts to (`and`, `or`,
  `not`, `rule`, `pattern`, `lexicon`, the merge words, the names of the truth
  values and of the verdicts, the three bounds) are the 23 *roles* of the
  foundation in force (K23), and a foundation written as links rebinds any of
  them. The only fixed lexical convention is the `$` prefix of a variable.
- **Verification.** `grep -rn "owl\|zfc\|rdfs" src/kernel/` returns only
  documentation comments and unit tests; `tests/integration/kernel.rs` runs
  the corpus with the kernel alone; suite `foundations.lino` case
  `a-foundation-renames-the-notation` reads the same definitions with `&`,
  `|` and `~` in place of `and`, `or` and `not`.

### K2 — Everything else as `.lino` data

- **Requirement.** Set theories, type theories, OWL/RDF, merge/conflict
  policies, inference rules and lexicons are mutable `.lino` graphs.
- **Solution.** Forty-three files under `networks/`:
  `theories/{rdf,owl2,zfc,afa,dtt}.lino`,
  `rules/{typing,membership,lists,alternatives}.lino`,
  `policies/merge.lino`, `lexicon/{ru,es}.lino`,
  `kernel/{bootstrap,foundation}.lino`,
  `foundations/{closed-world,kleene,paraconsistent,small,symbolic}.lino`,
  `semantics/operational.lino`, `theorems/self.lino`,
  `alignments/upper.lino`, `prefixes/well-known.lino`,
  `grammar/{parser,en,ru,es,arithmetic}.lino` and the fifteen suites of
  `conformance/`.
  A rule is one definition, `kind premises conclusions`:

  ```lino
  alignments.instance: rule (and ($x (rdf.type $c)) ($c (rdfs.subClassOf $d))) ($x (rdf.type $d))
  ```

- **Verification.** Changing a theory changes conformance results without
  recompiling: e.g. removing `zfc.regularity afa.anti-foundation` from the
  `exclusive` block of the policy makes the `merge` suite fail
  (`merge-conflicts` expectation). `tests/integration/kernel.rs`
  `every_network_file_parses_and_is_non_empty` and
  `every_network_file_reads_back_from_its_own_serialisation`.

### K3 — English-seeded, language-independent core

- **Requirement.** English symbolic names as the default seed; every human
  word is an attachable label link, never identity.
- **Solution.** `networks/kernel/bootstrap.lino` declares the seed vocabulary
  (`link`, `type`, `concept`, `term`, `object`, `class`, `merge`, `rule`,
  `lexicon`, `pattern`, `context`, `provenance`) and an English lexicon
  `en: lexicon en` with entries `en.type: type type` (word `type` labels
  concept `type`), making English one base among others. The pattern type
  `label`, whose shape is `($label: $word $concept)`, is the associative type
  of every lexicon entry.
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
  `complete` means no name without an entry. The foundation is rendered with
  the network, so the rewritten text is read with the rewritten words (`и`
  for `and`, `доказано` for `proven`), and a proof made after the rewriting
  is the rewriting of the proof.
  `networks/lexicon/ru.lino` and `es.lino` carry 482 entries each: every name
  of every network of the repository that is not the identifier of a
  published standard (`rdfs.subClassOf`, `owl.Thing`, the W3C rule names).
  CLI `kernel render --base ru -l networks/lexicon`; API `render`.
- **Verification.** Suite `lexicons.lino` (seven cases): one word per name in
  each language, no word shared by two names, identifiers of standards keep
  their spelling, and `proofs-in-set-theory-survive-rewriting`,
  `proofs-in-type-theory-survive-rewriting`,
  `values-of-a-contradiction-survive-rewriting` prove the same goals with the
  same verdicts on both sides of the rewriting.
  `tests/integration/kernel.rs`
  `the_lexicons_name_the_whole_ontology_in_two_more_languages` renders every
  context of `networks/` into both languages and requires a lossless round
  trip with the structural hash unchanged;
  `tests/integration/kernel_cli.rs`
  `render_rewrites_into_another_language_base_losslessly`;
  `js/tests/kernel.test.mjs` "rendering into another language base is
  lossless"; `rewrite.rs` unit tests cover ambiguity and missing words.

## B. Core technical requirements

### K5 — Single duplet primitive, n-ary as links of links, zero unary nodes

- **Solution.** `src/kernel/term.rs`: `Term::{Name, Pair, Link}` and
  `Duplet { id, source, target }`. Lists fold left (`(a b c)` =
  `((a b) c)`), so a triple is one pair of pairs. `id: v` is `(id: v v)`
  (a point), never a unary node. A term is immutable and its parts are
  shared, so a copy of a term is a reference to it: a description
  `(x (p o))` shows `(p o)` in its id and as its target and holds it once.
- **Verification.** `term.rs` and `network.rs` unit tests
  (`a_copy_of_a_term_shares_its_parts` for the sharing);
  `networks/semantics/operational.lino` records the left nesting and suite
  `semantics.lino` checks it (`lists-nest-to-the-left`).

### K6 — Self-definition and unrestricted circular definitions

- **Solution.** No well-foundedness check anywhere; `supertypes` and the
  bisimulation use visited sets / partition refinement, so
  `link: link link`, `type: type type`, `a: b a / b: c b / c: a c` all
  terminate.
- **Verification.** Suite `bootstrap.lino` cases `bootstrap-is-self-defining`
  and `circular-definitions-terminate`; `pattern.rs`
  `multiple_inheritance_and_cyclic_closure`. That the core defines every word
  it uses is itself proven as a theorem (K24).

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
  `supertypes` is the cycle-safe closure. The parents are the members of one
  definition and none of them is "the" type (K26).
- **Verification.** Suite `bootstrap.lino` case
  `multiple-inheritance-is-native`; suite `notation.lino` case
  `multiple-inheritance-is-one-definition`; suite `owl2.lino` subclass cases.

### K9 — Deterministic, provenance-preserving merge with context isolation

- **Prior art.** PROMPT, SKOS mapping properties, PROV-O, RDF datasets
  (`research/online-research.md` §11).
- **Solution.** `src/kernel/merge.rs`: inputs are `(context, network)` pairs
  merged in order; a `Policy` is read from data (`networks/policies/merge.lino`:
  the pairs that cannot hold together indented under the word `exclusive`,
  and the properties with one value under `functional`). When two inputs
  conflict, *both* sides are kept, each under its context-prefixed name
  (`a.capital`, `b.capital`), and `isolated` and `conflict` describe those
  names. What describes an isolated link follows it: a description of an
  isolated description points at the scoped link, and every fact of the
  context that defined an isolated name uses the scoped name. Every output
  fact is described by `provenance context`, once per
  input that stated it: indented under a description, and after the
  definition written in doubled parentheses,
  `((set: type set)) (provenance a)`. Output ordering
  is deterministic (input order, then fact order). An input may be a foreign
  ontology file: it is imported first (K25).
- **Verification.** Suite `merge.lino` (four cases, including order
  independence of the conflicts and
  `what-describes-an-isolated-link-follows-it`); suite `alignments.lino` case
  `merged-ontologies-keep-where-every-link-came-from`; CLI test
  `merge_isolates_conflicts_with_provenance`; `tests/integration/import.rs`
  `foreign_ontologies_merge_into_one_network_with_provenance`; JS test "merge
  isolates conflicting foundations with provenance"; the parity requests merge
  ZFC and AFA identically in both runtimes.

### K10 — Associative pattern type system

- **Prior art.** Williams' Associative Model of Data; Links Theory
  (`research/online-research.md` §10).
- **Solution.** A pattern type is a definition whose members are
  `pattern t` and its shapes (`($x: $y $x)`); `Network::conforms` matches a
  term against the shapes of `t` (or of any subtype reaching `pattern`),
  falling back to declared typing.
- **Verification.** Suite `bootstrap.lino` (`label`, `duplet`), suite
  `semantics.lino` (premise shapes), `pattern.rs` `pattern_types_match_by_shape`.

### K11 — Cycle-safe equivalence and provenance prover

- **Prior art.** Kanellakis–Smolka / Paige–Tarjan partition refinement,
  Dovier–Piazza–Policriti bisimulation for non-well-founded sets, co-LP
  (`research/online-research.md` §2–3).
- **Solution.** `src/kernel/bisimulation.rs`: `Partition::refine` iterates
  colour refinement to the coarsest stable partition (structural or named
  mode); the colour of a link takes in what describes it, and what
  describes those descriptions, so two links whose descriptions are
  described differently are not equivalent; `prove_equivalent` returns a
  `Proof` with `proven`/`refuted` and a trace of the colour computation. `Derivation::explain` gives provenance
  chains for derived facts, cycle-safe.
- **Verification.** Suites `bootstrap.lino` (`equivalent link type` proven
  structurally, refuted by name), `afa.lino` (bisimilar hypersets),
  `notation.lino` case
  `the-description-of-a-description-tells-two-links-apart`;
  CLI `equivalent`; `bisimulation.rs` unit tests.

### K12 — Circularity and infinite descent

- **Solution.** AFA semantics are data (`afa.lino`); the engine tables facts
  (a fact is derived once), and term growth is cut by the `max-depth` bound
  with an explicit `truncated` count.
- **Verification.** Suite `afa.lino`; suite `paradoxes.lino` case
  `depth-cut-is-reported`; `rules.rs` `unbounded_growth_stops_at_bound`.

### K13 — Paradoxes and contradictions

- **Prior art.** Belnap FOUR, Fitting bilattices, Kripke/Visser fixed points
  (`research/online-research.md` §4).
- **Solution.** `src/kernel/prover.rs`: evidence for and against a goal gives
  one of four cases, and the foundation names each of them. Under the default
  they are `true`/`false`/`both`/`neither`; `evaluate_in` restricts to
  contexts. The liar yields `neither` (ungrounded) or `both` when asserted,
  and never pollutes unrelated facts. Other foundations name the same four
  cases differently (K23).
- **Verification.** Suite `paradoxes.lino` cases `liar-*` and
  `russell-set-is-relative-to-its-context`; suite `owl2.lino` case
  `owl2-inconsistency-is-quarantined-not-exploded`; `prover.rs`
  `liar_is_quarantined_not_exploded`.

### K14 — Gödel / Turing undecidability

- **Solution.** `prove` returns `unknown` with reason
  `not-derivable-within-axioms` at a fixed point and `resource-bound` when a
  bound stops the run; bounds are explicit (`--max-facts`, `--max-rounds`,
  `--max-depth`, or the bounds of the foundation), so the kernel never hangs.
  A run cut by a bound answers `unknown` under every foundation, including a
  closed-world one: a foundation cannot turn "I stopped" into "it is false".
- **Verification.** Suite `paradoxes.lino` case
  `goedel-and-turing-are-explicit`; suite `zfc.lino` case
  `zfc-undecidable-statements-return-unknown`; suite `foundations.lino` case
  `a-foundation-bounds-the-work-of-a-proof`; suite `self.lino` case
  `an-endless-closure-leaves-a-statement-about-everything-open`; CLI test
  `prove_prints_trace_and_distinguishes_unknown`; JS test "paradoxes and
  undecidable goals return explicit values".

## C. Portability, identity, self-hosted verification

### K15 — Name-first, namespace-scoped identity; no sequential numeric ids

- **Solution.** `Term::Name`, a symbolic name, is the only identifier;
  `Fact.serial` is an internal ordinal used only for semi-naive deltas and
  never serialised.
  Namespaces are dotted names (`owl.Class`, `wd.Q42`, `sumo.Entity`); an
  imported IRI becomes `prefix.local` and the prefix is itself a link
  (`rdfs: namespace <IRI>`).
- **Verification.** `kernel normalize` output contains no numbers that were
  not in the input; the `named` hash mode is stable across file order
  (`to_sorted_lino`); `tests/integration/import.rs`
  `names_come_from_the_iri_unless_the_caller_says_otherwise`.

### K16 — Bisimulation-invariant structural identity with optional content hash

- **Solution.** `Partition::network_hash` (sha256 over sorted stable colours)
  gives the `hash` command its value; identical graphs hash identically
  regardless of names (structural mode) or of storage order (both modes).
- **Verification.** Suite `bootstrap.lino` pins the hash of a 3-cycle;
  the same constant is asserted by `tests/integration/kernel_cli.rs` and
  `js/tests/kernel.test.mjs`, which is the Rust/JS parity anchor. Five
  serialisations of one vocabulary hash alike
  (`five_serialisations_of_one_vocabulary_hash_alike`).

### K17 — Self-hosted operational semantics

- **Solution.** `networks/semantics/operational.lino` describes the kernel's
  four capabilities, inputs/outputs, variable prefix, left nesting, rule and
  premise shapes, derivation steps, bounds, the evidence table, the verdict
  vocabulary and each of the 35 queries of the conformance runner as duplets;
  suite `semantics.lino` checks the kernel against that description.
- **Verification.** Suite `semantics.lino`; `tests/integration/kernel.rs`
  `the_semantics_network_lists_every_conformance_query` fails when the
  network and the runner disagree about the list of queries; the theorems
  `every-kernel-operation-is-specified` and `every-query-returns-an-answer`
  (K24) are proven over it.

### K18 — Language-agnostic conformance corpus verifiable by any runtime

- **Solution.** `networks/conformance/*.lino`: fifteen suites, 89 cases,
  611 checks, written with the directives `case`, `given`, `include`,
  `bounds`, `foundation` and `expect`, and answering 35 query kinds (the list
  is data, K17). Executed by Rust (`tests/integration/kernel.rs`,
  `kernel conformance`) and by Node (`js/tests/conformance.mjs`) through the
  identical JSON request.
- **Verification.** CI job "Kernel Parity (Rust/WASM/JS)"; JS test "the whole
  conformance corpus passes in JS".

### K19 — Rust + JS/WASM library and CLI with full parity

- **Solution.** `wasm/` compiles `src/kernel` and `src/import` to
  `wasm32-unknown-unknown` (zero imports, no binding generator) exposing
  `kernel_run_json`; `js/src/kernel.mjs` loads it; `js/tests/parity.mjs` sends 86
  requests covering every command (including every conformance suite and the
  nine foreign formats, plain text, the four export formats and a replaced
  table of prefixes) to both `meta-ontology kernel api` and the WASM build
  and requires identical responses. `KERNEL_VERSION` is a constant shared by
  all hosts; the host crate version is reported separately.
  `js/` is the npm package `meta-ontology-kernel`: `js/scripts/bundle.mjs` puts the
  WASM module and the networks into it, and `js/tests/pack-check.mjs` installs the
  packed tarball into an empty project and runs the kernel from there.
- **Verification.** `node js/tests/parity.mjs` → `86 requests, 0 differences`;
  `node js/tests/pack-check.mjs`; both run in the CI job.
- **Not done here.** Uploading the package to the npm registry needs the
  registry credentials of the organisation; the package is built and checked,
  not published.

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
- **Correction.** The issue filed in `links-notation` repeated three limits
  measured on version 0.13 that no longer hold on 0.32. They were measured
  again (`experiments/lino_parser_limits.rs`) and a correcting comment was
  posted on the issue; its text is
  [`filed-issues/links-notation-correction.md`](filed-issues/links-notation-correction.md).

## E. Requirements from the review of pull request #12

### K23 — Dynamic, redefinable foundations with the simple core as default

- **Requirement.** "I also want our foundations to be dynamic, redefinable,
  as in relative-meta-logic#184. Yet we set default as simple core like we
  defined at issue #11."
- **Prior art.** The `(foundation ...)` registry of `relative-meta-logic`
  pull request 184: named foundations, statuses `host-seed`, `links-defined`
  and `user-overridden`, `(with-foundation ...)`, an unknown name is an error.
- **Solution.** `src/kernel/foundation.rs`: a foundation binds 23 roles
  (the two notation words, nine other words, the context of derived links,
  three bounds, four names of truth values, four verdicts). The host seed is
  the simple core of issue #11; `networks/kernel/foundation.lino` states the
  same core as links, and the kernel can start from either. A foundation is a
  definition (`closed-world: and / foundation closed-world / extends core /
  evidence-none false / verdict-none refuted`); it inherits what it does not
  rebind, is selected per request (`foundation` argument, `--foundation`) or
  declared by the network it governs, and the default `core` can itself be
  redefined. An unknown foundation is an error, never a silent fallback.
  Five more foundations ship as data: `closed-world`, `kleene`,
  `paraconsistent`, `small` and `symbolic`.
- **Verification.** Suite `foundations.lino` (ten cases, among them
  `the-default-foundation-is-the-simple-core`, `the-core-is-defined-as-links`,
  `a-foundation-redefines-what-counts-as-a-proof`,
  `the-default-itself-is-redefinable`); `tests/integration/kernel.rs`
  `the_core_foundation_as_links_is_the_host_seed`; CLI test
  `foundation_reports_the_default_and_a_redefinition`; JS test "the
  foundation is data: the default is the simple core and a request redefines
  it"; `foundation.rs` unit tests.

### K24 — Proofs of statements about the ontology itself

- **Requirement.** "We need to have working examples of mathematically
  proving any statement about the ontology itself, the ontology itself must
  be fully self-definable."
- **Solution.** `Network::entails` proves a universal statement
  `(premises) (conclusions)` over the closure of a network: for every way the
  premises match, the conclusions must hold (variables that occur only in the
  conclusions are existential). The answer is `proven`, `refuted` with the
  counterexample, or `unknown` with the instance that could not be derived;
  an unfinished closure never proves a statement about everything.
  `networks/theorems/self.lino` states eleven theorems about the ontology in
  the ontology's own notation (`everything-used-is-defined`,
  `every-type-is-a-term`, `every-term-is-grounded`,
  `every-role-is-bound-by-the-core`, `every-kernel-operation-is-specified`,
  `every-query-returns-an-answer`, `nothing-is-both-stated-and-denied` and
  four more), with the six rules that define the words the theorems use.
  A theorem is data, not a rule: it is never used to derive anything, only
  checked.
  CLI `kernel entails` (one statement, or every statement marked with a
  word); API `entails`; runnable example `examples/kernel_self_proofs.rs`.
- **Verification.** Suite `self.lino` (eleven cases): all eleven theorems are
  proven over the kernel, its semantics, its foundations and the theorems
  themselves; adding one undefined word turns `everything-used-is-defined`
  into `unknown` and names the word; a contradiction is the counterexample to
  consistency; a closed-world foundation refutes what the default leaves
  open. `tests/integration/kernel.rs` `the_core_proves_its_own_theorems`; CLI
  tests `entails_proves_the_theorems_the_ontology_states_about_itself` and
  `entails_refutes_by_counterexample_and_reads_what_is_written`; JS test "the
  ontology proves the theorems it states about itself".
- **Scope, stated exactly.** The statements are those the rule language can
  express: universally quantified implications between link patterns, over a
  bounded closure. That covers self-definition, groundedness, coverage and
  consistency of the networks. It is not a proof of the Rust code, and a
  statement whose closure does not finish is answered `unknown`, not proven.

### K25 — Import the published ontologies and merge them into one network

- **Requirement.** "Double check we are actually able to import all other
  popular ontologies, merge them into a single one"; the issue names OWL,
  Schema.org, SUMO, Wikidata and domain schemas, and `REQUIREMENTS.md` R1
  names ten.
- **Solution.** `src/import` reads nine ontology formats into links,
  outside the kernel: N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, SUO-KIF,
  Wikidata entity JSON, ConceptNet assertion tables and FrameNet frame XML
  (and plain text, K32). One
  statement becomes one link that describes its subject: the triple `s p o`
  is `p o` indented under `s`, the link `(s (p o))`, and never a definition
  of `s` (K28); a name is `prefix.local` with the
  same prefix for the same namespace whichever document it came from, so
  ontologies meet on shared names when merged. Nothing is fetched. Every
  command that takes a network takes a foreign file
  (`kernel merge schema.ttl sumo=Merge.kif wd=Q42.json`).
  `networks/alignments/upper.lino` joins the upper levels as data: the top
  classes of Schema.org, SUMO, Wikidata, DOLCE and BFO are equivalent to
  `owl.Thing`, the subclass/instance/subproperty relations of SUMO, Wikidata
  and FrameNet are subproperties of the RDFS ones, and four rules carry the
  consequences.
- **Verification.** `tests/integration/import.rs` (ten tests over committed
  fixtures of every format); suite `alignments.lino` (three cases);
  JS tests "the kernel host reads the nine foreign formats and plain text"
  and "ontologies
  that were written apart merge and prove together".
  Measured on the published files themselves
  ([`popular-ontologies.md`](popular-ontologies.md),
  [`raw-data/popular-ontologies-report.md`](raw-data/popular-ontologies-report.md),
  script `experiments/popular-ontologies/run.sh`): the published files of 22
  sources, 7,052,672 statements read into 7,016,953 links; 1,247 documents
  merged into one network of 706,624 facts with 356,960 provenance links,
  twice with the same bytes, and on disk with the same lines; every
  imported source, English WordNet, OpenCyc and the Gene Ontology included,
  merged on disk into one network of 13,886,351 facts (15,308,570 lines)
  with no conflict, which `kernel lint` finds defines every name once; `wd.Q42 (rdf.type sumo.Entity)` proven across
  Wikidata, DBpedia, the alignments and SUMO with a nine-step trace.
- **Limits, stated exactly.** BabelNet is not imported: its data requires
  registration and is licensed for non-commercial use only. The merge in
  memory holds its inputs at once and does not fit WordNet, OpenCyc and the
  Gene Ontology in the 3.1 GB the container of the run is capped at; they
  were merged on disk (`--spill`, K31), and the proofs ran over the merge
  without them, since a proof closes the hierarchies of its network in
  memory. ConceptNet was
  measured on a slice of its assertion table and Wikidata on a sample of
  entities, since their full dumps are tens of gigabytes.

### K26 — One definition per name; the most readable notation by default

- **Requirement.** "What I clearly don't like is direct redefinition of the
  link/term on a next line, that reads as an error." All the equivalent
  spellings must work, and the most readable one with the fewest parentheses
  is the default.
- **Solution.** `src/kernel/notation.rs`. A name is written with a colon
  once. The first answer to this requirement put everything said about a
  name into one indented `and` block; the second review showed that this
  mixes two different things, and K28 replaced it. What remains of it is
  what was right: a definition that needs several links at once is one group
  under `and`, in four spellings (block, infix, prefix, duplet) that read as
  the same links and normalise to the block; `kernel lint` reports a name
  defined twice; `kernel normalize` rewrites any accepted spelling into the
  default one.
- **Verification.** Suite `notation.lino` (twelve cases);
  `tests/integration/kernel.rs` `no_network_file_defines_a_name_twice` and
  `every_name_has_one_definition_in_its_corpus` (CI fails if a redefinition
  comes back); CLI tests
  `lint_reports_a_name_defined_twice_and_accepts_the_networks` and
  `every_spelling_of_a_conjunction_normalises_to_the_indented_one`;
  `experiments/lino_and_spellings.rs`.

### K27 — One consistent vision; nothing deferred

- **Requirement.** "Check all our previous requirements and vision, and make
  sure we fully updated it with issue #11"; "nothing should be deferred."
- **Solution.** `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/`
  state the vision of issue #11 as the foundation the earlier milestones
  build on: the concept dictionary of issue #1 (`data/`) is the vocabulary,
  the kernel (`src/kernel`, `networks/`) is what gives it meaning.
  The three follow-ups the first version of this work had left open are
  closed: the lexicons name the whole ontology (K4), the kernel no longer
  strips blank lines or forbids comments because the parser accepts them
  (K22, K26), and the JS host is an installable package checked in CI (K19).
- **One notation, one reader.** The vision could not be consistent while the
  dictionary was written differently from the networks. `data/` was
  re-spelled with one definition per name and its descriptions indented
  under it (K28) and is read
  by `kernel::notation::parse_document`; a mapping names a foreign term the
  way the importers write it (`schema.Thing`), so a mapping and an imported
  ontology meet in one link; the exponent tables are kernel lexicons in the
  script of their language, and the words of the kernel lexicons follow
  them. Files in the earlier record spelling still load.
- **What checking the earlier requirements found.** Two of them were not
  kept by the data and are now: five of the ten self-referential concepts
  of R3 (`relation`, `reference`, `name`, `type`, `term`) had no mapping,
  and 76 words used in definitions inside `data/` were neither concepts nor
  allowed words (R5). One is stated as not kept: outside `README.md` and
  `data/`, the documents use about 3,500 distinct words the dictionary does
  not cover; nothing checks them yet, and `ROADMAP.md` says so (milestone
  M1) instead of marking R5 done.
- **Scope.** The microservice and the web application of issue #1 (R12,
  R13) are not requirements of issue #11. They stay planned, and their
  plans were rewritten to stand on what exists: the service exposes the
  kernel's JSON API, the application uses the WebAssembly package.
- **Verification.** `meta-ontology check-words README.md` (CI job "Ontology
  Word Coverage"); `meta-ontology kernel lint networks data`;
  `tests/unit/dictionary.rs` (the statement form, both spellings, the
  mappings, the scripts, definition words, file order); the counts quoted in
  the documents are the ones the tests assert.

### K28 — A definition is not a description; a union type is `or`

- **Requirement.** "I think we should not mix definition and description.
  Description can be added separately to any link … And definition is
  something the link cannot exist without, so in most places our `and` usage
  for combined types may be wrong, and we must fix that. May be true union
  type like in Rust and so on must be defined via `or`, not `and`. … Double
  check everything, and only use the most correct and consistent way
  possible."
- **Solution.** The reader (`src/kernel/notation.rs`) keeps the two apart.
  The definition is the link itself, `name: source target`, once. A
  description is an anonymous link from the name to a property,
  `(name (property value))`, written indented under the definition, under
  the bare name, or on one line; the three layouts are one link.

  ```lino
  owl.DataRange: rdfs.Class owl.DataRange
    rdfs.subClassOf rdfs.Datatype
  ```

  Every use of `and` was reviewed: 508 group lines stood in `networks/` and
  `data/`, and 426 of them attached properties to a name. They became
  descriptions. The 82 that remain are the premises and conclusions of rules
  and theorems (76) and the six cases of the `notation` suite that test the
  group itself. None of the 508 was a union; a union type is defined under
  `or` and stored as one link that asserts none of its alternatives
  (`networks/rules/alternatives.lino`). The same model was applied wherever
  a statement is written or read: a rule, a theorem and a pattern type carry
  their content in their definition; the importers write a triple as a
  description of its subject; a foundation is defined once and its bindings
  describe it; a merge policy describes the policy words; provenance,
  `isolated` and `conflict` describe the fact they are about; the dictionary
  under `data/` and the loader follow the same layout; the writer produces
  it. Texts in which a slip would silently read as another network are
  refused with a message that says what to write.
- **Limits, stated exactly.** A description `(x (u x))` is read as an
  additional parent of `x`, so a reflexive statement such as
  `p` described by `rdfs.subPropertyOf p` also reads as a typing; this is
  listed as the one ambiguity that is kept in [`notation.md`](notation.md).
  A hand-written block for a long rule is a convention; the writer puts
  every definition on one line.
- **Verification.** Suite `notation.lino` (twelve cases, among them
  `a-description-is-not-a-second-definition`,
  `or-keeps-the-alternatives-in-one-link` and
  `malformed-groups-are-explicit-errors`); `src/kernel/notation_tests.rs`
  (`a_definition_of_nothing_is_an_explicit_error`,
  `a_group_under_a_bare_name_is_an_explicit_error`,
  `a_keyword_between_plain_names_is_an_explicit_error`,
  `the_writer_puts_a_description_under_its_link`); CLI test
  `every_layout_of_a_description_normalises_to_the_indented_one`; JS test
  "a definition and a description are different links, whatever their
  layout"; `tests/integration/kernel.rs`
  `every_name_has_one_definition_in_its_corpus` and
  `every_network_file_reads_back_from_its_own_serialisation`;
  `experiments/lino_definition_and_description.rs` (what the parser returns
  for each layout).

### K29 — What was done wrong is documented

- **Requirement.** "Everything we did wrong at the course of this pull
  request must be documented, so we have clear examples on bad, better and
  best, and why in docs."
- **Solution.** [`lessons.md`](lessons.md). Part A puts the three notations
  this pull request went through side by side for every kind of statement
  (several statements about one name, a dictionary entry, a rule, an
  imported triple, a statement made in another file, a merge policy,
  provenance, a foundation, several parents, a union type), each with the
  reason for the step. Part B lists the texts that used to read silently as
  something else and are now errors. Part C lists the defects found in the
  code, including the nine an independent review of the finished change
  found, and Part D the mistakes of process (claims not measured, numbers
  quoted from memory, a review comment read late, a change called done
  before anyone else had read it). The two earlier notations
  can be read in the history at commits `f2c52a7` and `21c53ba`.
- **Verification.** Every example in the document was checked against the
  history or against the output of the program; the rules it ends with are
  the ones the tests and suites named under K26 and K28 keep.

## F. Requirements from the third review of pull request #12

The third review comment asked that everything be configurable, redefinable
and replaceable; that the meta ontology be able to import, convert and merge
the ontologies of every popular format in full; and that it be a basis for
deep formal and natural-language parsing.

### K30 — Everything configurable, redefinable and replaceable

- **Requirement.** "Everything must be configurable, redefinable,
  replaceable and so on."
- **Solution.** Every choice the system makes about meaning is a network
  that a caller can extend, redefine or swap for another, and the host keeps
  only what K1 lists:

  | What | Where it is data | How it is replaced |
  |------|------------------|--------------------|
  | the foundation (what `context`, `rule`, `and`, `or` mean) | `networks/foundations/*.lino` | `--foundation <name>` with `--foundations <files>` (K23); a network rebinds a shipped foundation by stating its definition again and describing it there |
  | the rules and the theories | `networks/rules`, `networks/theories` | load other networks with `-n` |
  | the merge policy | `networks/policies/merge.lino` | `merge --policy <file>` |
  | the alignment of the upper ontologies | `networks/alignments/upper.lino` | load another alignment, or none |
  | the prefixes foreign names are written with | `networks/prefixes/well-known.lino`, compiled in | `--prefix-table <file>` (repeatable), `--prefix p=IRI` wins over any table; API `prefix_table`, `prefixes` |
  | the grammar of a language and the category a line must be | `networks/grammar/{en,ru,es,arithmetic}.lino` (`start` on the context) | load another grammar, or add links to one |
  | the parser itself | `networks/grammar/parser.lino`: six rules | load other rules over the same links |
  | the words the lexicons give names | `networks/lexicon/*.lino` | load another lexicon |
  | the case of words read from text | lower case with the `surface` kept | `--keep-case`, API `keep_case` |

  The importers' own table of prefixes used to be a Rust array; it is now
  the file `networks/prefixes/well-known.lino`, compiled into the importers
  with `include_str!` and read by the same reader as every other network,
  so the table that is used is the file that is published.
- **What stays in the host, and why.** The readers of the foreign syntaxes
  (Turtle, RDF/XML, JSON-LD, KIF, the token boundaries of plain text) are
  host code outside the kernel, as K1 requires: they turn bytes into links
  and decide nothing about what the links mean. Everything after that — the
  category of a token, what a category expands to, what a triple of a
  vocabulary implies, which link wins in a merge — is a network.
- **Verification.** `tests/integration/convert.rs`
  `a_prefix_table_replaces_the_built_in_one` (a table that renames
  Schema.org and RDFS, `--prefix` winning over it, an empty table and a
  missing file refused); `src/import/prefixes.rs` tests; suite
  `parsing.lino` case
  `a-line-is-parsed-only-as-the-category-its-grammar-starts-with`; suite
  `foundations.lino` cases
  `another-network-rebinds-a-foundation-by-defining-it-again` and
  `a-word-of-the-same-name-does-not-rebind-a-foundation` (a grammar's word
  `small` is not a binding of the foundation `small`: a binding counts only
  in a context that defines the foundation); the JS parity requests with
  `prefix_table` and `keep_case`.

### K31 — Import, convert and merge the ontologies of every popular format

- **Requirement.** "We should be capable to use our meta ontology to fully
  import, convert, and merge ontologies from all other popular formats."
- **Solution.**
  - *Import.* Nine formats and plain text (K25, K32).
  - *Convert.* `kernel export --format ntriples|nquads|turtle|jsonld`
    (`src/import/export.rs`, API command `export`) writes any network — a
    `.lino` network or a foreign file imported on the way — as RDF. A
    description `(s (p o))` is the triple `s p o`; a name is written back as
    the IRI an import gave it (`rdfs.label` → `rdfs:label`, a language tag
    and a datatype back to a literal, `_.ctx.b0` back to a blank node), a
    name with no namespace is percent-encoded under
    `https://link-foundation.github.io/meta-ontology/name#`, and a link
    that is not a triple (a definition, a rule, a theorem, a nested
    description, the `p: namespace 'IRI'` links an import adds for the
    prefixes it used) is written whole, as Links Notation in a literal, so
    that importing the export gives back the same links. N-Quads and JSON-LD keep
    every context as a named graph; N-Triples and Turtle have one graph,
    and the export says so. What the reader must pass to read the export
    back to the same names (`--context`, `--prefix`) is printed with it.
    Conversion between two foreign formats is an import followed by an
    export: `kernel export --format jsonld -n schema.ttl`.
  - *Merge.* `kernel merge --spill <dir>` reads one input at a time and
    writes the merged links out bucket by bucket, so the merge no longer
    holds every input in memory; the merged links are those of the merge in
    memory, in another order, which a test checks. On the published files
    it merged every imported source, the three dumps of more than a million
    links included, into 13,886,351 facts in 14 min at 1.6 GB, where the
    merge in memory did not fit them in 3.1 GB; `kernel lint` reads one
    statement at a time and checked the 607 MB result in 66 s at 1 GB.
- **Verification.** `src/import/export/tests.rs` (every format reads back
  as the same links, named graphs, literals with tags and types, escapes,
  blank nodes, rules written whole, a whole link that does not parse
  counted, names without a namespace, the network's own prefixes, refused
  formats, the API); `tests/integration/convert.rs` (each of the four
  formats exported from `schema.ttl` and read back with the same
  `hash --mode named`; a rule exported to Turtle and still deriving);
  `tests/integration/kernel_cli.rs` (the merge with `--spill` equal to the
  merge in memory, link for link, with its work files removed); JS test "the kernel host converts a network into RDF and reads
  it back"; measured on the published files in
  [`popular-ontologies.md`](popular-ontologies.md).

### K32 — A basis for deep formal and natural-language parsing

- **Requirement.** "Our meta ontology must be capable to be a basis for our
  projects, and allow to fully support deep formal and natural language
  parsing."
- **Solution.** Parsing is reasoning over links, so it needs no parser in
  the host:
  - `kernel import --format text` (`src/import/text.rs`, the extension
    `.txt`) reads each line into the positions between its tokens:
    `doc.1.0 (token the doc.1.1)` (a three-part link, nested to the left
    like every n-ary link: `((token the) doc.1.1)`), `doc.1 (begins doc.1.0)`,
    `doc.1 (ends doc.1.3)`, the `shape` of each token (`word`, `numeral`,
    `symbol`) and the `surface` it was written with.
  - `networks/grammar/parser.lino` is a chart parser in six rules: a token
    has the category its word or its shape has; a category that expands to
    one, two or three categories spans what they span, together; a line
    spanned whole by the category its grammar `start`s with is parsed. A
    derived `p (span c q t)` carries its tree `t`, so a parse is a link and
    its proof is its derivation; an ambiguous line has one parse per
    reading.
  - The grammars are data: `en.lino` (the prepositional phrase that
    attaches to the noun or to the verb, so "John saw the man with a
    telescope." has two parses), `ru.lino` (free word order, the role told
    by the case), `es.lino` (the contraction `al`), and `arithmetic.lino`, a
    formal language parsed by the same rules, where multiplication binds
    tighter than addition.
  - That every line of a text parses is a statement the kernel proves:
    `kernel entails '($s (begins $i)) ($s (parse $t))' -n parser=… en=… text.txt`,
    or it names the lines that do not.
- **Limits, stated exactly.** The grammars are small and written by hand;
  they show that the notation carries a grammar, not that they cover a
  language. The rules are context-free; agreement is carried by the
  categories (`russian.nominative-noun`), not by features. A closure is bounded
  (K12), so a long line under an ambiguous grammar can end `unknown`
  rather than with all of its parses.
- **Verification.** Suite `parsing.lino` (six cases: two parses of the
  ambiguous sentence and both trees, a line the grammar does not cover,
  Russian in two orders, arithmetic precedence, a Spanish contraction, the
  start category); `tests/integration/convert.rs`
  `text_is_read_into_tokens_between_positions` and
  `every_line_of_a_text_parses_and_an_ambiguous_one_twice`;
  `tests/integration/import.rs` (the fixture `text.txt`);
  `src/import/text.rs` tests; JS test "the kernel host parses text with a
  grammar written as rules". Every word the parser and the grammars use has
  an entry in the Russian and Spanish lexicons, so they are rewritten
  losslessly like every other network (K4; `tests/integration/kernel.rs`,
  which exempts only what is written as it is: the words and signs a
  grammar gives a category, since a text is read into them, and the
  prefixes of a table with their IRIs).

## G. Process requirements from the issue text

| Requirement | Where |
|-------------|-------|
| Collect data to `docs/case-studies/issue-11` | this folder; `raw-data/` |
| Deep case study with online research | `research/online-research.md` |
| List every requirement, propose solutions and plans | this file; `docs/plan/08-trust-kernel.md` |
| Check existing components and libraries | `research/online-research.md` §13 (pinned versions) and the "prior art" lines above |
| Prefer fewer parentheses, indented nested style in `.lino` | all files under `networks/` and `data/`; K26, K28 |
| Copy only the best ideas from other repositories | `(Type: Type Type)` self-loops from `ui`/RML, bisimulation merge idea from `meta-language`, the foundation registry of RML (K23); numeric ids and host tables were deliberately not copied |
