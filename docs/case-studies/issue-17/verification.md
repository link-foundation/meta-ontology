# Verification and scope audit

## Chronology

| UTC | Event and evidence |
| --- | --- |
| 2026-12-03 08:56 | PR #12 merged the frozen kernel, data theories and import/export corpus. [PR #12](https://github.com/link-foundation/meta-ontology/pull/12) |
| 2026-12-03 11:16 | PR #14 merged grounded identities, replaceable foundations and proof replay. [PR #14](https://github.com/link-foundation/meta-ontology/pull/14) |
| 2026-12-03 21:55 | PR #16 merged occurrence and semantic execution after its full regression run. [PR #16](https://github.com/link-foundation/meta-ontology/pull/16) · [Run 47175483884](https://github.com/link-foundation/meta-ontology/actions/runs/47175483884) |
| 2026-12-03 22:38 | Issue #17 requested structural representation of the different identity and constructor contracts. [Issue archive](data/issue.md) |
| 2026-12-03 22:42 | The follow-up requested a historical backlog and compatibility audit, external research and a single PR. [Comment](data/discussion.md) |
| 2026-12-03 22:48 | PR #18 opened. Its initial commit differs from main only by the placeholder file. Main was `8f27bdca7109bd69fd0c9bdd2296a4f253a09905` with tree `a90e4396d52c7272a6453d64448f06dfbe970eaf`. [GitHub comparison](https://github.com/link-foundation/meta-ontology/compare/8f27bdca7109bd69fd0c9bdd2296a4f253a09905...2765fd7b7da092df115a2ba2f85839faa5641a2e) · [Run 47221205229](https://github.com/link-foundation/meta-ontology/actions/runs/47221205229) |

## S0–S5 evidence

