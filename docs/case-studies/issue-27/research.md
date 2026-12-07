# Research and solution options

The [requirements register](requirements.md) records the disposition of each
request. The [intake snapshot](data/intake.json) records the repository side
of the comparison. The literature below was checked against the primary
specifications, their maintainers' docs, and official dataset pages on
2026-12-07.

## Foundations and merge

The OMG Distributed Ontology, Model and Specification Language treats a logic
and the mappings between logics as explicit entities. Hets already integrates
logic-specific parsers, static checks, and proof tools. The OWL 2 profiles
show why each claim needs to name its semantics. The structural restriction
OWL 2 RL and the behavior of OWL RL/RDF rules on accepted RDF graphs are
different criteria. Lean and Metamath provide independent proof-checking
targets with explicit trusted inputs. These are candidates for an adapter
and an oracle for particular profiles, with a separate mapping to the
project's duplets. [OMG DOL](https://www.omg.org/spec/DOL/),
[Hets](https://github.com/spechub/Hets),
[OWL 2 Profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/),
[Lean reference](https://lean-lang.org/doc/reference/latest/),
[Metamath Proof Explorer](https://us.metamath.org/mpeuni/mmset.html).

The paired fixtures use a direct renaming to compare two vocabularies for the
same proof operations. This is cheaper to check than translating between
unrelated logics. For a new foundation, record its notation, class of models,
evidence algebra, and resource limits. Test corresponding positive, negative,
conflicting, and unknown judgments. For a logic-changing translation, export
each admitted axiom and goal, verify the correspondence with a second
checker, and measure preservation and reflection separately. A verified
MTS refinement also needs an explicit machine state and simulation
relation. The admitted profile and translation must accompany each claim.
[Earlier profile and embedding criteria](../issue-13/verification.md).

RDF Dataset Canonicalization can test equality modulo blank-node renaming.
PROV-O can express derivation and source relationships. Oxigraph provides an
independent RDF parser, serializer, and disk-backed store. OWL API offers
a Java implementation of OWL 2 syntax and ontology management. These tools
can independently test an RDF/OWL adapter and provenance-preserving export.
The adopted scoped merge keeps source contexts and admits cross-context
identifications through selected alignment and conflict policy. Choosing a
global identifier consolidation would require additional guarantees about
identity and change the observed shared-root fixture. A complete semantic
merge test needs to verify source claim preservation, stated conflict
policy, merged claims, and round-trip provenance per logic.
[RDF Dataset Canonicalization](https://www.w3.org/TR/rdf-canon/),
[PROV-O](https://www.w3.org/TR/prov-o/),
[Oxigraph](https://github.com/oxigraph/oxigraph),
[OWL API](https://owlcs.github.io/owlapi/).

## Internal descriptions and roots

The existing bootstrap makes roles, evidence, and bounds queryable as data.
An executable conflict rule gives the self-description an observable
negative case. Replacing the complete evaluator with its own description
would require a verified relation between the host's starting operations
and the description's evaluation steps. A data annotation provides an
inspectable claim, while a refinement proof supplies evidence for the
transition relation. The test target is an independent replay of both
positive and negative judgments, including a bounded unfinished run.
[Original self-description design](../issue-11/requirements-and-solutions.md),
[Grounded proof criteria](../issue-13/verification.md).

BFO publishes upper-level categories and relations. The source definitions
still decide whether similarly named roots in different ontologies denote
the same class. The scoped witness and existing upper alignments favor
explicit source identifiers and typed alignment. An exhaustive catalogue
must define what counts as a root, record source versions and checksums, and
validate each equality, specialization, or scoped distinction against that
source's interpretation. One structural shape can carry different intended
interpretations. An independently supplied correspondence is therefore
part of the verification contract. [BFO](https://bfo-ontology.github.io/),
[repository root survey](../issue-11/popular-ontologies.md).

The ConceptNet audit streamed the complete assertion archive and counted
34,074,917 assertions. The Wikidata audit pinned an official December 2026
archive and exercised the first 100 entities. The publisher distinguishes
full RDF statements from best-ranked `truthy` claims; substituting the latter
would omit part of the full-import criterion. The measured JSON dump alone
was about 158 GB compressed. A full run needs capacity for the source,
checkpoints, merged indexes, and proof checks. BabelNet's offline access
policy requires registration with an applicable affiliation and grants
limited use to approved applicants. The case study retains source URLs and
measurements so a licensed environment can reproduce the imports without
committing third-party source data. Compare counts, source hashes and
provenance by shard before combining them. Verify representative published
statements after merge and record any unsupported statement fields.
[ConceptNet audit](../issue-20/conceptnet.md),
[Wikidata audit](../issue-20/wikidata.md),
[Wikidata downloads](https://www.wikidata.org/wiki/Wikidata:Database_download),
[BabelNet downloads](https://babelnet.org/downloads).

## Parsing, representation, and emission

Grammatical Framework separates abstract syntax from concrete syntaxes and
supports parsing and linearization relative to a grammar. This is a useful
comparison for the example's shared interpretation and explicit generation
rules. Universal Dependencies supplies annotated multilingual morphology
and dependency structure. It can provide independent multilingual syntax
examples, with declarative coverage claims for the parts of each treebank
that the imported grammar actually handles. Natural Semantic Metalanguage
provides semantic-prime research and language-specific exponent evidence.
Its coverage is an input to a lexicon audit; a chart of exponents does not
supply a complete grammar. [Grammatical Framework manual](https://www.grammaticalframework.org/doc/gf-refman.html),
[Universal Dependencies](https://universaldependencies.org/introduction.html),
[NSM resources](https://nsm-approach.net/resources),
[NSM semantic primes](https://nsm-approach.net/archives/category/nsm-toolkit/semantic-primes).

The project can continue using its chart and representation as the shared
data model, adapt an existing grammar implementation, or keep external
compilers as checkers. This PR uses the first path and runs one grammar
mechanism for natural and formal statements. Adopting GF could add reusable
grammars and a differential checker where there are shared abstract types.
The earlier Universal Translator bridge provides a pinned typed-AST example.
For a formal target, compare parse and emitted behavior against its reference
parser or interpreter. For a natural language, choose one pinned corpus,
record the relevant language and context with each example, and require
expected interpretations for both expected ambiguities and rejected
readings. A text round trip alone checks form. A meaning round trip requires
a declared relation and an independent observation. [Universal Translator](https://github.com/link-foundation/universal-translator),
[existing bridge](../../../examples/grounded/translate.mjs),
[round-trip profile](../../../examples/ontology-roundtrip/profile.lino).

## Release and verification evidence

The repository's historical audit already kept a source archive for related
issues and PR feedback. The delivered work extends that trace with local
fixtures, the importer API, an executable round trip, and the existing
native/JS/WASM parity workflow. Each future compatibility claim needs pinned
inputs and output from the component that claims compatibility. The
automatic release derives versions from changeset fragments. An installable
artifact and a public registry release are separately observable events.
The public npm endpoint returned HTTP 404 for `meta-ontology-kernel` during
this audit, while the v0.18.0 release lists the installable tarball.
The public [explorer](https://link-foundation.github.io/meta-ontology/app/)
and [Rust API docs](https://link-foundation.github.io/meta-ontology/meta_ontology/)
both returned HTTP 200. The latest main-branch container run started
authenticated uploads but stopped when GHCR returned HTTP 405 for each
cancellation. The preflight now accepts that specific response after a
successful write authorization check. An independent mocked check requires
both `linux/amd64` and `linux/arm64` in the anonymously retrieved image
indexes. Published image access still needs a successful main-branch run.
The anonymous registry check from the development environment received HTTP
403 for both image token requests. [Main-branch run](https://github.com/link-foundation/meta-ontology/actions/runs/47459543151/job/145481398498),
[OCI Distribution Specification](https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md),
[registry regression](../../../experiments/issue-21/verify-ghcr.test.mjs).
[Historical data](../issue-20/data/github.json.gz),
[release workflow](../../../.github/workflows/release.yml),
[installable v0.18.0 release](https://github.com/link-foundation/meta-ontology/releases/tag/v0.18.0).
