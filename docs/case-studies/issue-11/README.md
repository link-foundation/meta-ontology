# Case Study: Issue #11 — Unrestricted, self-defining duplet-link core and ecosystem foundation audit

Issue: <https://github.com/link-foundation/meta-ontology/issues/11>
Pull request: <https://github.com/link-foundation/meta-ontology/pull/12>

## Summary

Issue #11 asks for two things at once:

1. a **frozen, microscopic trust kernel** (Rust and JS/WASM) that hardcodes only
   duplet storage/indexing, associative pattern matching, cycle-safe
   bisimulation with canonical normalisation, and context-relative evaluation,
   with *everything else* (set theories, type theories, OWL/RDF, merge
   policies, inference rules, lexicons) living as mutable `.lino` data; and
2. a **deep audit** of thirteen repositories across `link-foundation`,
   `linksplatform` and `link-assistant`, documented in
   [`../ecosystem-foundation-audit.md`](../ecosystem-foundation-audit.md),
   with concrete, cross-linked issues filed in every affected repository.

The review of pull request #12 added five more: the foundations themselves
must be redefinable, with the simple core as the default; the ontology must
prove statements about itself; the published ontologies must actually import
and merge; a name must not be redefined on a following line; and the earlier
requirements and vision of the repository must be brought in line with the
issue.

The result is:

- `src/kernel/` — thirteen modules and a file of tests, about 7,800
  lines, no new runtime dependency beyond `sha2`;
- `src/import/` — readers of nine foreign formats and of plain text, a
  writer of four RDF formats and the merge on disk, outside the kernel;
- `networks/` — forty-three `.lino` files: the bootstrap and the default
  foundation, five more foundations, five theories, the rules, the merge
  policy, the alignment of the imported ontologies, the table of prefixes,
  two lexicons, the self-hosted operational semantics, the theorems the
  ontology proves about itself, a chart parser with four grammars, and the
  conformance corpus;
- `wasm/` — the same sources compiled to `wasm32-unknown-unknown` behind a
  three-function ABI;
- `js/` — the npm package `meta-ontology-kernel`: a dependency-free Node host
  that executes the corpus and checks Rust/JS parity request by request;
- the `meta-ontology kernel ...` CLI subcommands.

## Folder contents

| Path | Content |
|------|---------|
| [`requirements-and-solutions.md`](./requirements-and-solutions.md) | Every requirement extracted from the issue (K1–K22) and from the three reviews of the pull request (K23–K32), prior art, the chosen solution, and the test or conformance case that verifies it |
| [`architecture.md`](./architecture.md) | Specification of the kernel: data model, notation, indexes, pattern matching, rules, bisimulation and hashing, foundations, evaluation and entailment, merge in memory and on disk, rewriting, importers and the export, parsing as rules, conformance format, JSON API, CLI, WASM ABI |
| [`notation.md`](./notation.md) | How a link is written: the definition a name cannot exist without, what describes a name indented under it, several parents, `and` for a conjunction and `or` for a union type, the layouts that read as the same links, the errors, what the parser accepts |
| [`lessons.md`](./lessons.md) | What was done wrong in the course of the pull request, as bad, better and best examples with the reason for each step, and the checks that keep each mistake from coming back |
| [`popular-ontologies.md`](./popular-ontologies.md) | What was done for each of the ten ontologies of R1, the measurements on the published files, and where it stopped |
| [`research/online-research.md`](./research/online-research.md) | Online research: AFA and hypersets, partition refinement, coinductive logic programming, Belnap/bilattice fixed points, de Bruijn criterion, RDF canonicalisation, OWL 2 RL, ZFC, Martin-Löf type theory, associative model of data, ontology merging, BCP 47 labelling, pinned Rust/JS components |
| [`research/ecosystem-link-foundation.md`](./research/ecosystem-link-foundation.md) | Audit of `relative-meta-logic`, `meta-language`, `links-notation`, `links-client`, `ui` |
| [`research/ecosystem-linksplatform.md`](./research/ecosystem-linksplatform.md) | Audit of `Data.Doublets`, `doublets-rs`, `platform-rs`, `Documentation` |
| [`research/ecosystem-link-assistant.md`](./research/ecosystem-link-assistant.md) | Audit of `formal-ai`, `hive-mind`, `agent`, `law` |
| [`raw-data/`](./raw-data/) | Issue and pull request JSON as fetched from the GitHub API, and the three review comments the requirements K23–K32 come from (`pr-12-review-comments.json`); [`popular-ontologies-report.md`](./raw-data/popular-ontologies-report.md), the report written by `experiments/popular-ontologies/run.sh`, and [`popular-ontologies-report-in-memory.md`](./raw-data/popular-ontologies-report-in-memory.md), the report of the run before the merge on disk, with the merges in memory that did not fit |
| [`filed-issues/`](./filed-issues/) | The twelve cross-repository issues filed from the ecosystem audit, one body per repository, with their URLs; the correction later posted on the `links-notation` issue |

