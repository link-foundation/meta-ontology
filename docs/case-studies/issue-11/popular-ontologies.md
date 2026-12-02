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
theory uses: one statement, one link. What a document says about a name
*describes* that name and does not define it: the name would exist without
the statement, and a second statement about it is no redefinition. So a
statement becomes the anonymous link from its subject to the pair of
property and value, and it is written indented under the subject:

| publisher's statement | link | written under its subject |
|-----------------------|------|---------------------------|
| RDF triple `schema:Person rdfs:subClassOf schema:Thing` | `(schema.Person (rdfs.subClassOf schema.Thing))` | `rdfs.subClassOf schema.Thing` |
| literal `"Person"@en` | the pair `(@en Person)` | |
| SUO-KIF `(subclass Human Hominid)` | `(sumo.Human (sumo.subclass sumo.Hominid))` | `sumo.subclass sumo.Hominid` |
| Wikidata claim `Q42 P31 Q5` | `(wd.Q42 (wdt.P31 wd.Q5))` | `wdt.P31 wd.Q5` |
| ConceptNet edge `/r/IsA /c/en/human /c/en/primate` | `(cn.c/en/human (cn.r/IsA cn.c/en/primate))` | `cn.r/IsA cn.c/en/primate` |
| FrameNet frame `Abandonment` inheriting from `Intentionally_affect` | `(framenet.frame/Abandonment (framenet.Inheritance framenet.frame/Intentionally_affect))` | `framenet.Inheritance framenet.frame/Intentionally_affect` |

The Wikidata fixture, as `kernel import` writes it:

```lino
wd.Q42
  rdf.type wikibase.Item
  rdfs.label (@en 'Douglas Adams')
  wdt.P31 wd.Q5
```

The first form of the importers wrote a statement as a definition of its
subject, `wd.Q42: wdt.P31 wd.Q5`, so that a subject with two statements was
defined twice. Why that was wrong, and the forms in between, are in
[`lessons.md`](lessons.md).

Nine ontology formats are read: N-Triples, N-Quads, Turtle, RDF/XML,
JSON-LD, SUO-KIF, Wikidata entity JSON, ConceptNet assertion tables and
FrameNet frame XML; plain text is read too, as tokens between positions
(`meta-ontology kernel formats`). Any network, an imported one included, is
written back as N-Triples, N-Quads, Turtle or JSON-LD by
`meta-ontology kernel export`, so an import followed by an export converts
one format into another. Three properties make the result mergeable:

- **One name per IRI.** An IRI becomes `prefix.local`, with the same prefix
  for the same namespace whichever document mentions it. Two ontologies that
  both say `rdfs:subClassOf` meet on the name `rdfs.subClassOf` without any
  mapping step. The prefixes a document declares for itself are not trusted
  for this unless asked (`--declared-prefixes`), and a request in which one
  prefix would stand for two namespaces is refused. The table of well-known
  prefixes is itself a network (`networks/prefixes/well-known.lino`) and is
  replaced with `--prefix-table`.
- **Nothing is fetched and nothing is dropped silently.** A remote
  `@context` or an external XML entity is reported, not followed. Every
  import says how many statements it read, how many links it wrote and what
  it left out (Wikidata qualifiers and references, ConceptNet weights).
- **The output is ordinary `.lino`.** It defines no name twice (see
  [`notation.md`](notation.md)), reads back to the same links, and a second
  import of the same file gives the same bytes.

Every command that takes a network takes a foreign file, so there is no
separate conversion step:

```sh
meta-ontology kernel merge schema.ttl sumo=Merge.kif wd=Q42.json
meta-ontology kernel prove 'wd.Q42 (rdf.type sumo.Entity)' --network \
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

Merge keeps what each source said. Every link of the merged network is
described by `provenance source`, once per source that stated it, indented
under the link it is said of; a link two sources state is one link with two
provenance lines (`merged-ontologies-keep-where-every-link-came-from`):

```lino
schema.Person
  rdfs.subClassOf schema.Thing
    provenance schema
