# Importing and merging the published ontologies (issue #11)

Issue #11 asks for `merge` operations "that unify external ontologies (OWL,
Schema.org, SUMO, Wikidata, domain schemas) into one associative network",
and the review of pull request #12 asked to "double check we are actually
able to import all other popular ontologies, merge them into a single one".
[`REQUIREMENTS.md`](../../../REQUIREMENTS.md) R1 names ten of them. This note
says what was done for each, what was measured on the files their publishers
serve, and where it stopped.

The design of the importers is in [`architecture.md`](architecture.md) §11.
The numbers below are copied from
[`raw-data/popular-ontologies-report.md`](raw-data/popular-ontologies-report.md),
which `experiments/popular-ontologies/run.sh` writes.

## What "import" means here

The kernel reads Links Notation and nothing else. A foreign format is read
*outside* the kernel, by `src/import`, into the same links a hand-written
theory uses: one statement, one duplet.

| publisher's statement | link |
|-----------------------|------|
| RDF triple `schema:Person rdfs:subClassOf schema:Thing` | `schema.Person: rdfs.subClassOf schema.Thing` |
| literal `"Person"@en` | the pair `(@en Person)` |
| SUO-KIF `(subclass Human Hominid)` | `sumo.Human: sumo.subclass sumo.Hominid` |
| Wikidata claim `Q42 P31 Q5` | `wd.Q42: wdt.P31 wd.Q5` |
| ConceptNet edge `/r/IsA /c/en/cat /c/en/animal` | `cn.c/en/cat: cn.r/IsA cn.c/en/animal` |
| FrameNet frame `Abandonment` inheriting from `Intentionally_affect` | `framenet.frame/Abandonment: framenet.Inheritance framenet.frame/Intentionally_affect` |

Nine formats are read: N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, SUO-KIF,
Wikidata entity JSON, ConceptNet assertion tables and FrameNet frame XML
(`meta-ontology kernel formats`). Three properties make the result mergeable:

- **One name per IRI.** An IRI becomes `prefix.local`, with the same prefix
  for the same namespace whichever document mentions it. Two ontologies that
  both say `rdfs:subClassOf` meet on the name `rdfs.subClassOf` without any
  mapping step. The prefixes a document declares for itself are not trusted
  for this unless asked (`--declared-prefixes`), and a request in which one
  prefix would stand for two namespaces is refused.
- **Nothing is fetched and nothing is dropped silently.** A remote
  `@context` or an external XML entity is reported, not followed. Every
  import says how many statements it read, how many links it wrote and what
  it left out (Wikidata qualifiers and references, ConceptNet weights).
- **The output is ordinary `.lino`.** It is written with one definition per
  name (see [`notation.md`](notation.md)), reads back to the same links, and
  a second import of the same file gives the same bytes.

Every command that takes a network takes a foreign file, so there is no
separate conversion step:

```sh
meta-ontology kernel merge schema.ttl sumo=Merge.kif wd=Q42.json
meta-ontology kernel prove 'wd.Q42: rdf.type sumo.Entity' --network \
  wikidata=Q42.json dbpedia=dbpedia.nt sumo=Merge.kif alignments=networks/alignments
```

## Where the ontologies meet

Imported ontologies share the W3C vocabulary and little else: SUMO says
`subclass`, Wikidata says `P279`, FrameNet says `Inheritance`. What joins
them is data, `networks/alignments/upper.lino`:

- the top classes are one class: `owl.Thing` is equivalent to `schema.Thing`,
  `sumo.Entity`, `wd.Q35120`, `dul.Entity` and `obo.BFO_0000001`;
- the hierarchy relations are subproperties of the RDFS ones:
  `sumo.subclass`, `wdt.P279` and `framenet.Inheritance` of
  `rdfs.subClassOf`; `sumo.instance` and `wdt.P31` of `rdf.type`;
  `sumo.subrelation` and `wdt.P1647` of `rdfs.subPropertyOf`;