| Capability | Finding and decision |
| --- | --- |
| Grounded signatures and constructor | Existing. The semantic store indexes ordinary pairs separately from immediate self-incidence. A self-closure and a Child/Child class can therefore project to the same ordered poles. Replay the existing constructor and receipt to pin this intentional behavior. [Store implementation at the base](https://github.com/link-foundation/meta-ontology/blob/8f27bdca7109bd69fd0c9bdd2296a4f253a09905/src/kernel/grounded/program.rs#L249-L280) |
| Binary transport and merge | Existing. The document codec stores lists, nested objects and strings as duplets. Scoped merge keeps separate occurrence addresses and provenance. The example verifies a joint carrier with shared syntax plus a second round trip through merge of two isolated carriers. |
| Binding, equality and admission | The kernel's pattern alpha-equivalence compares rule patterns. Quantified formulas with nested scopes and typed symbols need an explicit grammar and lexical resolver. Each theory admits its own symbols and shared term entries before the external interpreter sees them. |
| Laws, interpretation and mapping | The missing piece is a versioned description of formulas, dependencies, finite interpretation tables and mapping claims. The minimal implementation is the corpus, a reusable reader and a finite checker. Its mathematical contract and finite losses are inspectable independently of the engine. |
| Self-description and handoff | The third theory represents the grammar and well-formedness of the fragment. The versioned AST, admitted signatures, model tables, claims and provenance provide the handoff stated in the [contract](contract.md). |

Typed first-order form (TFF) provided a reference for distinguishing function and predicate signatures and for sorted quantification. It would also require a translation with explicit guards for partiality, an additional carrier for provenance and mapping claims, and a different proof interface. Isabelle locales provide a reference for parameterizing facts and interpretations by assumptions. This example uses the common idea of scoped signature plus premises, with a much smaller finite verifier. An executable Isabelle or Lean adapter would need proof translations for a pinned target fragment. [TPTP language specification](https://tptp.org/UserDocs/TPTPLanguage/TPTPLanguage.shtml) · [Isabelle locale tutorial](https://isabelle.in.tum.de/doc/locales.pdf)

Replacing the semantic store's pair index would break the baseline and globally choose M's equality. Adding a third execution profile alone would leave the laws opaque. The typed structural profile meets the distinction using the current APIs. The differences follow from the S representation and the explicit M premises. They do not identify a new defect in an external project. Prior confirmed dependency findings and reproductions are recorded in the existing [ecosystem findings](../issue-11/filed-issues/README.md).

## OI01–OI16

All rows pass through the native CLI and JavaScript/WebAssembly in [verify.mjs](../../../examples/theory-fragment/verify.mjs). The [JSON report](data/report.json) records the scope and the tested results.

| ID | Recovered content or independently checked result |
| --- | --- |
| OI01 | A rule constructs the same ordinary class X with or without a stored X occurrence. R and X project to R/R, the two full self-closures share R, and the original semantic receipt replays. |
| OI02 | Both theories recover their contexts, declarations, typed formulas, models and provenance from binary storage. |
| OI03 | An independent expected AST checks the two binders, two Grounded premises, the equality biconditional and both ordered projections. An ungrounded equal-pole duplicate refutes each weakened formula while the original still evaluates true. |
| OI04 | S reconstructs three occurrences over two values and evaluates `form(R,R)` to X. The unguarded biconditional of equality by poles is false over these grounded values. |
| OI05 | Singleton M evaluates `form(R,R)` to R and recovers two distinct self-closure addresses over one value. Normalization, root grounding, admission and result grounding have distinct assumption records. |
| OI06 | The ordered pairs at R/O/C/L/U are all distinct. A call outside the selected five-value constructor fragment is explicitly inadmissible. |
| OI07 | Alpha-renaming preserves the AST. Reusing the other bound variable changes it. Reversing the projection frame swaps the ordered poles. Removing a binder gives an unresolved reference. |
| OI08 | The joint carrier preserves each law's owner and both observations. S's inequality and M's equality have the same term operands. |
| OI09 | The two Grounded declarations share a label and have different IDs. One explicitly shared AST takes different values in the two selected interpretations. |
| OI10 | Permuted declarations, changed labels and advisory notes preserve formal content and source references. Renaming and reordering every carrier occurrence also preserves the recovered document. |
| OI11 | A foreign context, a non-admitted symbol and a missing dependency are rejected. The interpreter checks only explicitly selected local statements. |
| OI12 | h preserves both poles and the admitted constructor call. Its collision refutes injectivity, equality reflection and preservation of disequality. It sends a non-self S value to the full self-closure and fails to reflect that predicate. |
| OI13 | g preserves both poles. The constructor counterexample has mapped result R and target result X. The mapping is therefore not an isomorphism. |
| OI14 | The joined carrier and each standalone export round-trip into canonical records with retained provenance. Scoped merge keeps both standalone entry addresses and associations resolvable. |
| OI15 | The reader recovers the third theory's role bindings, arities, lexical and reference conditions and occurrence-address equality. The external reader remains the bootstrap. |
| OI16 | Host outputs and checked models match across native and WASM. The original SE01–SE14 suite, conformance, receipt replay, packaging and parity checks are retained. [SE matrix](../issue-15/verification.md) |

The local regression run passed 309 Rust tests, 21 JavaScript tests, 611 conformance checks in 89 cases, and 168 existing native/WASM comparisons. The packaged kernel loaded and proved its smoke-test statement. The new corpus adds 36 selected model-law checks and eight claims per mapping. The mathematical S argument uses induction on natural height. The M root consequence uses the projection laws and FND_13 instantiated to the two grounded values. The finite checker verifies concrete model results and mapping claims, while the Lean reference provides the source theorem only. A complete MTS model, a general S-to-M mapping, and semantic bootstrap remain unestablished.

## Historical requirements requested in the follow-up

The archived [issue body, §12](data/issue.md) excludes full earlier MTS, execution and migration programs from the finite criterion. The subsequent comment also asks for complete delivery of prior open requirements. The table records the outstanding work and the required evidence. Passing OI01–OI16 supplies the finite theory comparison only.

| Earlier work | Delivered evidence and remaining criterion |
| --- | --- |
| #1 / PR #2, R2–R6, R9, R12–R13 and M1–M5 | The dictionary, CLI and WASM ship, with 65 primes in three language bases and CI word coverage for README. The [roadmap](../../../ROADMAP.md#milestone-m1--make-the-dictionary-solid-) records repository-wide vocabulary and tokenizer work, the other 17 prime tables, deeper alignments and graph tooling, the HTTP service, the React browser application and deployment, and governance, performance and release stability criteria. Completing those needs authoritative language data, the service and browser acceptance suites, and separate production deployment evidence. The R9 publication premise has changed. The [crate index](https://index.crates.io/li/no/lino-objects-codec) lists version 0.9.4 for Rust 1.87 and version 1.1.0 for Rust 1.100, above this repository's 1.88 MSRV. The service and web transport are still absent. A layered codec integration can start with the compatible release and retain the current JSON kernel API. |
| #3 / PR #4, #5 / PR #6, #8 / PR #9 | Independent documentation deployment, a catalog and ingestion contract, and lockfile/publishing CI were delivered and have case studies or release evidence. No additional issue-17 changes to these paths were identified. [Deployment](https://github.com/link-foundation/meta-ontology/pull/4) · [Catalog](../issue-5/README.md) · [Publishing fix](https://github.com/link-foundation/meta-ontology/pull/9) · [Release](https://github.com/link-foundation/meta-ontology/releases/tag/v0.14.0) |
| #11 / PR #12, R20 and R35, complete executable formal theories and universal language coverage | Finite RDF/RDFS, OWL, ZFC, AFA and dependent-type conformance examples and four sample chart-parser grammars are registered. For full formal profiles, pin executable source theories and their proof checkers, then demonstrate sound export and translation against them. For broader grammar coverage, define an input corpus and an observable meaning-preservation criterion per language. Topology alone underdetermines arbitrary-language meaning recovery. [Earlier requirement register](../issue-11/requirements-and-solutions.md) |
| #11 / PR #12, R23 and M5, npm publication | CI packs the `meta-ontology-kernel` package and exercises its proof API. npm publication still requires publishing access for the package and an authorized release mechanism. The Rust package has an independent release path. [Package requirement and verification](../issue-11/requirements-and-solutions.md) |
| #1 and #11 / PR #12, R1, R3 and R28, coverage of ontology imports and alignments | Nine formats were imported and the checked merge reached 13,886,351 facts. The ConceptNet and Wikidata inputs were samples, and BabelNet requires registration and licensing. A complete run needs rights to acquire and use each input, exact source manifests, and sufficient storage for a verified spill merge. A claim about all self-defined concepts also needs a specified set of ontologies and a convention for identifying equivalent concepts. [Imported sources and limits](../issue-11/popular-ontologies.md) |
| #13 / PR #14 and #15 / PR #16, S3–S5 and W3–W5 | This PR adds scoped finite law data, checked mappings and limited protocol self-description. A full mechanized MTS machine refinement, verified proof translations across external logics, general semantic compatibility and self-hosted execution still need fixed calculi and reference checkers. Global minimality needs an admissible representation family, cost model and lower bound. [#13 register](../issue-13/verification.md) · [#15 register](../issue-15/verification.md#earlier-requirements-revisited) |
| #13 / #15, S6–S7 and W6–W8/W10 | Prior examples exercise several engines, a pinned Relative Meta Logic exchange, and a translator typed AST. Complete cross-language semantics, topology-only semantics and ecosystem-wide adoption are not established. Specify observable behavior per translation pair and validate each protocol at pinned revisions. Ecosystem migration requires changes and independently verified acceptance in those repositories. [Reference implementations](../issue-15/engines.md) |

For a future external proof exchange, the first finite deliverables can use the current source references, selected scopes and models, and the decoded AST as stable inputs. The resulting evidence can then be checked against each external calculus without treating scoped union as automatic agreement between the theories.