## Timeline

1. **2026-12-02, research.** The issue body was fetched to `raw-data/`. The
   thirteen ecosystem repositories were cloned read-only (nothing from them was
   executed) and audited against the six gap categories named in the issue:
   (a) triple-only schemas, (b) ZFC/tree-only restrictions, (c) numeric-ID
   coupling, (d) hardcoded primitives, (e) prose-dependent definitions,
   (f) cycle-intolerant traversals. Online research covered the theory behind
   each kernel capability and pinned the available Rust and JavaScript
   components.
2. **Kernel.** `src/kernel/` was written bottom-up: terms and duplets, the
   indexed network, pattern matching, bisimulation and hashing, then the rule
   engine, the four-valued evaluator, merge, rewriting, the conformance runner
   and the JSON API. The English-seeded bootstrap `networks/kernel/bootstrap.lino`
   and the first conformance suite followed immediately so that every later
   step was checked by data rather than by Rust tests alone.
3. **Theories as data.** RDF/RDFS and OWL 2 RL, then ZFC, AFA and dependent
   type theory were encoded under `networks/theories/`, each with a conformance
   suite, plus a paradox suite (liar, Russell, Gödel/Turing bounds).
4. **Merge policy and self-hosted semantics.** The merge policy became a
   `.lino` network, and the operational semantics of the kernel itself was
   written as `networks/semantics/operational.lino` with its own suite.
5. **CLI, WASM, JS.** The `kernel` subcommands were added on top of the JSON
   API; the WASM crate and the Node runner reuse the same API, and a parity
   checker compares every response from both runtimes. A CI job runs the
   corpus through Node and the parity check on every push.
6. **Audit report and issues.** The three research files were consolidated
   into `docs/case-studies/ecosystem-foundation-audit.md`, and issues were
   filed in the affected repositories (see the table in the audit).
