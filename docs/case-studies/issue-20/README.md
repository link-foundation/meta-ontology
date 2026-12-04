# Historical requirements audit

[Issue #20](https://github.com/link-foundation/meta-ontology/issues/20) asks
for a repository-wide audit and implementation of every recovered requirement.
This audit includes the parallel open issues on
[meaning comparison](https://github.com/link-foundation/meta-ontology/issues/19)
and [distribution](https://github.com/link-foundation/meta-ontology/issues/21).
There were no formal linked sub-issues or dependency records on #20.

## Evidence

The baseline is `43b5a374520c5df9876f1c25a8cf614cad7669a9`.
[The GitHub snapshot](data/github.json.gz) has the public descriptions of 11
issues and 11 pull requests, 59 issue and pull request conversation comments,
and the inline review and review lists, both empty at collection. It retains
source URLs, bodies, timestamps, status, and author names. The snapshot
covers issues #1, #3, #5, #8, #11, #13, #15, #17, #19, #20 and #21, and
PRs #2, #4, #6, #7, #9, #12, #14, #16, #18, #22 and #23.
Requirements from the earlier case studies and the current open issues are
cross-referenced in the [verification matrix](verification.md).
The [issue #21 study](../issue-21/distribution.md) records the distribution requirements
and their verification commands.

```sh
gzip -dc docs/case-studies/issue-20/data/github.json.gz | jq 'keys'
gh issue view https://github.com/link-foundation/meta-ontology/issues/20 --comments
gh api repos/link-foundation/meta-ontology/issues --paginate -f state=all --method GET
gh api repos/link-foundation/meta-ontology/pulls --paginate -f state=all --method GET
gh api repos/link-foundation/meta-ontology/issues/23/comments --paginate
gh api repos/link-foundation/meta-ontology/pulls/23/comments --paginate
gh api repos/link-foundation/meta-ontology/pulls/23/reviews --paginate
```

The maintainer's three PR #12 follow-ups are the source for R26–R35.
Later archaeology requests broadened work on grounded forms, semantic
execution and scoped laws to earlier unfinished criteria. The previous
verification reports already distinguish the finite witnesses from the
broader claims and give their original reproduction steps.
[PR #12 follow-ups](https://github.com/link-foundation/meta-ontology/pull/12#issuecomment-7337835231) ·
[#13 follow-up](https://github.com/link-foundation/meta-ontology/issues/13#issuecomment-7373047345) ·
[#15 follow-up](https://github.com/link-foundation/meta-ontology/issues/15#issuecomment-7387616408) ·
[#17 follow-up](https://github.com/link-foundation/meta-ontology/issues/17#issuecomment-7394571660)

## Decisions and research

- **Catalog and HTTP.** Build on the Rust catalog's stable IDs and versioned
  export. A second writable store would require identity and merge policy in
  two places. Axum provides typed URL and JSON handlers, a shared catalog,
  and a bounded blocking kernel transport. Node consumes the same export and
  calls the WebAssembly kernel. That lets CI compare observable responses from
  both services, including a proof receipt. The two object-codec releases use
  the same readable Links Notation format. Rust 0.9.4 is compatible with the
  declared MSRV. The 1.1.0 release requires Rust 1.100.
  [Axum router](https://docs.rs/axum/latest/axum/struct.Router.html) ·
  [Codec index and MSRVs](https://index.crates.io/li/no/lino-objects-codec) ·
  [Catalog contract](../issue-5/README.md)
- **Web browser.** A tree layout would drop or obscure cycles that define the
  seed ontology. The browser builds a directed graph from definition words
  and typed relationships, marks edges in cycles, and focuses the selected
  concept or shows the whole catalog. Cytoscape supplies graph interaction,
  Link Foundation UI supplies LiNo-described controls, and the packaged
  kernel supplies the proof and localized notation panels. Vite's relative
  base supports the project Pages subdirectory. A static artifact keeps the
  browser independent of a live API service.
  [Cytoscape](https://js.cytoscape.org/) ·
  [Link Foundation React bindings](https://github.com/link-foundation/ui/tree/main/packages/ui-react) ·
  [Vite static deployment](https://vite.dev/guide/static-deploy.html)
- **Delivery.** The GitHub Pages API reports `build_type: workflow` for this
  repository. Publish the exact browser artifact tested by Chromium together
  with Rust docs using the Pages deployment action. Keep this job independent
  of both registry publication jobs. Build containers on native runners for
  both architectures before publishing their manifest. Package JavaScript
  from its locked dependencies and commit a Rust changelog fragment.
  [GitHub Pages workflow](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages) ·
  [Hive Mind CI/CD practices](https://github.com/link-assistant/hive-mind/blob/main/docs/CI-CD-BEST-PRACTICES.md) ·
  [npm trusted publishing](https://docs.npmjs.com/trusted-publishers)
- **Dataset rights and size.** The BabelNet download page calls for an index
  request and offers an approximately 91 GB index under a noncommercial
  license. Build an importer only against an authorized reference snapshot
  or a permitted schema fixture, including stable sense and synset IDs.
  The [ConceptNet experiment](conceptnet.md) verifies a bounded import of the
  complete 5.7 assertion archive. Its output can feed a larger disk-spill merge.
  The official December 2, 2026 Wikidata dump was 157,553,147,876 compressed
  bytes. The [Wikidata experiment](wikidata.md) streams the published entity
  array into bounded imports. The first 100 entities pass, and the complete
  release still needs storage for the transfer, resulting graph, and provenance.
  [BabelNet downloads](https://babelnet.org/download) ·
  [Wikidata entity dumps](https://dumps.wikimedia.org/wikidatawiki/entities/) ·
  [Previous import and merge investigation](../issue-11/popular-ontologies.md#where-it-stopped)
- **Language evidence.** The NSM catalogue and the first case study identify
  published charts and languages with incomplete sources. A full table
  needs lexical and contextual evidence for all 65 concepts, native-script
  spellings, applicable reuse terms and a kernel lexicon agreement check.
  The provisional declarations carry status and language names. The
  region-qualified `id-ID` and `it-IT` tags avoid the existing identifier
  and English pronoun definitions `id` and `it`.
  [NSM archive](https://nsm-approach.net/archives/category/nsm-toolkit/semantic-primes) ·
  [Prior language inventory](../issue-1/research-nsm.md#language-coverage-top20-mostspoken)
- **Formal semantics.** Preserve the distinct finite constructors and their
  existing replay witnesses. For a stronger claim, pin each source theory
  and its reference checker, define an encoding and export, then check
  translation and consistency against both positive and negative witnesses.
  Use OWL profile conformance, Metamath certificates and Lean universe
  checking for distinct profiles. Complete external adoption also requires
  results in those repositories.
  [OWL profiles](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/) ·
  [Metamath set.mm](https://us.metamath.org/mpeuni/mmset.html) ·
  [Lean universes](https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/) ·
  [Scoped theory verification](../issue-17/verification.md)
- **Meaning comparison.** Import the [PR #22](https://github.com/link-foundation/meta-ontology/pull/22)
  example and its research after validating its finite rule profile. It
  checks mutually provable membership and reports directional information
  and differences. This follows the issue's allowance for an example and
  keeps the answer scoped to an explicit ontology. Its comparison with
  RDF entailment, OWL class equivalence, WordNet relations and contextual
  similarity is in [the issue #19 case study](../issue-19/).
