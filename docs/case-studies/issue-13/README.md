# Issue #13 · Grounded identity and replaceable foundations

[Issue #13](https://github.com/link-foundation/meta-ontology/issues/13) proposes the MTS grounded profile alongside the existing duplet kernel. The last comment broadens the experiment to alternative roots, formal and natural languages, and a comparison by stored links. This case study records what the same executable interface can demonstrate over those roots and which requirements remain open. [Pull request #14](https://github.com/link-foundation/meta-ontology/pull/14)

## Baseline and sources

The implementation starts from `2fa0d4fed6e19b340fc8c9cc9eb58a763e131366`, the 0.12.0 release after PR #12. Issue #13 had no GitHub sub-issues. The PR conversation, inline comment and review endpoints returned no entries at the start of this work. Source snapshots retain the published body and the five issue comments. [Previous implementation and experiments](../issue-11/README.md) · [Baseline commit](https://github.com/link-foundation/meta-ontology/commit/2fa0d4fed6e19b340fc8c9cc9eb58a763e131366)

| Snapshot | Evidence |
| --- | --- |
| [Issue body](sources/issue.md) | R1 proposal, acceptance tables, executable witness and primary MTS references |
| [First comparison](sources/comment-7340900695.md) | PR #12 versus MTS, the five-link counterexample, C01–C10 |
| [Root experiment](sources/comment-7342526801.md) | Alternative roots, label versus definition, runtime observations |
| [First scope expansion](sources/comment-7342601040.md) | Popular roots, link counts and formal and natural language representation |
| [MTS response](sources/comment-7343302722.md) | Conditional uniqueness, typed admission, R01–R10 |
| [Expanded scope](sources/comment-7373047345.md) | Popular roots, link counts, self-description, merge and Universal Translator |

The legacy kernel already provides imports, deterministic policy-driven merges, rendering, traces and finite conformance witnesses for several theories. Its unobserved, ordered bisimulation identifies all nodes in a total, unlabeled carrier when the universal relation is used. Topology can still distinguish exact graphs because that relation preserves sharing. The development choice was to expose a separate grounded command in the same API. Existing applications can keep the legacy rules, syntax and equivalence observations. [Legacy architecture](../issue-11/architecture.md) · [Grounded API](api.md)

## Four observations on a link

Let a finite occurrence package have a set of named links and two total ordered pole functions. The names resolve references within a package. A source location is represented by its source identifier and declaration ordinal. The following observations give distinct information.

| Observation | Construction | On the five-link basis |
| --- | --- | --- |
| Occurrence | The selected occurrence is the same declaration | Five occurrences |
| Exact rooted graph | Assign numbers in first-visit pole order and list both numbered edges of every reached occurrence | Five distinct rooted tables |
| Observed bisimulation | Compare the self-incidence bit of each ordered pole at every visited pair, then follow both poles | Five distinct forms |
| Grounded form | Start at self-incidence, recursively require grounded witnesses for all non-self poles, and intern the ordered signatures | Five distinct forms |

For exact identity, ordered traversal defines a bijection from reached occurrences to table rows. Two equal tables give an isomorphism by matching their row numbers, and an ordered rooted isomorphism gives the same table. This also accounts for shared targets and cycles. Source order and names do not affect that table.

For grounded identity, remove each immediate self edge when calculating dependencies. A worklist starts with links having no remaining dependencies. Each emitted link records an ordered pair of either a self marker or an already emitted form. Induction on the worklist proves that each emission has a finite witness. Induction on the depth of any finite witness proves the converse. A mutually recursive dependency with no finite witness stays ungrounded. Five separate whole self-loops retain five occurrences and have one grounded form. A repeated pair of poles can be represented by separate input occurrences even when a particular executable package requires unique pairs.

MTS A1 identifies two grounded links when there is no finite recursive distinction between them. Two fully self-closed links are grounded by definition. They agree on self-incidence at both poles and have no non-self poles through which to derive a difference. A1 therefore identifies them. Existence requires a witness or a separate assumption. The finite profile supplies an explicit witness, `type: type type`. Alternative application roots can have other shapes. [Pinned MTS definitions and axiom](https://github.com/netkeep80/anum_docs/blob/12d300add3eab133679675ba5f491e13794d8a9f/proofs/lean4/MtsFoundation.lean#L70-L124) · [Uniqueness theorem](https://github.com/netkeep80/anum_docs/blob/12d300add3eab133679675ba5f491e13794d8a9f/proofs/lean4/MtsFoundation.lean#L167-L175)

An orientation marker contains itself once and the separately selected body once. The position of its self pole determines whether the context swaps the physical poles. Selecting one of two opposite markers changes the local view. Swapping every physical pole and the selected marker together preserves both the local graph and its proof receipt. The profile admits explicit semantic assertions in this view. For example, the root's meaning binding is present in the R1 packet as an admitted fact. Removing the admission leaves its structural occurrence available and yields an empty relation.

A proof loads one packet's admissions, evaluates pattern rules against a snapshot, and adds distinct conclusions until a round adds no fact. Only admitted facts and rules participate. A verifier uses the packet digest and checks substitutions, premises, rule application and conclusions in order. The evaluator's rule semantics is the trust boundary. The checker verifies support for either sign of a selected claim. Exhausting a resource budget returns a diagnostic. Proving the absence of a witness requires an additional argument.

## Alternatives and link counts

Each candidate below supplies an anchor and two handles to the same explicit grammar and application. The application admits one fact and one rule whose conclusion is a different fact. A list of links selects tags for literal, variable, pair and rule roles. Every row produced `PROVED` and replayed as `VALID`. The standards-derived rows are small LiNo projections of the relevant upper vocabulary and its relationships. [Inputs and requests](../../../examples/grounded/requests.mjs) · [Metric script](../../../experiments/issue-13/foundations.mjs)

| Candidate | Basis occurrences | Grounded occurrences | Grounded forms | Exact rows from anchor | Application occurrences | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `type`, full self-closure | 3 | 3 | 3 | 1 | 22 | 25 |
| `link`, rename of the `type` topology | 3 | 3 | 3 | 1 | 22 | 25 |
| `entity`, independent self-closures | 3 | 3 | 1 | 1 | 22 | 25 |
| RDFS `rdfs:Resource`, typed by the meta-class `rdfs:Class` | 3 | 3 | 2 | 2 | 22 | 25 |
| OWL 2 `owl:Thing`, with explicit `owl:Class`, `owl:Nothing` and `type` | 4 | 4 | 3 | 3 | 22 | 26 |
| BFO `Entity` with Continuant and Occurrent | 3 | 3 | 2 | 1 | 22 | 25 |
| SUMO `Entity` with Physical and Abstract | 3 | 3 | 2 | 1 | 22 | 25 |
| Wikibase Entity with Item and Property | 3 | 3 | 2 | 1 | 22 | 25 |
| Schema.org `Thing` with Person and Organization | 3 | 3 | 2 | 1 | 22 | 25 |
| Three-link mutual recursion | 3 | 0 | 0 | 3 | 22 | 25 |
| Five-link MTS basis | 5 | 5 | 5 | 1 | 22 | 27 |

The count is the number of stored source occurrences, including the grammar, rule, lists, and admissions. Reference mentions and characters in identifiers contribute zero. A nonempty carrier needs at least one occurrence, so the one-link `type` anchor meets that lower bound for storage of an anchor alone. The table measures a fixed encoding of one application. A lower bound for complete theories or translators needs a defined family of encodings, a cost model for host primitives, and a formal account of what all candidates must preserve. Reader comprehension also needs its own evaluation. The full R1 meaning and inheritance fixture has 103 source occurrences, 107 links after inference, 14 supported facts and two proof steps. Keeping the separate `link` self-loop in the legacy bootstrap costs one occurrence and preserves the existing catalog identifier. The grounded default uses `type` with a single self-closed anchor.

RDFS Resource is the class of all resources in the RDFS vocabulary, while `rdfs:Class` classifies classes. OWL 2's `owl:Thing` denotes the top class of individuals. EL, RL and DL supply different language and reasoning contracts. Their full semantics cannot be read from the top-class hierarchy. [RDF Schema 1.1](https://www.w3.org/TR/2014/REC-rdf-schema-20140225/) · [OWL 2 Profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/) · [OWL 2 Direct Semantics](https://www.w3.org/TR/2012/REC-owl2-direct-semantics-20121211/)

BFO and SUMO use upper-ontology categories. Wikibase uses Entity as a data-model family with internal identifiers, statements and references. Schema.org uses Thing as the broad class at the top of its vocabulary. These differ from a logical universe such as Lean's `Type u`, where moving between universes changes the judgment. [BFO 2020](https://github.com/BFO-ontology/BFO-2020) · [SUMO upper declarations](https://github.com/ontologyportal/sumo/blob/master/Merge.kif) · [Wikibase Entity model](https://github.com/wikimedia/mediawiki-extensions-Wikibase/blob/master/docs/topics/entitytypes.md) · [Schema.org Thing](https://schema.org/Thing) · [Lean universes](https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/)

A scoped union of all eleven application packets preserved 278 duplets and their provenance. Reversing the inputs produced the same result. All eleven proofs replayed in the union, with each selected context leaving a neighboring context's conclusion unsupported. A `type` and OWL example adds a supplied relation between their roots for a total of 53 duplets. It preserves both identities and verifies both contexts in WebAssembly. For foreign vocabulary and logical conflict examples, the existing importer and merge policies offer separate evidence. [Full merge experiment](../../../experiments/issue-13/foundations.mjs) · [Aligned merge example](../../../js/tests/grounded.test.mjs) · [ZFC/AFA conflict witness](../../../networks/conformance/merge.lino) · [Earlier real-dump measurements](../issue-11/README.md)

## What the Universal Translator can exchange

The pinned `@link-foundation/universal-translator@0.29.0` parsed a JavaScript function, built its typed program AST, and emitted Python from the AST recovered from 431 duplets. The original and emitted programs each printed `42`. The typed AST fixture also round-trips through the native and WebAssembly JSON APIs without installing the translator in CI. The sample exercises a function, typed parameter and return, multiplication, literal arguments, and console output. A separate witness round-trips Unicode text, including English, Russian and Spanish. [Reproducible example](../../../examples/grounded/translate.mjs) · [Translator source revision](https://github.com/link-foundation/universal-translator/tree/fd1876ab3a7f774846ef79d4eaa8f5cadfc2f9cc)

The document format recovers JSON values from a self-closure, an ordered tag chain, bit and byte lists, and an entry link. UTF-8 bytes carry the spelling of text data. The tests rename every link, reorder declarations and recover the same value. This demonstrates decoding using a known protocol. Languages can also use link-valued grammars and evaluation rules, as the existing data-driven chart parser demonstrates. Each semantic interpreter still needs an agreed entry convention and documented observation rules. [Grammar conformance](../../../networks/conformance/parsing.lino)

For an arbitrary **finite** representation, a named occurrence package can describe all its declared links without losing cycles or sharing. A finite record format can use lists of tagged pairs with identities and edge endpoints recorded explicitly. Under that encoding the record for a finite program, grammar, proof, natural-language utterance or a foundation itself is representable within the resource limits. A finite representation can equally encode syntax for an infinite theory. Recovering a theory's intended judgments requires the corresponding interpretation, and in an open setting multiple interpretations can agree on the same input topology. Syntax interchange alone supplies no criterion for choosing the intended one. The translator's bindings and target-specific adapters still run in Universal Translator, and the example is an end-to-end execution witness for the selected program.

## Implementation record and open requirements

[The verification matrix](verification.md) binds every enumerated acceptance check, the S0–S7 plan, and the additional member requirements to evidence and possible solutions. The [ecosystem revision check](ecosystem.md) follows up on the thirteen audited repositories and reviews Universal Translator. The strict profile, comparative experiment, contextual proof and merge, and typed document exchange advance those requirements. The following requirements remain open.

- Full proof-preserving coverage for external ontologies, including OWL 2 EL/RL/DL, ZFC, AFA and dependent type theory, needs formal embeddings and external replay. Existing conformance cases exercise selected fragments. A bounded finite rule registry cannot be a sound, complete decision procedure for the truths of every formal system. [Theory corpus](../../../networks/theories)
- Full Universal Translator formalization needs graph-defined grammars, analysis, transformations, emitters and libraries with semantic preservation checks per supported source-target pair. Round-tripping arbitrary natural-language strings is possible as data. Perfect interpretation and translation of all utterances from topology alone is underdetermined when external context and intent are unspecified. [Universal Translator](https://github.com/link-foundation/universal-translator)
- A general semantic merge needs stated mappings and conflict policy for each relevant interpretation. A graph union establishes preservation of occurrences. It cannot certify that arbitrary conflicting theories are jointly satisfiable. Renamings and exchange schemas also need conventions shared across independently authored foundations.
- Global semantic recovery and minimal topology are unverified. A proof of minimality would require fixing what the machine may assume, the domain of inputs, and the observations all competing encodings preserve. The measurements establish costs for the supplied cases. A formal proof of this Rust implementation against the complete MTS specification and migrations of all ecosystem repositories are outside the verified boundary.

These open criteria prevent issue-wide completion. The finite witnesses can be reproduced independently using the commands in the verification matrix.