7. **Review of the pull request.** The review asked for five things, and
   each became a step of its own:
   - *Redefinable foundations.* Every word and bound the kernel reacted to
     was moved out of the host code into a foundation that is itself links
     (`src/kernel/foundation.rs`, `networks/kernel/foundation.lino`,
     `networks/foundations/`), after the `(foundation ...)` registry of
     `relative-meta-logic` pull request 184.
   - *One definition per name.* A name written on two lines read as an
     error. The first answer was the `and` block: every statement of a name
     listed under one `and`. `kernel lint` and `kernel normalize` were
     added, all networks were rewritten with a script and a test keeps a
     redefinition from coming back. The block itself did not last: see
     step 8.
   - *Proofs about the ontology itself.* `entails` proves universal
     statements over a closure; `networks/theorems/self.lino` states eleven
     of them and the corpus proves them.
   - *Published ontologies.* Nine importers were written outside the kernel,
     an alignment network joins the upper levels, and the files the
     publishers serve were downloaded, imported, merged and reasoned over
     (`experiments/popular-ontologies/`).
   - *One vision.* The lexicons were extended from the bootstrap to every
     name of every network; the JS host became a package that CI packs,
     installs and runs; `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and
     `docs/plan/` were rewritten around the kernel; three claims about the
     parser that had gone stale were measured again and corrected, here and
     upstream. The dictionary of issue #1 (`data/`) was re-spelled in the
     notation of the networks and is read by the kernel's reader, so the
     repository has one notation; checking the earlier requirements against
     the data found five self-referential concepts without a mapping and 76
     definition words the dictionary did not cover, and both were fixed.
8. **Second review: a definition is not a description.** The `and` block
   had put what a name *is* and what is *said of* it on one level, 508 times
   over. The model was specified again: the definition is the one link a
   name cannot exist without, `name: source target`; everything else
   describes the name and is indented under it, as the anonymous link
   `(name (property value))`. A rule, a theorem and a pattern are defined by
   their content (`r: rule premises conclusions`). `and` stays for a
   definition that is a conjunction, 82 lines in the whole corpus, and a
   union type is defined with `or`. The reader refuses what would read as
   something else (an empty definition, a group under a bare name, `and` or
   `or` between plain names), the importers write a triple as a description
   of its subject, the merge writes provenance under the link it is said
   of, and the networks, the dictionary, the suites and the lexicons were
   converted by scripts kept in `experiments/`. Every form that was tried
   and given up is in [`lessons.md`](./lessons.md), with the reason.
   Measuring the published ontologies again in the new form showed what no
   test did: memory had doubled, because a copy of a term copied its whole
   tree and a description shows its property in several places. Terms now
   share their parts, the merge writes the same bytes at the memory it took
   before, and the whole merge was tried and its result recorded.
9. **Third review: replaceable, convertible, parseable.** The review asked
   that everything be replaceable, that ontologies be converted as well as
   imported and merged, and that the ontology carry formal and natural
   language parsing (K30–K32). The table of prefixes became a network
   that `--prefix-table` replaces; `kernel export` writes any network as
   N-Triples, N-Quads, Turtle or JSON-LD and reads back as the same links;
   the merge that had not fitted in memory was written again to work on
   disk, one input at a time, and the three large dumps were merged with
   everything else into 13,886,351 facts; plain text became an import, and
   parsing became six rules over it with grammars of English, Russian,
   Spanish and arithmetic as data, checked by a new conformance suite.

## Key decisions

- **Left-nested lists.** `links-notation` parses `(a b c)` as a flat list; the
  kernel folds it as `((a b) c)` (function application style), so an n-ary
  relation is a link of links and no unary node ever exists. Patterns such as
  `(and $p $q)` are matched by the same unifier as duplets.
- **Typing is a self-loop.** `x: t x` is the single typing idiom
  (`concept: type concept`). The kernel does not know what `type` means;
  `networks/rules/typing.lino` says how `rdf.type` and `rdfs.subClassOf` map
  onto it.
- **A name is defined once, and described as often as needed.** The
  definition is the link the name cannot exist without, `x: source target`.
  What else is known of the name describes it: `property value` indented
  under the definition, or under the bare name in another file, is the
  anonymous link `(x (property value))`. A further parent is such a
  description (`parent-b child` under `child: parent-a child`). `and`
  defines a conjunction and leaves no trace in the network; `or` defines a
  union type and is stored as one link, because an alternative asserts
  neither member. Writing `x:` on two lines still reads, and `kernel lint`
  reports it ([`notation.md`](./notation.md), [`lessons.md`](./lessons.md)).
- **Rules are definitions.** A rule cannot exist without its premises and
  its conclusions, so they are its definition:
  `r: rule premises conclusions`. The engine is
  semi-naive forward chaining with explicit bounds (facts, rounds, term
  depth), so it always terminates and reports *why* it stopped.
- **The foundation is data.** The words of the notation, the words that
  name a kind of definition, the bounds, the names of the truth values and the verdicts are 23 roles of
  a foundation. The default binds them as issue #11 describes; a foundation
  written as links rebinds any of them, and the default itself can be
  redefined. An unknown foundation is an error.
- **Truth is four-valued and context-relative.** Evidence for and against a
  goal are read off separately; under the default foundation the four cases
  are Belnap's `true`, `false`, `both`, `neither`. Restricting the evaluation
  to contexts gives `relative-meta-logic` style relative truth without any
  kernel knowledge of the theories. A run cut by a bound answers `unknown`
  under every foundation.
- **A theorem is checked, never used.** A statement about every link of a
  network is proven over the closure, refuted by a counterexample, or left
  `unknown` with the instance that could not be derived.
- **Identity is structural, names are labels.** Partition refinement to the
  coarsest bisimulation yields canonical colours that double as a content
  hash. Lexicons (`ru.type: тип type`) rename consistently; a rendering is
  lossless when it round-trips and does not merge two names.
- **Foreign formats stay outside the kernel.** An importer can only produce
  links; one statement becomes one link that describes its subject, and an IRI becomes the same name
  whichever document mentions it, so ontologies meet on shared names. What
  joins the rest is an alignment network, which is data. The export is the
  inverse: a description is a triple, any other link is written whole, so
  a network survives a trip through RDF.
- **Parsing is reasoning.** A text is links between positions; a grammar is
  links; a parse is a derived link whose proof is its derivation. The host
  only cuts lines into tokens.
- **One JSON entry point.** CLI, WASM and JS all call `run_json`; the Rust/JS
  parity check is therefore a byte-for-byte comparison of responses.
- **Fewer parentheses.** All shipped `.lino` uses the `id: source target`
  form for a definition and indentation for what describes it; parentheses
  appear only around nested terms.

## Verification evidence

| Check | Where | Result at the last run |
|-------|-------|------------------------|
| Rust library tests (`src/kernel/*`, `src/import/*` and the rest of the crate) | `cargo test --all-features` | 189 passed |
| Kernel integration (`tests/integration/kernel.rs`) | every `networks/**/*.lino` parses, reads back from its own serialisation and defines no name twice; the whole corpus passes; the core proves its theorems; the lexicons cover every network | 12 passed |
| CLI integration (`tests/integration/kernel_cli.rs`) | `version`, `hash`, `prove`, `entails`, `value`, `merge` (in memory and on disk), `lint`, `normalize`, `foundation`, `render`, `conformance`, `api` | 15 passed |
| Import integration (`tests/integration/import.rs`) | the ten formats (nine and plain text) over committed fixtures, five serialisations of one vocabulary, merge with provenance | 10 passed |
| Convert integration (`tests/integration/convert.rs`) | `formats` names what `export` writes; each of the four export formats reads back with the same named hash; rules exported whole still derive; an unknown format refused; a table of prefixes replaces the built-in one; text read into tokens and every line parsed, the ambiguous one twice | 7 passed |
| Conformance corpus | `meta-ontology kernel conformance networks/conformance -n networks` | 15 suites, 89 cases, 611 checks, all passed |
| JS tests | `node --test js/tests/*.test.mjs` | 16 passed |
| JS conformance | `node js/tests/conformance.mjs` | the same 15 suites, all passed |
| Rust/JS parity | `node js/tests/parity.mjs` | 86 requests, 0 differences |
| Packed npm tarball | `node js/tests/pack-check.mjs` | installs into an empty project and runs the kernel from there |
| WASM module | zero imports, exports `memory`, `kernel_alloc`, `kernel_run_json`, `kernel_free_result` | 1,041,908 bytes, release build |
| Published ontologies | `experiments/popular-ontologies/run.sh` | 7,052,672 statements imported; 1,247 documents merged into 706,624 facts, repeatably, in memory and on disk with the same lines; every imported source, the three large dumps included, merged on disk into 13,886,351 facts with no conflict and every name defined once; four cross-ontology goals proven and one left `unknown` |

The last row is a measurement on downloaded files and is not part of CI; the
others run on every push.

## Known limitations and assumptions

- The theories are encoded as **rule systems checkable by the kernel**, not
  as complete proof assistants: OWL 2 is covered at the OWL 2 RL profile,
  ZFC/AFA axioms are formulas-as-data with membership rules, and dependent
  type theory is a demand-driven bidirectional checker for Π/λ/application,
  Nat and Bool. Every claim about them is pinned by a conformance case.
- **Proofs about the ontology** are proofs of universally quantified
  implications between link patterns over a bounded closure. They are not
  proofs of the Rust code, and a statement whose closure does not finish is
  answered `unknown`.
- **Not every published ontology was imported whole.** BabelNet was not
  imported (registration and a non-commercial licence). ConceptNet was read
  as a slice and Wikidata as a sample of entities. Every source that was
  imported, English WordNet, OpenCyc and the Gene Ontology included, was
  merged into one network on disk (`kernel merge --spill`); the merge in
  memory does not fit those three in the 3.1 GB the run had. Details and
  numbers are in [`popular-ontologies.md`](./popular-ontologies.md).
- **The npm package is not on the registry.** It is built, packed, installed
  and run in CI; uploading it needs the registry credentials of the
  organisation.
- The data writes `owl.Class` rather than `owl:Class`. The parser accepts
  both; the dotted form is the namespace convention of the networks. The
  limits of `links-notation` that remain (compound ids, a tab read as no
  indentation, a parenthesised group continued on the next line) are listed
  in [`notation.md`](./notation.md) and reported upstream.
- Lossless rendering requires the lexicon to cover every name. The Russian
  and Spanish lexicons cover every name of every network except the
  identifiers of published standards (`rdfs.subClassOf`, `owl.Thing`), which
  keep their spelling in every language. A network that adds names needs
  lexicon entries for them; `render` reports the names that have none.
