# Verification for issue #13

[requirements.tsv](requirements.tsv) records the check IDs, observed scope and evidence. The archived issue and comments provide the expected results. The audited baseline is `2fa0d4fed6e19b340fc8c9cc9eb58a763e131366`. No issue was registered as a required sub-issue.

## Reproduce the checks

```sh
cargo build --locked --bin meta-ontology
python3 experiments/issue-13/witness.py docs/case-studies/issue-13/sources/issue.md
cargo test --locked
node experiments/issue-13/foundations.mjs
node experiments/issue-13/describe.mjs
node experiments/issue-13/operational.mjs
cargo build --locked --release --target wasm32-unknown-unknown -p meta-ontology-kernel-wasm
node --test js/tests/*.test.mjs
node js/tests/conformance.mjs
node js/tests/parity.mjs
node js/tests/pack-check.mjs
```

The Python program is the issue's own executable witness. Its 13 checks passed against the archived issue body. The native tests run the same 103 declarations under the grounded API with the anchor called `type` and the derived category renamed to `type-category`. The conversion test runs JavaScript and Python with the same typed program using a versioned external package.

```sh
translator_dir=$(mktemp -d)
npm install --prefix "$translator_dir" --ignore-scripts --no-audit --no-fund @link-foundation/universal-translator@0.29.0
node examples/grounded/translate.mjs "$translator_dir/node_modules/@link-foundation/universal-translator/js/src/index.js"
```

To reproduce the operational comparison, the script changes the round default from 64 to 1 in the descriptive operational network and in the executable registry independently. The unmodified network and the altered description both derived two facts and reported a fixed point in two rounds. Setting the registry bound to one still derived two facts in the first round and stopped at that bound. The grounded tests separately change the encoded rule role and observe fewer inherited memberships. [Operational probe](../../../experiments/issue-13/operational.mjs) · [Executable registry](../../../networks/kernel/foundation.lino) · [Descriptive network](../../../networks/semantics/operational.lino)

The finite description probe reads the poles of every occurrence in all eleven bases. It encodes the complete catalog in 717 duplets and attaches it to each foundation. Every host recovered all eleven records, including itself and the mutually recursive basis. The merged carriers contain 722–724 duplets each. These are stored descriptions with explicit associations and a known codec. [Description probe](../../../experiments/issue-13/describe.mjs)

Run `cargo test --locked rdfs_entailment_survives_a_dataset_round_trip_with_scoped_blank_nodes` for the RDF/RDFS slice. Two Turtle documents reuse `_:learner`. After N-Quads export and reimport, the named network hash matches the original. The RDFS rules derive subclass transitivity and inherited type for the course's learner. The catalog's learner retains its own type and the inherited claim about it is `unknown`. This exercises the existing RDF adapter and finite RDFS rules. [Import and proof regression](../../../rust/src/import/api.rs)

## Stage and additional scope

