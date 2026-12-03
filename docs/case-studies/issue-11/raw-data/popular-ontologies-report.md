# Importing and merging the published ontologies: measurements

Written by `experiments/popular-ontologies/run.sh` on 2026-12-02 with
`kernel 1.0.0 api 1 host 0.11.0`, every command under an address-space limit of
2500 MB (each merge says its own). Sizes are bytes, times are milliseconds of
wall clock, memory is the peak resident size in kB as the system accounted it to the
command when it ended. That figure has a floor of about 7,000 kB: the process that sets
the limit and starts the command is counted in it, so the smallest runs all show about
that much.

## Imports

One line per downloaded file: what `kernel import` read and wrote. `repeatable` says
whether a second reading gave the same text byte for byte (the files of more than
60 MB are read once).

| source | file | format | bytes | statements | links | ms | peak_kb | lino_bytes | lino_sha256 | repeatable |
|---|---|---|---|---|---|---|---|---|---|---|
| rdf | rdf.ttl | turtle | 6004 | 127 | 132 | 8 | 6656 | 6654 | 0e7cbe64c810f663 | yes |
| rdfs | rdfs.ttl | turtle | 3790 | 87 | 92 | 9 | 6784 | 4195 | 6fb11f979ff1fb38 | yes |
| owl | owl.ttl | turtle | 24545 | 450 | 456 | 10 | 7168 | 25445 | 739a65b54abb769a | yes |
| skos | skos.rdf | rdfxml | 28966 | 254 | 258 | 12 | 7040 | 16585 | 28804e1d98e1a2a8 | yes |
| foaf | foaf.rdf | rdfxml | 44209 | 635 | 643 | 12 | 7168 | 26801 | 7f9b8184eb1bd67a | yes |
| dcterms | dcterms.ttl | turtle | 47834 | 700 | 709 | 16 | 6784 | 42616 | 83ebe817f201b07a | yes |
| prov | prov.ttl | turtle | 68795 | 1146 | 1151 | 18 | 7296 | 79071 | 0cfbce597734253c | yes |
| dcat | dcat.ttl | turtle | 200345 | 1695 | 1713 | 29 | 8448 | 202091 | 79f9d1f3bb7515bd | yes |
| time | time.ttl | turtle | 101486 | 1297 | 1303 | 19 | 7424 | 113981 | e86f50ea3cf29399 | yes |
| schema | schema.ttl | turtle | 1088235 | 17515 | 17532 | 179 | 17500 | 1229885 | 3ac23aef98461ef6 | yes |
| schema-formats | schema.nt | ntriples | 2321702 | 17515 | 17532 | 176 | 18760 | 1229885 | cbce892646918f79 | yes |
| schema-formats | schema.nq | nquads | 2777092 | 17515 | 17532 | 275 | 19916 | 1229885 | cbce892646918f79 | yes |
| schema-formats | schema.rdf | rdfxml | 1457383 | 17515 | 17532 | 183 | 17928 | 1229619 | 6b8c551dfb99d3cd | yes |
| schema-formats | schema.jsonld | jsonld | 1521575 | 17515 | 17532 | 201 | 26228 | 1229885 | 04c663a0bb7bff23 | yes |
| sumo | Merge.kif | kif | 649082 | 5535 | 5536 | 106 | 14520 | 871536 | eeeb149e93c1a925 | yes |
| sumo | Mid-level-ontology.kif | kif | 1194555 | 10125 | 10122 | 238 | 22764 | 1600037 | 47d8d9fa74cbbd00 | yes |
| dbpedia | dbpedia.nt | ntriples | 4926758 | 34680 | 34697 | 348 | 28292 | 1617914 | c7dd1274924dcd39 | yes |
| wikidata | Q42.json | wikidata | 327430 | 592 | 600 | 42 | 10752 | 28784 | 2f61b3ad07dd45f8 | yes |
| wikidata | Q5.json | wikidata | 233258 | 1193 | 1201 | 34 | 9856 | 48559 | c0753530b013070d | yes |
| wikidata | Q35120.json | wikidata | 98727 | 427 | 432 | 27 | 7808 | 17830 | 45f80320ff8f9b12 | yes |
| wikidata | Q146.json | wikidata | 207848 | 1037 | 1045 | 22 | 9856 | 37667 | cb466f6275482835 | yes |
| wikidata | P31.json | wikidata | 529956 | 1153 | 957 | 33 | 13184 | 53927 | a8349c5ec8bf2235 | yes |
| wikidata | P279.json | wikidata | 192526 | 717 | 687 | 26 | 9216 | 42891 | 853bc4cccda2d6cd | yes |
| conceptnet | conceptnet.csv | conceptnet | 46975205 | 126732 | 126733 | 1524 | 122400 | 5781387 | 520e5d9bc07982ac | yes |
| wordnet-schema | wordnet-schema.rdf | rdfxml | 35332 | 468 | 408 | 13 | 6784 | 28600 | d0692f45b772c42a | yes |
| wordnet | wordnet.ttl | turtle | 170318139 | 2892034 | 2892047 | 38322 | 1557428 | 153475950 | a6fac51e8dba1ec1 | - |
| bfo | bfo.owl | rdfxml | 157931 | 1221 | 1229 | 26 | 7936 | 112609 | 26fd5381eb32be6b | yes |
| dolce | dolce.owl | rdfxml | 261663 | 1914 | 1920 | 28 | 8320 | 208705 | 9584e99350ca1979 | yes |
| lemon | lemon.rdf | rdfxml | 81581 | 986 | 991 | 51 | 7168 | 42575 | 4710aef41dd1581e | yes |
| opencyc | opencyc.owl | rdfxml | 252122090 | 2453247 | 2413913 | 45071 | 1652496 | 190036684 | 662b166ad8f133b4 | - |
| go | go.owl | rdfxml | 118080840 | 1283913 | 1283922 | 20863 | 875264 | 81560027 | 810c74cc809ba4e3 | - |
| framenet | 1223 documents (0 failed) | framenet | 14542462 | 142732 | 146396 | 38538 | - | 13736507 | d35979ef482b3dce | - |