```

Conflicts are found by a policy that is data and are isolated per context
(`architecture.md` §9).

## The ten ontologies of R1

| ontology | what was read | statements | result |
|----------|---------------|-----------:|--------|
| OWL / RDF / RDFS | the three W3C vocabularies (Turtle) | 664 | imported, merged |
| Schema.org | the current release in all five serialisations | 17,515 | imported, merged; four serialisations give one named hash |
| SUMO | `Merge.kif` and `Mid-level-ontology.kif` | 15,660 | imported, merged |
| DBpedia | the ontology snapshot (N-Triples) | 34,680 | imported, merged |
| Wikidata | six entities: `Q42`, `Q5`, `Q35120`, `Q146`, `P31`, `P279` | 5,119 | imported, merged; a sample, see below |
| ConceptNet | the head of the 5.7 assertion table (47 MB of text) | 126,732 | imported, merged; a slice, see below |
| FrameNet | release 1.7, 1,223 frame documents, none failed | 142,732 | imported, merged |
| WordNet | English WordNet 2023 (Turtle, 170 MB) and the W3C WordNet schema | 2,892,502 | imported, merged; the dump on disk, see below |
| Cyc | OpenCyc (RDF/XML, 252 MB) | 2,453,247 | imported, merged on disk, see below |
| BabelNet | — | — | **not imported**, see below |

Beyond the ten, the same run read SKOS, FOAF, Dublin Core terms, PROV-O,
DCAT, OWL-Time, BFO, DOLCE (DUL), lemon and the Gene Ontology (1,283,913
statements, merged on disk with the rest), to cover upper ontologies and a
large domain ontology.

In all: 7,052,672 statements read into 7,016,953 links. The largest single
import, English WordNet, took 38.3 s and 1.6 GB; OpenCyc took 45.1 s and
1.7 GB; the Gene Ontology 20.9 s and 0.9 GB.

### One vocabulary in five serialisations

Schema.org publishes the same vocabulary as Turtle, N-Triples, N-Quads,
RDF/XML and JSON-LD. The Turtle, N-Triples, N-Quads and JSON-LD files import
to the same links: one named hash, `edeb081ebc60676a…`. The RDF/XML file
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
network. The next section adds the dumps; the proofs after it run over
this network.

| | |
|---|---|
| documents | 1,247 |
| facts in the merged network | 706,624 |
| provenance links | 356,960 |
| conflicts / isolated | 0 / 0 |
| time, peak memory | 24.2 s, 1.1 GB |
| the same merge on disk (`--spill`) | 35.1 s, 0.12 GB; the same lines, grouped bucket by bucket |
| output | 36 MB of `.lino`, 812,039 lines, the same bytes on a second run |
| `kernel lint` of the output | 4.2 s, 52 MB; every name defined once |

No conflict is reported because the policy that ships
(`networks/policies/merge.lino`) names foundational axioms that exclude each
other (regularity against anti-foundation, choice against determinacy), and
none of these ontologies states them. A policy for the ontologies at hand,
for example `functional` properties, is one more `.lino` file; the mechanism
is exercised on small inputs in suite `merge.lino` and in
`foreign_ontologies_merge_into_one_network_with_provenance`.

### Every source in one network

The merge on disk (`kernel merge --spill <dir> --buckets 256`) reads one
input at a time into buckets of links on disk, then merges one bucket at a
time, so it holds one input or one bucket, not all of them. The `whole`
stage of the script adds the three dumps to the merge above on disk, the
smallest first, under the same 2.5 GB limit:

| merge | documents | facts | conflicts / isolated | time, peak memory | output | `kernel lint` of the output |
|-------|----------:|------:|---------------------:|-------------------|--------|-----------------------------|
| everything but the dumps, on disk | 1,247 | 706,624 | 0 / 0 | 35.1 s, 0.12 GB | 36 MB, 812,039 lines | 4.2 s, 52 MB |
| + the Gene Ontology | 1,248 | 3,274,452 | 0 / 0 | 3 min 23 s, 0.78 GB | 141 MB, 3,577,730 lines | 18.1 s, 194 MB |
| + English WordNet | 1,249 | 9,058,540 | 0 / 0 | 9 min 7 s, 1.5 GB | 361 MB, 10,232,138 lines | 44.2 s, 790 MB |
| + OpenCyc: every source | 1,250 | 13,886,351 | 0 / 0 | 14 min 6 s, 1.6 GB | 607 MB, 15,308,570 lines | 65.9 s, 1,024 MB |

So one network of every imported source exists: 13,886,351 facts, no
conflict under the policy that ships, and every name defined once. Its peak
memory is the largest single input with its buckets (OpenCyc imports at
1.7 GB on its own, the merge of everything at 1.6 GB), not the sum of the
inputs. In memory the same merge did not fit: with the Gene Ontology alone
added it stopped at 2.2 GB under a 2.5 GB limit, and allowed 6 GB it was
ended by the system at 2.5 GB, the container being capped at 3.1 GB with no
swap (those attempts are in
[`raw-data/popular-ontologies-report-in-memory.md`](raw-data/popular-ontologies-report-in-memory.md),
the report of the run before). `kernel lint`
reads one statement at a time and holds the text once; what grows with the
output is the set of names it has seen. Before it read that way, the lint
of the 36 MB merge alone took 1,251 MB ([`lessons.md`](lessons.md),
part C; `experiments/lint-memory.sh`).

The merged texts are hashed and removed by the script (each is hundreds of
megabytes); the hashes are in the report.

### Proofs across the merged network

Five goals were asked of the merged network, each needing more than one
ontology:

| goal | verdict | what it shows |
|------|---------|---------------|
| `wd.Q42 (rdf.type sumo.Entity)` | proven | a Wikidata item, DBpedia's class mapping and hierarchy, the aligned top classes |
| `wd.Q42 (rdf.type schema.Person)` | proven | a Wikidata item typed with a Schema.org class through the mapping DBpedia publishes |
| `sumo.Human (rdfs.subClassOf schema.Thing)` | proven | SUMO's `subclass` read as `rdfs:subClassOf`, up to the top class of Schema.org |
| `framenet.frame/Abandonment (rdfs.subClassOf framenet.frame/Intentionally_affect)` | proven | FrameNet inheritance read as `rdfs:subClassOf` |
| `wd.Q42 (rdf.type sumo.Organization)` | unknown (`not-derivable-within-axioms`) | what does not follow is not proven |

The first proof has nine steps, each naming the rule and the links it used;
the trace is in the report. Each proof took 52–72 s and about 1.9 GB, since
it closes the class hierarchies of the whole merged network first (bounds:
5,000,000 derived links, 200 rounds).

### What the numbers were before

The same files were measured three times in the course of the pull request,
and the middle measurement found a defect
([`lessons.md`](lessons.md), part C):

| | triples as definitions | triples as descriptions, terms copied | triples as descriptions, terms shared |
|---|---:|---:|---:|
| English WordNet, import | 25.8 s, 1.2 GB | 39.4 s, 2.1 GB | 36.5 s, 1.6 GB |
| OpenCyc, import | 22.0 s, 1.4 GB | **failed** above 2.2 GB | 40.1 s, 1.7 GB |
| Gene Ontology, import | 9.8 s, 0.7 GB | 16.4 s, 1.1 GB | 16.2 s, 0.9 GB |
| the merge | 18.8 s, 1.15 GB | 34.0 s, 2.1 GB | 28.6 s, 1.1 GB |
| merged text | 65 MB | 36 MB | 36 MB |

A triple read as a description `(x (p o))` is a link identified by its own
structure, so it holds more than a triple read as a definition `(x: p o)`
did: two more pairs for each link. That is the price of saying what a
triple is, and it is why an import still takes more time and memory than it
did at first. The middle column is not that price. There a copy of a term
was a copy of its whole tree, so the structure of every description was held
again in its id, in its source, in its target and in every index; a term
whose parts are shared holds it once. The merged network has ten links and
five provenance links fewer than at first (706,634 and 356,965 then). Four
of each are the four rules of the alignment network, which are one link
each now, a kind and its content, where each was two; the rest follow the
Wikidata entities, which the site serves as they are edited (5,120
statements in an earlier run, 5,119 in the latest). The third
column is the run before the latest; the latest is in the tables above.

## Where it stopped

These are limits of what was run, stated so that nobody reads the table
above as more than it is.

- **BabelNet is not imported.** Its data is available only after
  registration and under a non-commercial licence, so it could not be
  downloaded by an unattended run and its text could not be redistributed.
  BabelNet publishes RDF (lemon), and the lemon vocabulary it uses is among
  the files that were imported; whether a BabelNet dump itself imports
  cleanly is untested.
- **The three largest dumps were merged on disk, not in memory, and no
  proof ran over them.** The merge in memory holds every input and the
  merged network at once; the container the run had is capped at 3.1 GB
  (`memory.max` of its control group is 3,135,365,120 bytes, with no swap),
  and with the Gene Ontology added it did not fit. The merge on disk did
  (the table above). A proof closes the class hierarchies of its network in
  memory, about 1.8 GB for the 706,624 facts of the smaller merge, so the
  proofs ran over that merge; a proof over the network of every source
  would need a closure that is itself held on disk, which is not written.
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
stopping. `run.sh` runs every command under an address-space limit
(`LIMIT_KB`, 2.5 GB when it is not given), so a stage that needs more memory
fails and is reported as failing; the merge with the large dumps has a limit
of its own (`WHOLE_LIMIT_KB`, the same by default) and runs on disk with
`BUCKETS` buckets (256 when it is not given). `run.sh <dir> whole report`
runs only that stage and the report.
Nothing that
is downloaded is committed: each publication keeps its own licence, and the
repository holds only the list of addresses, the scripts and the report.
The fixtures under `tests/fixtures/ontologies` that the automated tests use
are written by hand in the style of each publisher and are excerpts of
nothing.