| Requirement | Implemented evidence | Remaining work or boundary |
| --- | --- | --- |
| S0 · baseline and traceability | Full discussion snapshot, archived witness, requirement register, baseline CI and legacy suites | The baselines are evidence for their exact revisions |
| S1 · generic duplets, atomic loading, occurrence identity | Strict two-pass graph loading, named materialization, cyclic graph and rejection tests | The input graph has finite size caps |
| S2 · forms, frames, comparison | Exact canonical tables, finite grounded forms, observed bisimulation, mirror tests, bijective pattern alpha renaming | A mechanized refinement proof of the Rust algorithms remains unavailable |
| S3 · meanings, type admissions, common vocabulary and multiple inheritance | R1 fixture with explicit bindings, admitted syntax and two parents, selected-grammar fixture with renamed and non-grounded roots | A full machine model of all MTS semantic constructs and a self-describing evaluator remain open |
| S4 · proofs, replay, unknown and conflict | Independent receipts, digest rejection, positive and negative support, open and transactional limit tests | General proof semantics and independently established completeness need a formal contract per profile |
| S5 · adapters and merge | Scope-preserving union, explicit alignment and provenance, RDF/RDFS entailment after dataset round trip with distinct blank-node scopes, and finite theory conformance tests | Need verified embeddings and exports per exact logic. Scope, semantics, soundness and proof system must be specified per adapter |
| S6 · runtime parity, labels and languages | Native CLI and WebAssembly JSON parity, en/ru/es lexicons, rename-invariant document and grounded cases, one Universal Translator execution | Need graph-defined stages, coverage per supported grammar, and semantics-preservation evidence per source-target pair |
| S7 · ecosystem | Pinned revision check, earlier detailed audit, changed-repository follow-up, and links to confirmed issues | Full migration and independent executable compatibility checks across the ecosystem remain open |
| W1 · compare common roots in the literature | RDFS, OWL, BFO, SUMO, Wikibase and Schema.org sources, plus link, type, entity, MTS and mutual recursion | These are selected upper vocabularies and a fixed interface |
| W2 · keep type as the default and allow redefinition | The default R1 uses `type: type type`. An explicit grammar runs over all eleven tested bases. Its roles can be changed in the graph | Each new grammar needs its own meaning and proof contract |
| W3 · describe every foundation and all ontologies by themselves | Every fixture declares its poles in LiNo. Each of the eleven hosts carries and recovers the complete eleven-basis catalog | Verified semantic self-hosting and full formal theories remain open |
| W4 · combine all ontologies, including scoped redefinitions | All eleven applications prove and replay after one deterministic scoped merge with 278 duplets. An aligned two-foundation merge also runs in WebAssembly | A general semantic merge needs a policy and adequate witnesses for the applicable logic |
| W5 · smallest topology and readability | Actual counts across identical application interface, exact reachable counts, separate full R1 measures, inputs written in LiNo | Requires a formal class of admissible encodings, pinned host assumptions, a lower bound and a readability evaluation |
| W6 · natural and formal languages | UTF-8 data round trip, typed AST, proof receipts and existing finite grammars | Unrestricted semantic fidelity is unverified. Context and intended interpretation need explicit inputs and a criterion for correctness |
| W7 · Universal Translator fully formalized | Actual typed AST from a pinned tool, link round trip, emission from decoded AST and differential execution | Needs all stages as admitted graph programs, complete catalogs and per-target evidence |
| W8 · infer semantics from topology | All-names-changed witness, grounded distinctions, explicit role discovery, and document structure | Some definitions share topology but have different intended meanings. Any recovery proposal requires an independently specified interpretation |
| W9 · collect data and propose plans | Issue snapshots, primary sources, examples, compatibility matrix and verification commands | Maintainer choice of additional logic contracts needs corresponding witnesses before they can be claimed |
| W10 · complete every requirement in one PR | Delivered work is on PR #14 | Issue-wide completion is blocked by the open criteria above |

The profile-specific verification target is a pair of executable embeddings and a receipt checker. For RDF, use dataset or named-graph scope and verify entailment and round-trip of blank node references with the declared serialization. For OWL, fix exact EL, RL and DL fragments and compare imported entailments with an independent reasoner, including a non-entailment or inconsistency case. For ZFC, check finite derivations against an explicitly axiomatized library with first-order binding and substitution, for example a Metamath set.mm certificate. For AFA, give a separate membership-graph bisimulation and decoration proof. For DTT, give context extension, capture-avoiding substitution and dependent conversion rules, then a Lean or Rocq checker for positive and negative universe cases. For the four-valued logic, enumerate the truth tables and distinguish independently supported positive and negative judgments. The repository has representative scenarios in each family. [Existing fixtures](../../../networks/conformance) · [Metamath set.mm](https://us.metamath.org/mpeuni/mmset.html) · [OWL 2 profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/) · [Lean universes](https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/)

A falsifiable translator plan first exposes the grammar, concrete syntax and typed representation, then records typing, adaptation, and emission as independently checkable transformations. Pin source and target grammars and run differential tests for the declared executable subset. Treat text, semantic rules, and observed external behavior as separate inputs. This allows grammar coverage or a specific semantic preservation statement to be checked as the representation grows.

A topology-only decoder receives the same input when two authors use the same graph with different external referents. For example, each author can identify the sole occurrence in a one-link self-closure with a different physical object. Any function of the input graph alone must return the same answer for both authors, although the intended referents differ. A contract for semantic recovery must therefore state which references or observations count as part of the input and when two interpretations count as equivalent. That contract can preserve the finite label-independent checks above.