In all: 7052672 statements read into 7016953 links from 32 lines of the table.

## One ontology in five serialisations

Schema.org publishes the same vocabulary as Turtle, N-Triples, N-Quads, RDF/XML and
JSON-LD. Equal named hashes mean that the readers produced the same links.

| file | named_hash | links_not_in_turtle | of_which_rdfs_comment |
|---|---|---|---|
| schema.ttl | 5a14389b1466e971dca9e0da4d3597777fc592aae30b2cb5fef77254d9cc5821 | 0 | 0 |
| schema.jsonld | 5a14389b1466e971dca9e0da4d3597777fc592aae30b2cb5fef77254d9cc5821 | 0 | 0 |
| schema.nq | 5a14389b1466e971dca9e0da4d3597777fc592aae30b2cb5fef77254d9cc5821 | 0 | 0 |
| schema.nt | 5a14389b1466e971dca9e0da4d3597777fc592aae30b2cb5fef77254d9cc5821 | 0 | 0 |
| schema.rdf | 85c64c992f1e82e494f02ac7de9724b40801d62bec9e00ebe7c7b49bb87c4a2d | 50 | 50 |

## Merge

`kernel merge` over the downloaded files themselves with the alignment network of
this repository: first every source but the three dumps of more than a million links,
in memory and then on disk (`--spill`); then on disk with those dumps added, one more
each time (`+go`, `+go+wordnet`, `+go+wordnet+opencyc`). The second table is about
the first merge, the one the proofs run over: `same_lines_on_disk` says whether the
merge on disk wrote the same lines. The third is about the merges with the dumps: the
lines of the merged text, whether `kernel lint` finds every name defined once, and
the time and peak memory of that lint, which reads one statement at a time.

| merge | limit_kb | exit | documents | facts | conflicts | isolated | ms | peak_kb | lino_bytes | sha256 |
|---|---|---|---|---|---|---|---|---|---|---|
| everything-but-the-large-dumps | 2500000 | 0 | 1247 | 706624 | 0 | 0 | 24195 | 1102212 | 36357266 | 5c34cc78d88c133e |
| everything-but-the-large-dumps-on-disk | 2500000 | 0 | 1247 | 706624 | 0 | 0 | 35050 | 126436 | 36357266 | 1909e9946d0106cc |
| everything+go-on-disk | 2500000 | 0 | 1248 | 3274452 | 0 | 0 | 202980 | 798928 | 141027543 | 1d7b94e7f6b7d797 |
| everything+go+wordnet-on-disk | 2500000 | 0 | 1249 | 9058540 | 0 | 0 | 546859 | 1485916 | 361020960 | ddb3b68bbe191593 |
| everything+go+wordnet+opencyc-on-disk | 2500000 | 0 | 1250 | 13886351 | 0 | 0 | 845544 | 1587716 | 606577880 | 4c0229868ddd92e2 |

