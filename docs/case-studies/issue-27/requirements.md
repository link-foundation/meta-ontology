# Requirement register

The [intake](data/intake.json) records the source wording for this register.
The inherited requirements refer to the [canonical list](../../../REQUIREMENTS.md)
and [roadmap](../../../ROADMAP.md). The historical source archive and feedback
are available in [issue #20](../issue-20/) and its
[requirement-to-evidence register](../issue-20/verification.md).

## Issue #27

| Request | Implementation and evidence | Remaining acceptance criteria |
| --- | --- | --- |
| Support multiple equivalent foundations | The paired core and symbolic cases in [foundations.lino](../../../networks/conformance/foundations.lino) compare positive support, negative support, conflict, and missing evidence after a rule runs. [Eleven carrier hosts](../issue-13/verification.md) cover a common interface. | Supply explicit models, forward and reverse translations, and checked preservation and reflection per logic. Syntactic renaming and agreement on these queries do not establish equivalence between arbitrary axiom systems. |
| Merge ontologies | The existing [merge corpus](../../../networks/conformance/merge.lino) checks isolation and provenance. The new shared-root case checks retained statements, materialized references, conflict witnesses, and reverse input order. | For each admitted pair, specify what claims each source lends to the merged context. Check imports, local identity, declared alignment, preservation, and consistency against the selected logic. Complete the authorized dataset imports in R28. |
| Describe the ontology inside itself | [Bootstrap](../../../networks/kernel/bootstrap.lino), [semantics](../../../networks/semantics/), and [theorems](../../../networks/theorems/self.lino) are links. The new regression makes an explicit conflict refute an internal theorem. | Specify the evaluator and trusted bootstrap for each full semantic profile. Prove refinement against an independently specified model where the historical contract calls for it. |
| Support all root concepts needed to represent worlds | The [survey](../issue-11/popular-ontologies.md), [alignment suite](../../../networks/conformance/alignments.lino), and scoped-root merge cover explicit names, relations, and separate identities for the selected worlds. | Pin an ontology set and enumerate and classify every root in those sources. Verify selected equivalence, narrower, and broader relations independently. A world or root without a source definition has no reference interpretation to verify against. |
| Parse and represent formal and natural languages | The [host adapter](../../../rust/src/import/syntax.rs) runs graph-defined chart rules for supplied grammars. API tests and [parity](../../../js/tests/parity.mjs) cover ambiguous natural-language parses, proof traces, formal arithmetic, and incomplete derivations. | Select exact grammar versions and verify syntax and interpretation on an independent corpus per language. Complete natural-language interpretation requires context, language-specific choices, and evidence about meanings beyond the words. |
| Emit formal and natural languages | The same host API emits canonical tokens from a selected tree. The [round-trip example](../../../examples/ontology_roundtrip.rs) verifies two meaning-preserving examples across English, Spanish, and a formal syntax. | Admit a graph-defined interpretation and realization profile for each supported pair, with independent reparsing or execution. Define treatment of ambiguity, layout, and language-specific surface form. |
| Collect repository and online evidence, compare components, and propose plans | [Intake data](data/intake.json), this register, and [research notes](research.md) are retained here. The notes compare standards and libraries against each implementation boundary. | The retained evidence is scoped to the sources named in the register. |
| Deliver and verify the full scope in one PR | The bounded changes and verification are in [PR #28](https://github.com/link-foundation/meta-ontology/pull/28). | The universal claims and incomplete inherited criteria below remain open. |

## Inherited coverage at the comparison revision

| Requirement | Evidence or open condition |
| --- | --- |
| R1 | The ten-source [survey](../issue-11/popular-ontologies.md) supplies the required starting set. The broadened root inventory and full imports remain open under R3 and R28. |
| R2 | All 65 primes and 20 language declarations ship. English, Spanish, and Russian are complete in the project. Verify additional authoritative exponent tables before promoting any of the 17 provisional declarations. [NSM evidence](../issue-20/README.md#decisions-and-research). |
| R3 | The cyclic seed and named upper mappings ship. Lower-level mappings and exhaustive identification of roots need a finite versioned inventory and relation witnesses. [Alignment corpus](../../../networks/conformance/alignments.lino). |
| R4 | The loader accepts the seed cycle and the kernel admits self-links. [Dictionary tests](../../../rust/tests/unit/dictionary.rs). |
| R5 | README and dictionary definitions are covered. Review the remaining Markdown, Rust comments, and multilingual lexicon prose and add verified definitions or reasoned exceptions. [Vocabulary plan](../../plan/07-ci-coverage-check.md). |
| R6 | CI rejects unknown words with file and line locations for the checked text. Extending the checked set depends on R5's curation. [Word tests](../../../rust/tests/unit/words.rs). |
| R7, R8 | LiNo dictionary storage and the CLI's `lino-arguments` bridge ship. [Original register](../issue-1/requirements-and-solutions.md). |
| R9 | The Rust and JS services use `lino-objects-codec` for `text/lino`. The optional native codec is enabled by default and the HTTP parity suite checks both representations. [Rust surface](../../../rust/src/surface.rs), [HTTP parity](../../../js/tests/http-parity.test.mjs). |
| R10, R11 | The Rust library and native CLI ship. Graph, mapping, and service commands are also available. [Rust surface](../../../rust/src/). |
| R12, R13 | Both services, container and Helm definitions, and the React/WASM explorer ship. The public explorer and Rust API docs responded during this audit. [Service guide](../../plan/05-microservice.md), [browser guide](../../plan/06-web-app.md). |
| R14, R15 | Ordered alternate definitions are tested and the project is Unlicensed. [Dictionary tests](../../../rust/tests/unit/dictionary.rs), [license](../../../LICENSE). |
| R16, R17 | The required root documents, plans, and the original case study are present. [Plans](../../plan/), [issue #1 case study](../issue-1/). |
| R18, R19 | The frozen kernel, duplet and bootstrap conformance remain available. [Kernel corpus](../../../networks/conformance/bootstrap.lino). |
| R20 | Bounded RDF/RDFS, OWL 2 RL, ZFC, AFA, and dependent type fragments are executable. Specify admitted inputs, semantics, and executable conformance per complete theory advertised under R40. [Theory corpus](../../../networks/conformance/). |
| R21 | Scoped merge, pattern types, bisimulation, and four-valued evaluation have conformance evidence. General logical conservativity depends on a chosen logic and interpretation. [Kernel corpus](../../../networks/conformance/). |
| R22 | Name-first identity, canonical hashes, and the shipped Spanish and Russian lexicons are covered. Any added language requires lossless rendering checks for its own lexicon. [Lexicon suite](../../../networks/conformance/lexicons.lino). |
| R23 | Operational links, shared JSON, native/WASM parity, and a tested installable GitHub package ship. Public npm publication depends on first publication and registry authorization. [Release v0.18.0](https://github.com/link-foundation/meta-ontology/releases/tag/v0.18.0). |
| R24, R25 | The ecosystem audit, issue links and issue #11 study are retained. Upstream execution remains under R41. [Audit](../ecosystem-foundation-audit.md), [issue #11 case study](../issue-11/). |
| R26, R27 | Replaceable foundations and internal theorems have conformance fixtures. This PR adds renamed proof agreement and explicit contradiction detection. [Foundations](../../../networks/conformance/foundations.lino), [self-theorems](../../../networks/conformance/self.lino). |
| R28 | Published samples, a nine-source spill merge, and a complete ConceptNet assertion archive import have evidence. The full joined corpus, Wikidata full statements, authorized BabelNet, and closure across imported scopes remain open. [Published sources](../issue-11/popular-ontologies.md), [ConceptNet](../issue-20/conceptnet.md), [Wikidata](../issue-20/wikidata.md). |
| R29, R30, R31 | The notation linter, shared dictionary, definition and description separation, and shipped lexicon agreement cover project data. Requirements for additional vocabularies remain in R2 and R5. [Notation suite](../../../networks/conformance/notation.lino). |
| R32 | The earlier design choices and corrections are recorded. [Lessons](../issue-11/lessons.md). |
| R33 | Foundations, rules, policy, alignments, lexicons, prefixes, and shipped grammars are replaceable data. Full theory and language contracts require separate checks under R40 and R41. [K30](../issue-11/requirements-and-solutions.md). |
| R34 | The RDF format exporters and spill merge are implemented and covered. Reproduction on a complete authorized corpus still depends on R28. [RDF suite](../../../networks/conformance/rdf.lino). |
| R35 | The graph chart parser, sampled grammars, unknown handling, and reading traces are exercised. New host commands expose parse and emission, with language-specific breadth tracked in R41. [Parsing suite](../../../networks/conformance/parsing.lino). |
| R36 | Pages is built and deployed independently of package publication. See the [deployment record](../issue-3/). |
| R37 | Catalog IDs, provenance, search, interchange, and ingestion contracts have implementation and tests. [Catalog case study](../issue-5/). |
| R38 | Lockfiles, packaging, version selection, and release triggers are in place. Publication requires the relevant authorized workflow. [Release and packaging evidence](../issue-20/delivery.md). |
| R39 | Finite grounded forms, scopes, patterns, proof judgments, and RDF exchange have reproducible S0–S5 evidence. [Grounded forms](../issue-13/verification.md). |
| R40 | A full MTS machine model and mechanized refinement, complete profiles with independent proofs and embeddings, and complete graph-defined execution remain open. [Semantic execution](../issue-15/verification.md), [formal fragments](../issue-17/verification.md). |
| R41 | This PR exercises graph-defined interpretation and realization for three forms. Complete language-pair semantics, independent upstream execution at pinned revisions, and a minimality theorem with an agreed cost model remain open. [S6–S7 and W5–W10](../issue-13/verification.md#stage-and-additional-scope). |
| R42 | The occurrence and semantic execution modes, receipts, and finite engine contracts are reproduced by SE01–SE14. [Execution register](../issue-15/verification.md). |
| R43 | The finite scope and constructor-law contracts have Rust and WASM evidence under OI01–OI16. [Identity register](../issue-17/verification.md). |
| R44 | The scoped comparison driver verifies exact evidence, differences, and unresolved cases in a finite profile. [Meaning comparison](../issue-19/). |
| R45 | The Rust and JS services, native container entry points, Helm deployments, and React/WASM product workbench ship. Distribution and CI evidence for the relevant revision are in the [delivery audit](../issue-20/delivery.md). |
| R46 | Merge-ref, language tooling, lockfiles, packaging, release, and architecture gates exist. This PR handles GHCR's HTTP 405 after upload authorization and checks both published Linux architectures. Registry authorization, successful publication on main, and additional change-aware coverage remain open. [Delivery audit](../issue-20/delivery.md), [registry evidence](research.md#release-and-verification-evidence). |
| R47 | The historical archive and this register retain the audit. The implementation portion remains open for all incomplete inherited criteria recorded here. [Historical evidence](../issue-20/verification.md). |

The roadmap also tracks longer-term work in M1, M2, and M5. R5 covers M1
vocabulary and R2/R3 cover M2 exponents and alignments. The dictionary graph
and mapping commands already ship. M5 still includes a LiNo-backed dictionary
schema, documentation across lexicon languages, validated registry publication,
whole-corpus performance runs, contributor scaffolding, and coordinated
stable API and release commitments. Finite tests here do not verify those
milestones.
