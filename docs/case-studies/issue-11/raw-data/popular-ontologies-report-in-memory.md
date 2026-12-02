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
| rdf | rdf.ttl | turtle | 6004 | 127 | 132 | 10 | 6548 | 6654 | 0e7cbe64c810f663 | yes |
| rdfs | rdfs.ttl | turtle | 3790 | 87 | 92 | 13 | 6420 | 4195 | 6fb11f979ff1fb38 | yes |
| owl | owl.ttl | turtle | 24545 | 450 | 456 | 11 | 6528 | 25445 | 739a65b54abb769a | yes |
| skos | skos.rdf | rdfxml | 28966 | 254 | 258 | 15 | 6528 | 16585 | 28804e1d98e1a2a8 | yes |
| foaf | foaf.rdf | rdfxml | 44209 | 635 | 643 | 15 | 6656 | 26801 | 7f9b8184eb1bd67a | yes |
| dcterms | dcterms.ttl | turtle | 47834 | 700 | 709 | 14 | 6548 | 42616 | 83ebe817f201b07a | yes |
| prov | prov.ttl | turtle | 68795 | 1146 | 1151 | 27 | 6912 | 79071 | 0cfbce597734253c | yes |
| dcat | dcat.ttl | turtle | 200345 | 1695 | 1713 | 35 | 7680 | 202091 | 79f9d1f3bb7515bd | yes |
| time | time.ttl | turtle | 101486 | 1297 | 1303 | 24 | 7296 | 113981 | e86f50ea3cf29399 | yes |
| schema | schema.ttl | turtle | 1088235 | 17515 | 17532 | 170 | 17456 | 1229885 | 3ac23aef98461ef6 | yes |
| schema-formats | schema.nt | ntriples | 2321702 | 17515 | 17532 | 176 | 18516 | 1229885 | cbce892646918f79 | yes |
| schema-formats | schema.nq | nquads | 2777092 | 17515 | 17532 | 268 | 19328 | 1229885 | cbce892646918f79 | yes |
| schema-formats | schema.rdf | rdfxml | 1457383 | 17515 | 17532 | 160 | 17548 | 1229619 | 6b8c551dfb99d3cd | yes |
| schema-formats | schema.jsonld | jsonld | 1521575 | 17515 | 17532 | 183 | 25836 | 1229885 | 04c663a0bb7bff23 | yes |
| sumo | Merge.kif | kif | 649082 | 5535 | 5536 | 95 | 14276 | 871536 | eeeb149e93c1a925 | yes |
| sumo | Mid-level-ontology.kif | kif | 1194555 | 10125 | 10122 | 195 | 22228 | 1600037 | 47d8d9fa74cbbd00 | yes |
| dbpedia | dbpedia.nt | ntriples | 4926758 | 34680 | 34697 | 313 | 30120 | 1617914 | c7dd1274924dcd39 | yes |
| wikidata | Q42.json | wikidata | 327430 | 592 | 600 | 27 | 10240 | 28784 | 2f61b3ad07dd45f8 | yes |
| wikidata | Q5.json | wikidata | 233008 | 1194 | 1202 | 18 | 9600 | 48583 | f4faa46d81b99041 | yes |
| wikidata | Q35120.json | wikidata | 98727 | 427 | 432 | 16 | 7808 | 17830 | 45f80320ff8f9b12 | yes |
| wikidata | Q146.json | wikidata | 207848 | 1037 | 1045 | 22 | 9472 | 37667 | cb466f6275482835 | yes |
| wikidata | P31.json | wikidata | 529956 | 1153 | 957 | 30 | 12672 | 53927 | a8349c5ec8bf2235 | yes |
| wikidata | P279.json | wikidata | 192526 | 717 | 687 | 16 | 8704 | 42891 | 853bc4cccda2d6cd | yes |
| conceptnet | conceptnet.csv | conceptnet | 46975205 | 126732 | 126733 | 1247 | 121236 | 5781387 | 520e5d9bc07982ac | yes |
| wordnet-schema | wordnet-schema.rdf | rdfxml | 35332 | 468 | 408 | 12 | 6548 | 28600 | d0692f45b772c42a | yes |
| wordnet | wordnet.ttl | turtle | 170318139 | 2892034 | 2892047 | 36512 | 1556596 | 153475950 | a6fac51e8dba1ec1 | - |
| bfo | bfo.owl | rdfxml | 157931 | 1221 | 1229 | 24 | 7296 | 112609 | 26fd5381eb32be6b | yes |
| dolce | dolce.owl | rdfxml | 261663 | 1914 | 1920 | 31 | 7936 | 208705 | 9584e99350ca1979 | yes |
| lemon | lemon.rdf | rdfxml | 81581 | 986 | 991 | 19 | 6912 | 42575 | 4710aef41dd1581e | yes |
| opencyc | opencyc.owl | rdfxml | 252122090 | 2453247 | 2413913 | 40146 | 1652708 | 190036684 | 662b166ad8f133b4 | - |
| go | go.owl | rdfxml | 118080840 | 1283913 | 1283922 | 16229 | 875276 | 81560027 | 810c74cc809ba4e3 | - |
| framenet | 1223 documents (0 failed) | framenet | 14542462 | 142732 | 146396 | 28924 | - | 13736507 | d35979ef482b3dce | - |