- four rules carry the consequences: a statement holds for a superproperty,
  equivalent classes are subclasses of each other, subclass is transitive,
  an instance of a class is an instance of its superclasses.

The alignment is a network like any other: it can be replaced, extended or
left out, and suite `alignments.lino` checks both directions
(`alignments-join-ontologies-that-were-written-apart`,
`without-the-alignments-the-ontologies-stay-apart`). Mappings an ontology
publishes itself (DBpedia's `dbo:Person owl:equivalentClass wd:Q5`) are just
more links and are used by the same rules.

Merge keeps what each source said. Every link of the merged network carries
`provenance: (link) source`, once per source that stated it; a link two
sources state is one link with two provenance records
(`merged-ontologies-keep-where-every-link-came-from`). Conflicts are found by
a policy that is data and are isolated per context
(`architecture.md` §9).

## The ten ontologies of R1

| ontology | what was read | statements | result |
|----------|---------------|-----------:|--------|
| OWL / RDF / RDFS | the three W3C vocabularies (Turtle) | 664 | imported, merged |
| Schema.org | the current release in all five serialisations | 17,515 | imported, merged; four serialisations give one named hash |
| SUMO | `Merge.kif` and `Mid-level-ontology.kif` | 15,660 | imported, merged |
| DBpedia | the ontology snapshot (N-Triples) | 34,680 | imported, merged |
| Wikidata | six entities: `Q42`, `Q5`, `Q35120`, `Q146`, `P31`, `P279` | 5,120 | imported, merged; a sample, see below |
| ConceptNet | the head of the 5.7 assertion table (47 MB of text) | 126,732 | imported, merged; a slice, see below |
| FrameNet | release 1.7, 1,223 frame documents, none failed | 142,732 | imported, merged |
| WordNet | English WordNet 2023 (Turtle, 170 MB) and the W3C WordNet schema | 2,892,502 | imported; the schema merged, the dump not merged with the rest, see below |
| Cyc | OpenCyc (RDF/XML, 252 MB) | 2,453,247 | imported; not merged with the rest, see below |
| BabelNet | — | — | **not imported**, see below |

Beyond the ten, the same run read SKOS, FOAF, Dublin Core terms, PROV-O,
DCAT, OWL-Time, BFO, DOLCE (DUL), lemon and the Gene Ontology (1,283,913
statements), to cover upper ontologies and a large domain ontology.

In all: 7,052,673 statements read into 7,016,954 links. The largest single
import, English WordNet, took 25.8 s and 1.2 GB; OpenCyc took 22 s and
1.4 GB; the Gene Ontology 9.8 s and 0.7 GB.

### One vocabulary in five serialisations

Schema.org publishes the same vocabulary as Turtle, N-Triples, N-Quads,
RDF/XML and JSON-LD. The Turtle, N-Triples, N-Quads and JSON-LD files import
to the same links: one named hash, `05ff538d0a901e23…`. The RDF/XML file
differs in 50 links, all of them `rdfs.comment` texts of several lines. The
ones that were inspected differ in the published files themselves: where the
Turtle file has an empty line between two paragraphs or a space at the end
of a line, the RDF/XML file has none. The hash reports a difference that is
in the data. On the hand-written fixtures, where the five files say the same
thing, the five hashes are equal
(`five_serialisations_of_one_vocabulary_hash_alike`).

### The merge

`kernel merge` over the downloaded files themselves, every source except the
three dumps of more than a million links, together with the alignment
network:

| | |
|---|---|
| documents | 1,247 |
| facts in the merged network | 706,634 |
| provenance links | 356,965 |
| conflicts / isolated | 0 / 0 |
| time, peak memory | 18.8 s, 1.15 GB |
| output | 65 MB of `.lino`, 815,978 lines, the same bytes on a second run |

No conflict is reported because the policy that ships
(`networks/policies/merge.lino`) names foundational axioms that exclude each
other (regularity against anti-foundation, choice against determinacy), and
none of these ontologies states them. A policy for the ontologies at hand,
for example `functional` properties, is one more `.lino` file; the mechanism
is exercised on small inputs in suite `merge.lino` and in
`foreign_ontologies_merge_into_one_network_with_provenance`.

### Proofs across the merged network

Five goals were asked of the merged network, each needing more than one
ontology:

| goal | verdict | what it shows |
|------|---------|---------------|
| `wd.Q42: rdf.type sumo.Entity` | proven | a Wikidata item, DBpedia's class mapping and hierarchy, the aligned top classes |
| `wd.Q42: rdf.type schema.Person` | proven | a Wikidata item typed with a Schema.org class through the mapping DBpedia publishes |
| `sumo.Human: rdfs.subClassOf schema.Thing` | proven | SUMO's `subclass` read as `rdfs:subClassOf`, up to the top class of Schema.org |
| `framenet.frame/Abandonment: rdfs.subClassOf framenet.frame/Intentionally_affect` | proven | FrameNet inheritance read as `rdfs:subClassOf` |
| `wd.Q42: rdf.type sumo.Organization` | unknown (`not-derivable-within-axioms`) | what does not follow is not proven |

The first proof has nine steps, each naming the rule and the links it used;
the trace is in the report. Each proof took 44–53 s and about 1.9 GB, since
it closes the class hierarchies of the whole merged network first (bounds:
5,000,000 derived links, 200 rounds).

## Where it stopped

These are limits of what was run, stated so that nobody reads the table
above as more than it is.

- **BabelNet is not imported.** Its data is available only after
  registration and under a non-commercial licence, so it could not be
  downloaded by an unattended run and its text could not be redistributed.
  BabelNet publishes RDF (lemon), and the lemon vocabulary it uses is among
  the files that were imported; whether a BabelNet dump itself imports
  cleanly is untested.
- **The three largest dumps were imported but not merged with the rest.**
  English WordNet, OpenCyc and the Gene Ontology each import whole. Adding
  the smallest of them (the Gene Ontology) to the merge above ran out of the
  2.5 GB allowed to a command on the machine used, which has about 3 GB in
  all; the run is recorded in the report as a failure (exit 134). The merge
  holds every input and the merged network in memory at once. A streaming
  merge would lift this; it was not written, because nothing in the issue
  needs it and the limit is the machine's, not the format's.
- **ConceptNet is a slice.** The assertion table is one 475 MB compressed
  file; the first megabytes of it were read (126,732 whole assertions).
- **Wikidata is a sample.** Six entities were read through the entity JSON
  the site serves. The reader takes one entity document at a time. The full
  dump is one compressed file of 157 GB (`latest-all.json.gz`, by its
  `Content-Length` on the day of the run) and was not downloaded.
- **OWL semantics beyond the rule set are not applied.** The imported links
  are reasoned over by the alignment rules and, when included, by the OWL 2
  RL rules of `networks/theories/owl2.lino`. Axioms that need a description
  logic reasoner (cardinalities, class expressions built from restrictions)
  are stored as links and are not reasoned with.
- **SUMO's formulas are stored, not executed, by default.** A KIF
  implication becomes an anonymous `kif.=>` link; `--rules` also reads Horn
  implications as kernel rules. Full first-order SUMO axioms are beyond the
  rule language.

## Reproducing

```sh
experiments/popular-ontologies/fetch.sh /tmp/ontologies   # downloads only
experiments/popular-ontologies/run.sh /tmp/ontologies     # import, merge, prove, report
```

`fetch.sh` reads the list of files from `sources.tsv`, puts each source in
its own directory and records what could not be downloaded instead of
stopping. `run.sh` runs every command under an address-space limit, so a
stage that needs more memory fails and is reported as failing. Nothing that
is downloaded is committed: each publication keeps its own licence, and the
repository holds only the list of addresses, the scripts and the report.
The fixtures under `tests/fixtures/ontologies` that the automated tests use
are written by hand in the style of each publisher and are excerpts of
nothing.