| of the merged network | value |
|---|---|
| lines | 812039 |
| sha256 | 5c34cc78d88c133e |
| repeatable | yes |
| provenance_links | 356960 |
| same_lines_on_disk | yes |
| peak_kb_on_disk | 126436 |

| merge | lines | one_definition_per_name | lint_ms | lint_peak_mb |
|---|---|---|---|---|
| everything+go | 3577730 | yes | 18100 | 194 |
| everything+go+wordnet | 10232138 | yes | 44212 | 790 |
| everything+go+wordnet+opencyc | 15308570 | yes | 65900 | 1024 |

## Proofs across the merged ontologies

`kernel prove` over the merged network (bounds: 5000000 derived links, 200 rounds).

| n | goal | expected | verdict | ms | peak_kb | shows |
|---|---|---|---|---|---|---|
| 1 | wd.Q42 (rdf.type sumo.Entity) | proven | proven (derived) | 71586 | 1867024 | Wikidata item, DBpedia class mapping and hierarchy, alignment of the top classes |
| 2 | wd.Q42 (rdf.type schema.Person) | proven | proven (derived) | 52343 | 1867012 | Wikidata item typed with a Schema.org class through the mapping DBpedia publishes |
| 3 | sumo.Human (rdfs.subClassOf schema.Thing) | proven | proven (derived) | 64864 | 1867084 | SUMO `subclass` read as `rdfs:subClassOf`, up to the top class of Schema.org |
| 4 | framenet.frame/Abandonment (rdfs.subClassOf framenet.frame/Intentionally_affect) | proven | proven (derived) | 61177 | 1866740 | FrameNet inheritance between frames read as `rdfs:subClassOf` |
| 5 | wd.Q42 (rdf.type sumo.Organization) | unknown | unknown (not-derivable-within-axioms) | 58707 | 1867004 | what does not follow is not proven: nothing makes a person an organization |

The first proof, as the kernel prints it:

```text
proven (derived)
  (wd.Q42 (rdf.type wd.Q5)) by alignments.sub-property from (wdt.P31 (rdfs.subPropertyOf rdf.type)) (wd.Q42 (wdt.P31 wd.Q5))
  (wd.Q5 (rdfs.subClassOf dbo.Person)) by alignments.equivalent-class from (dbo.Person (owl.equivalentClass wd.Q5))
  (wd.Q5 (rdfs.subClassOf dbo.Animal)) by alignments.sub-class from (wd.Q5 (rdfs.subClassOf dbo.Person)) (dbo.Person (rdfs.subClassOf dbo.Animal))
  (wd.Q42 (rdf.type dbo.Animal)) by alignments.instance from (wd.Q42 (rdf.type wd.Q5)) (wd.Q5 (rdfs.subClassOf dbo.Animal))
  (dbo.Animal (rdfs.subClassOf dbo.Species)) by alignments.sub-class from (dbo.Animal (rdfs.subClassOf dbo.Eukaryote)) (dbo.Eukaryote (rdfs.subClassOf dbo.Species))
  (owl.Thing (rdfs.subClassOf sumo.Entity)) by alignments.equivalent-class from (owl.Thing (owl.equivalentClass sumo.Entity))
  (dbo.Species (rdfs.subClassOf sumo.Entity)) by alignments.sub-class from (dbo.Species (rdfs.subClassOf owl.Thing)) (owl.Thing (rdfs.subClassOf sumo.Entity))
  (dbo.Animal (rdfs.subClassOf sumo.Entity)) by alignments.sub-class from (dbo.Animal (rdfs.subClassOf dbo.Species)) (dbo.Species (rdfs.subClassOf sumo.Entity))
  (wd.Q42 (rdf.type sumo.Entity)) by alignments.instance from (wd.Q42 (rdf.type dbo.Animal)) (dbo.Animal (rdfs.subClassOf sumo.Entity))
```