In all: 7052673 statements read into 7016954 links from 32 lines of the table.

## One ontology in five serialisations

Schema.org publishes the same vocabulary as Turtle, N-Triples, N-Quads, RDF/XML and
JSON-LD. Equal named hashes mean that the readers produced the same links.

| file | named_hash | links_not_in_turtle | of_which_rdfs_comment |
|---|---|---|---|
| schema.ttl | edeb081ebc60676a5cd39f7131b597913625a780829a87f2462cf66595909940 | 0 | 0 |
| schema.jsonld | edeb081ebc60676a5cd39f7131b597913625a780829a87f2462cf66595909940 | 0 | 0 |
| schema.nq | edeb081ebc60676a5cd39f7131b597913625a780829a87f2462cf66595909940 | 0 | 0 |
| schema.nt | edeb081ebc60676a5cd39f7131b597913625a780829a87f2462cf66595909940 | 0 | 0 |
| schema.rdf | 160dc7be84f0cc48b6824a5b4f3dab162974b31c152d466e99c4079ddb92600e | 50 | 50 |

## Merge

`kernel merge` over the downloaded files themselves with the alignment network of
this repository: first every source but the three dumps of more than a million links,
then with those dumps added, one more each time (`+go`, `+go+wordnet`,
`+go+wordnet+opencyc`). The second table is about the first merge, the one the
proofs run over.

| merge | limit_kb | exit | documents | facts | conflicts | isolated | ms | peak_kb | lino_bytes | sha256 |
|---|---|---|---|---|---|---|---|---|---|---|
| everything-but-the-large-dumps | 2500000 | 0 | 1247 | 706626 | 0 | 0 | 28559 | 1108908 | 36357317 | b8186a52d7f192c6 |
| everything+go | 2500000 | 134 | 0 | - | - | - | 32372 | 2242268 | 0 | - |
| everything+go | 6000000 | 137 | 0 | - | - | - | 36128 | 2463432 | 0 | - |

| of the merged network | value |
|---|---|
| lines | 812041 |
| sha256 | b8186a52d7f192c6 |
| repeatable | yes |
| provenance_links | 356961 |

## Proofs across the merged ontologies

`kernel prove` over the merged network (bounds: 5000000 derived links, 200 rounds).

| n | goal | expected | verdict | ms | peak_kb | shows |
|---|---|---|---|---|---|---|
| 1 | wd.Q42 (rdf.type sumo.Entity) | proven | proven (derived) | 58700 | 1866928 | Wikidata item, DBpedia class mapping and hierarchy, alignment of the top classes |
| 2 | wd.Q42 (rdf.type schema.Person) | proven | proven (derived) | 61351 | 1866632 | Wikidata item typed with a Schema.org class through the mapping DBpedia publishes |
| 3 | sumo.Human (rdfs.subClassOf schema.Thing) | proven | proven (derived) | 54485 | 1866472 | SUMO `subclass` read as `rdfs:subClassOf`, up to the top class of Schema.org |
| 4 | framenet.frame/Abandonment (rdfs.subClassOf framenet.frame/Intentionally_affect) | proven | proven (derived) | 53712 | 1866584 | FrameNet inheritance between frames read as `rdfs:subClassOf` |
| 5 | wd.Q42 (rdf.type sumo.Organization) | unknown | unknown (not-derivable-within-axioms) | 59378 | 1866604 | what does not follow is not proven: nothing makes a person an organization |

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
