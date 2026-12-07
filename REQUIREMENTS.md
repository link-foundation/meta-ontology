# Requirements

This file is the canonical, numbered list of requirements for **meta‑ontology**.
They come from two issues and one review:

- [issue #1](https://github.com/link-foundation/meta-ontology/issues/1) asked
  for a self‑describing dictionary of prime concepts with a library, a CLI, a
  microservice and a web application (R1–R17);
- [issue #11](https://github.com/link-foundation/meta-ontology/issues/11)
  asked for an unrestricted, self‑defining duplet‑link core in which every
  theory is data (R18–R25);
- the review of
  [pull request #12](https://github.com/link-foundation/meta-ontology/pull/12)
  asked for redefinable foundations, proofs about the ontology itself, import
  and merge of the published ontologies, one definition per name, one vision
  for the whole repository, a definition kept apart from a description, a
  record of what was done wrong on the way (R26–R32), and then that
  everything be replaceable, that ontologies be converted between formats
  as well as imported and merged, and that the ontology be a basis for
  formal and natural‑language parsing (R33–R35).

Per‑requirement solutions and the tests that verify them are in
[docs/case-studies/issue-1/requirements-and-solutions.md](docs/case-studies/issue-1/requirements-and-solutions.md)
and
[docs/case-studies/issue-11/requirements-and-solutions.md](docs/case-studies/issue-11/requirements-and-solutions.md).
The second file lists the requirements of issue #11 and of the review one by
one as K1–K32; each group below names the ones it covers. The
[issue #27 requirement register](docs/case-studies/issue-27/requirements.md)
tracks the later round-trip work and the remaining acceptance criteria.

The notation `MUST` / `SHOULD` / `MAY` follows [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119).

## Vision

One ontology, two layers, one notation.

- **The kernel** (`rust/src/kernel/`, issue #11) is the foundation. It is small and
  frozen: it stores duplet links `(id: source target)`, matches patterns over
  them, decides equivalence by bisimulation, and evaluates a goal relative to a
  context. It knows no set theory, no type theory, no OWL and no English.
- **Everything else is data** in Links Notation. `networks/` holds what the
  kernel reasons with: the bootstrap, the foundations, the theories, the rules,
  the merge policy, the alignments of imported ontologies, the lexicons, the
  kernel's own semantics, the theorems it proves about itself and the
  conformance corpus. `data/` holds the dictionary of issue #1: the prime
  concepts, their definitions in words, their names in other ontologies and in
  other languages, and the words allowed without a concept.
- **The two layers are one ontology.** `data/` is written in the notation of
  `networks/` and is read by the kernel's reader, so the dictionary is a
  network the kernel can be asked about. The dictionary says what a word
  *means to a reader*; the kernel says what follows from it.

Nothing in the first seventeen requirements is withdrawn by issue #11. Where
issue #11 changes how one of them is met, the requirement says so.

## Data

### R1 — Survey of popular world ontologies
The repository **MUST** contain a written survey of the most popular existing
ontologies (Schema.org, OWL/RDF, WordNet, ConceptNet, BabelNet, Cyc, SUMO,
DBpedia, Wikidata, FrameNet at minimum), recording each ontology's top‑level
"primitive" concepts. Since issue #11 the survey is not the end of it: the
same ontologies **MUST** be importable and mergeable (R28).

### R2 — NSM semantic primes coverage
The meta‑ontology **MUST** include all 65 [NSM semantic primes](https://en.wikipedia.org/wiki/Natural_semantic_metalanguage)
(Goddard & Wierzbicka chart v19, 2017), and **SHOULD** include exponents
(translations) of each prime in the top‑20 most‑spoken human languages.
Languages without an authoritative NSM exponent table **MUST** be marked
`coverage provisional` rather than left blank. An exponent table **MUST** be a
lexicon the kernel reads (`ru: lexicon ru`, `ru.i: я i`), written in the
script of its language, and **MUST** agree with the kernel lexicon of the same
language wherever both name a concept (R30).

### R3 — Cyclic / "prime" concepts from world ontologies
The meta‑ontology **MUST** include the concepts that are cyclic or
self‑referential in popular ontologies — at minimum: `thing`, `class`,
`property`, `relation`, `concept`, `set`, `entity`, `link`, `reference`,
`name` — and the seven seed words of issue #11: `link`, `type`, `concept`,
`term`, `object`, `class`, `merge`. Each concept of the first list **MUST**
have at least one cross‑ontology mapping, stated with the name the importers
give the external concept (`thing: mapping schema.Thing`, `owl.Thing`,
`wd.Q35120`), so that a mapping names a node of the imported ontology.

## Structure

### R4 — Network, not acyclic tree
The meta‑ontology **MUST** be a graph (cycles allowed). The loader **MUST NOT**
reject cyclic data. At least one cycle **MUST** exist in the seed data
(`thing → concept → thing`). The kernel goes further (R19): a link may be its
own source or target, and every traversal terminates on such data.

### R5 — Self‑describing
Every word used in the repository **MUST** be either (a) defined as a concept
in the ontology, or (b) listed in `data/allowlist.lino` or
`data/allowlist-english.lino` as an explicit exception (proper nouns,
identifiers, version strings, code keywords, common English words that are not
yet concepts). The allow‑list **MUST** be human‑readable lino with reasons. A
word **MUST NOT** be both a concept and an allowed word.

What is kept today: `README.md` (CI) and every word of every definition in
`data/` (a test). The other documents are not checked yet; the measured gap
and the plan to close it are in milestone M1 of [ROADMAP.md](ROADMAP.md) and
in [`docs/plan/07-ci-coverage-check.md`](docs/plan/07-ci-coverage-check.md).

### R14 — Multiple alternative correct definitions
Each concept **MAY** have any number of `definition` entries. All definitions
are equally valid; the loader **MUST** preserve them in insertion order. There
is no "primary" definition flag. A `definition` entry is a definition in
words, for a reader: it describes the name (R31) and is not a second
definition of it (R29).

## Tooling and CI

### R6 — Word‑coverage CI check
The CI pipeline **MUST** include a step that fails the build (and blocks PR
merging) when a human‑language word in the checked text files is not present
in the ontology and not on the allow‑list. This step **MUST** print a list of
unknown words with file:line locations.

### R7 — Storage in Links Notation
All ontology data **MUST** be stored as `.lino` files using
[`links-notation`](https://github.com/link-foundation/links-notation). No
parallel JSON/YAML/RDF source‑of‑truth. `data/` and `networks/` **MUST** use
one notation (R29). A foreign format is read by an importer into `.lino`
(R28); it never becomes a second source of truth.

### R8 — CLI uses `lino-arguments`
The command‑line interface **MUST** use
[`lino-arguments`](https://github.com/link-foundation/lino-arguments) for
argument parsing.

### R9 — Object encoding via `lino-objects-codec`
Object serialisation between layers (CLI ↔ microservice ↔ web) **SHOULD** use
[`lino-objects-codec`](https://github.com/link-foundation/lino-objects-codec).
The HTTP services **MUST** use the codec for the `text/lino` representation.
The kernel's own command API (R23) is one JSON request and one JSON response
per call.

## Distribution

### R10 — Rust library
The repository **MUST** ship a Rust library crate exposing types `Ontology`
and `Concept` and APIs `load_default()`, `load_from_dir(path)`, `find(name)`,
`neighbors(name)`, and the kernel as the module `meta_ontology::kernel`.

### R11 — CLI tool
The repository **MUST** ship a `meta-ontology` CLI binary with subcommands
`list`, `show <name>`, `check-words <path>`, `kernel …` (R23) and `serve`.

### R12 — Microservice
The repository **MUST** ship a microservice exposing the ontology over HTTP.
Recommended endpoints: `GET /concepts`, `GET /concepts/:id`,
`GET /neighbors/:id`, `GET /search?q=`. JSON by default; `text/lino` via
`Accept` header. The service **SHOULD** also expose the kernel's command API
(R23) so that a client can prove, merge and render without a local build.

### R13 — Web application (WASM + React.js, GitHub Pages)
The repository **MUST** ship a Web application that uses the same Rust core
compiled to WebAssembly, with a React.js front‑end, deployed to GitHub Pages.
The UI **MUST** show concepts and their relationships, including cycles. The
WebAssembly build of the kernel (`rust/wasm/`, `js/`) is the core it **MUST** use.

## Licensing

### R15 — Public domain
The project **MUST** be released into the public domain via the Unlicense
(already in `LICENSE`). `Cargo.toml` **MUST** say `license = "Unlicense"`.
Text of an imported ontology keeps the licence of its publisher and
**MUST NOT** be committed to the repository (R28).

## Documentation

### R16 — Top‑level docs
The repository **MUST** contain `REQUIREMENTS.md` (this file), `ROADMAP.md`,
and a `docs/plan/` folder with detailed per‑slice implementation instructions.
They **MUST** describe one vision (R30).

### R17 — Case study
A deep case‑study analysis of issue #1 **MUST** live under
`docs/case-studies/issue-1/`, including online research notes (NSM, popular
ontologies, link‑foundation crates) and proposed solutions per requirement.

## Trust kernel (issue #11)

### R18 — Frozen microscopic kernel (K1, K2)
Host code (Rust and JS/WASM) **MUST** hardcode only duplet storage and
indexing, associative pattern matching, cycle‑safe bisimulation with
canonical normalisation, and context‑relative evaluation. Set theories, type
theories, OWL/RDF, merge policies, inference rules and lexicons **MUST** be
`.lino` data (`networks/`). Readers of foreign formats **MUST** live outside
the kernel (`rust/src/import/`).

### R19 — One duplet primitive, self‑definition allowed (K5, K6, K8)
`link`, `concept`, `type`, `term`, `object` and `class` **MUST** be instances
of the single duplet primitive `(id: source target)`; n‑ary structures
**MUST** compose as links of links with no unary nodes; circular and
self‑referential definitions (`type: type type`) **MUST** be accepted and
every traversal **MUST** terminate on them. Multiple inheritance **MUST** be
native: a name that cannot exist without several types holds several typing
links, written as one conjunction (R29), and a type that is added to a name
is a description of it that the typing closure reads as a type (R31).

### R20 — Theories as executable data (K7)
Complete formal encodings of RDF/RDFS, OWL 2 (RL), ZFC, AFA and dependent
type theory **MUST** ship as `.lino` with no prose fallback, loadable into one
network, each pinned by a conformance suite.

### R21 — Merge, patterns, prover (K9–K14)
The kernel **MUST** provide a deterministic provenance‑preserving `merge` with
context isolation driven by a data policy; an associative pattern type system;
a cycle‑safe equivalence prover (bisimulation); and a four‑valued evaluator.
Circular definitions, paradoxes and undecidable goals **MUST** end in an
explicit verdict (`unknown`, with the reason, or a resource bound that was
reached), never in a hang or a silent default. Which verdict an absence of
evidence gets is a choice of the foundation (R26).

### R22 — Identity and language independence (K3, K4, K15, K16)
Identity **MUST** be name‑first and namespace‑scoped (no sequential numeric
ids), with bisimulation‑invariant structural identity and an optional
content‑addressed hash. English **MUST** be only the seed lexicon; any
network **MUST** be losslessly renderable into at least two other language
bases through lexicon data, verified by round trip, and the lexicons **MUST**
name every word the shipped networks define, so that a rendered network has
no English left in it.

### R23 — Self‑hosted semantics and conformance corpus (K17–K19)
The kernel's operational semantics **MUST** be described in `.lino`, and a
runtime‑agnostic conformance corpus **MUST** be executable by Rust and by
JS/WASM with identical results (parity checked in CI). Both runtimes **MUST**
offer the same commands through one JSON API; the JS host **MUST** be an
installable package.

### R24 — Ecosystem audit (K20–K22)
`docs/case-studies/ecosystem-foundation-audit.md` **MUST** document the
foundational restrictions found across the named repositories of
`link-foundation`, `linksplatform` and `link-assistant`, and concrete
cross‑linked issues **MUST** be filed in every affected repository.

### R25 — Case study
A deep case study **MUST** live under `docs/case-studies/issue-11/`,
including the research notes and the per‑requirement solutions.

## Review of pull request #12

### R26 — Redefinable foundations, the simple core by default (K23)
The words and choices the kernel works with (the notation words, the words of
typing, rules and contexts, the bounds, the names of the truth values, the
verdicts) **MUST** be roles bound by a *foundation* that is data. The default
foundation **MUST** be the simple core of issue #11, **MUST** itself be stated
as links, and **MUST** be redefinable. A foundation **MUST** be selectable per
request or declared by the network it governs, and an unknown foundation
**MUST** be an error, never a silent fallback.

### R27 — Proofs about the ontology itself (K24)
The ontology **MUST** state theorems about itself in its own notation and
prove them: that every word it uses is defined, that every definition is
grounded, that every kernel operation is specified, that nothing is both
stated and denied. A universal statement **MUST** be answered `proven`,
`refuted` with a counterexample, or `unknown` with the instance that could
not be derived, and an unfinished closure **MUST NOT** prove a statement
about everything.

### R28 — Import and merge of the published ontologies (K25)
The ontologies of R1 **MUST** be importable from the files their publishers
serve, into ordinary `.lino`, and mergeable into one network with provenance.
One external name **MUST** become one name whichever document mentions it;
nothing **MUST** be fetched during an import; whatever is left out **MUST**
be counted and reported. What joins ontologies that were written apart
**MUST** be data (`networks/alignments/`). What could not be imported or
merged **MUST** be reported as such, with the reason.

### R29 — One definition per name (K26)
A name **MUST** be defined once, and the same name **MUST NOT** be written
as a definition on two lines. A definition that needs several links at once
**MUST** be one group under the conjunction word; the indented block, the
infix, the prefix and the duplet spellings of a group **MUST** read as the
same links. A name defined by two sibling statements **MUST** be reported by
a lint that runs in CI over `networks/` and `data/`, and two files of one
corpus **MUST NOT** define a name differently.

### R30 — One consistent vision (K27)
The dictionary of issue #1 and the kernel of issue #11 **MUST** be one
ontology: `data/` is written in the notation of `networks/` and is a network
the kernel reads; a concept named by both has one word per language; the
mappings of the dictionary name nodes of the imported ontologies and are
joined by the alignments. `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and
`docs/plan/` **MUST** describe the repository as it is, and a number they
quote **MUST** be one a test asserts or a command prints.

### R31 — A definition is not a description (K28)
The *definition* of a name is the link it cannot exist without; a
*description* is a property of the link that can be added or taken away.
They **MUST** be different links and **MUST** be written differently: the
definition as `name: source target`, on one line or indented under `name:`,
and a description indented under the definition or under the bare name. The
conjunction word **MUST NOT** be used to attach properties to a name. A
union type **MUST** be defined under the disjunction word, as one link that
asserts none of its alternatives. A statement of a foreign ontology **MUST**
be imported as a description of its subject. A text in which a slip would
silently read as a different network (an empty definition, a group under a
bare name, a keyword between plain names, values after a group) **MUST** be
refused with a message that says what to write. Every shipped file, every
writer and every document **MUST** use the one default layout.

### R32 — What was done wrong is documented (K29)
Every notation and practice this work used and then replaced **MUST** be
recorded with the *bad*, the *better* and the *best* form side by side, the
reason for each step, and the check that now keeps the rule
(`docs/case-studies/issue-11/lessons.md`).

### R33 — Everything replaceable (K30)
Every choice about meaning **MUST** be a network that a caller can extend,
redefine or replace without changing host code: the foundation (R26), the
rules and theories, the merge policy, the alignments, the lexicons, the table
of prefixes foreign names are written with, the grammars and the parser. The
built‑in defaults **MUST** themselves be shipped as `.lino` files, and a
replacement **MUST** be accepted on the command line and in the JSON API
alike. Host code **MUST** be limited to the kernel of R18 and to the readers
of foreign syntaxes, which decide nothing about what the links they produce
mean.

### R34 — Import, convert and merge in full (K31)
A network **MUST** be writable back into the popular RDF serialisations
(N‑Triples, N‑Quads, Turtle, JSON‑LD), so that any format that is read can
be converted into any format that is written. Importing an export **MUST**
give back the same links: a link that is not a triple **MUST** be written
whole rather than dropped, a context **MUST** be kept as a named graph where
the format has them, and whatever a format cannot keep **MUST** be reported.
A merge **MUST NOT** need to hold all of its inputs in memory at once.

### R35 — A basis for formal and natural‑language parsing (K32)
Plain text **MUST** be importable as links between positions, and parsing
**MUST** be reasoning over those links with a grammar that is data: the
categories of words, what a category expands to, and the category a whole
line must be. One set of parsing rules **MUST** serve natural languages and
formal ones alike; an ambiguous line **MUST** have one parse per reading,
each with its derivation as proof; that every line of a text parses
**MUST** be a statement the kernel can prove or refute.

[Issue #27](https://github.com/link-foundation/meta-ontology/issues/27) also
requires that a selected concrete tree can be emitted in its language. A
claim of preserved meaning across languages needs an explicit interpretation
and realization profile with a reparse or execution check. See the
[round-trip case study](docs/case-studies/issue-27/).

## Follow-ups and historical audit (issue #20)

### R36 — Independent site deployment
Build and deploy the public documentation and browser independently of package
publication. Compare the applicable JavaScript and Rust pipeline template
practices and record workflow evidence. Source: issue #3 and PR #4.

### R37 — Catalog and ingestion contract
Expose stable concept IDs, typed relationships, provenance, governance,
validation diagnostics, a versioned schema and round trips, ranked search,
and deterministic import plans. Keep the fixture-backed connector contract
for redacted secrets, checkpoints, quarantine, dry runs and idempotent
replay. Source: issue #5 and PR #6.

### R38 — Reproducible releases
Commit lockfiles and verify packaging and release version selection. Preserve
crates.io trusted publication with the documented fallback and validate
installable artifacts. Source: issue #8, PRs #7 and #9.

### R39 — Grounded forms and evidence
Represent finite scoped duplets, occurrence identity, grounded form, frames,
pattern alpha-equivalence, replaceable foundations, input admission, and
replayable four-valued proof judgments. Keep RDF/RDFS scope and provenance
through import, export, and merge. Source: issue #13 and PR #14, S0–S5.

### R40 — Complete semantic profiles and verified translations
Specify the MTS machine model and mechanized refinement, proof semantics
and completeness per profile, verified embeddings and exports per exact
logic, and self-hosted execution of the complete theory contracts. Define
logical consistency and claim preservation across scoped theory merges.
Source: issue #13 S2–S5 and W3–W5, issue #15 follow-up, and issue #17 follow-up.

### R41 — Formal language and ecosystem compatibility
Verify complete graph-defined translation stages, compatibility per
source-target language pair, intended interpretations and their observable
semantics, and adoption of the relevant contracts across the audited
ecosystem. Provide executable evidence at pinned revisions. A minimality
claim requires an agreed family of encodings, a cost model, and a lower
bound. Source: issue #13 S6–S7 and W5–W8/W10, and issue #15 follow-up.

### R42 — Occurrence and semantic grounded execution
Select occurrence or semantic execution explicitly. Admit rules and
contexts before projection, intern ordered ordinary pairs, preserve
provenance and verify receipts. Reproduce the SE01–SE14 suite, engine
examples and Relative Meta Logic exchange. Source: issue #15 and PR #16.

### R43 — Scoped identity and constructor contracts
Recover typed formulas, binders, constraints, interpretations and mappings
as data, including the two distinct constructor laws, from the same
duplet carrier. Verify OI01–OI16 in Rust and WebAssembly. Source: issue #17
and PR #18.

### R44 — Operations on meaning
Compare expressions in an explicitly selected ontology and rule profile.
Return exact equivalence or scoped similarity/differences, together with
directional evidence or unresolved cases. Compare prior approaches and
provide a reproducible example or a library feature. Source: issue #19
and PR #22.

### R45 — Rust and JavaScript product surfaces
Use language-specific source and test roots and provide a library, CLI,
HTTP service, native container and Helm deployment for each language.
Provide a public React and WebAssembly explorer using Link Foundation UI,
with coverage for the supported catalog and kernel features. Source:
issue #21 and the distribution requirements R9–R13.

### R46 — Multi-language delivery
Apply the relevant Hive Mind CI/CD practices across Rust, JavaScript,
WebAssembly and the site, including change-aware checks, valid merge
results, packaging, versioned releases and native architecture validation.
Source: issue #21 and issue #3.

### R47 — Requirements discovery and implementation
Audit all issue and pull request descriptions and discussion, including PR
conversation comments, reviews, and inline feedback. Register newly found
requirements, implement outstanding criteria in the same PR, and preserve
the source data, online research, alternatives, plans, and verification.
Source: issue #20.

## Traceability

Each requirement is referenced from at least one of:

- the case studies (`docs/case-studies/issue-1/requirements-and-solutions.md`,
  `docs/case-studies/issue-11/requirements-and-solutions.md`),
- the roadmap (`ROADMAP.md`),
- the implementation plan (`docs/plan/`),
- the code (commit messages and tests).
