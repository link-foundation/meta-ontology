# Importing and merging the published ontologies: measurements

Written by `experiments/popular-ontologies/run.sh` on 2026-12-02 with
`kernel 1.0.0 api 1 host 0.11.0`, every command under an address-space limit of
2500 MB. Sizes are bytes, times are milliseconds of wall clock, memory is the
peak resident size in kB as the system accounted it to the command when it ended. That
figure has a floor of about 7,000 kB: the process that sets the limit and starts the
command is counted in it, so the smallest runs all show about that much.

## Imports

One line per downloaded file: what `kernel import` read and wrote. `repeatable` says
whether a second reading gave the same text byte for byte (the files of more than
60 MB are read once).

| source | file | format | bytes | statements | links | ms | peak_kb | lino_bytes | lino_sha256 | repeatable |
|---|---|---|---|---|---|---|---|---|---|---|
| rdf | rdf.ttl | turtle | 6004 | 127 | 132 | 15 | 6548 | 7069 | a76124ae1df4da6c | yes |
| rdfs | rdfs.ttl | turtle | 3790 | 87 | 92 | 7 | 6444 | 4481 | 393dd583e6ce3e67 | yes |
| owl | owl.ttl | turtle | 24545 | 450 | 456 | 11 | 6676 | 26925 | eeae8799b08ab81a | yes |
| skos | skos.rdf | rdfxml | 28966 | 254 | 258 | 11 | 6548 | 17341 | e788593c684ff3ce | yes |
| foaf | foaf.rdf | rdfxml | 44209 | 635 | 643 | 13 | 6676 | 28575 | f19c26028c7e3b44 | yes |
| dcterms | dcterms.ttl | turtle | 47834 | 700 | 709 | 12 | 6676 | 44709 | 6f95d3b3e962931a | yes |
| prov | prov.ttl | turtle | 68795 | 1146 | 1151 | 14 | 6528 | 82510 | 5494d981ecff5a31 | yes |
| dcat | dcat.ttl | turtle | 200345 | 1695 | 1713 | 27 | 7552 | 206034 | fe3e4fac98f0d54a | yes |
| time | time.ttl | turtle | 101486 | 1297 | 1303 | 21 | 6784 | 117709 | 9659b3e28c903849 | yes |
| schema | schema.ttl | turtle | 1088235 | 17515 | 17532 | 151 | 14976 | 1285377 | d419b0ad6e8c097b | yes |
| schema-formats | schema.nt | ntriples | 2321702 | 17515 | 17532 | 131 | 15908 | 1285377 | 25f993f452867aa5 | yes |
| schema-formats | schema.nq | nquads | 2777092 | 17515 | 17532 | 192 | 16700 | 1285377 | 25f993f452867aa5 | yes |
| schema-formats | schema.rdf | rdfxml | 1457383 | 17515 | 17532 | 128 | 15244 | 1285111 | 296f7ea8afd34938 | yes |
| schema-formats | schema.jsonld | jsonld | 1521575 | 17515 | 17532 | 180 | 23548 | 1285377 | 92ff935da8a059de | yes |
| sumo | Merge.kif | kif | 649082 | 5535 | 5536 | 97 | 13596 | 895990 | f499ffac293ec4b3 | yes |
| sumo | Mid-level-ontology.kif | kif | 1194555 | 10125 | 10122 | 150 | 21756 | 1645137 | 90904be5242ea228 | yes |
| dbpedia | dbpedia.nt | ntriples | 4926758 | 34680 | 34697 | 289 | 23556 | 1716688 | a7d3cbd420f3c73e | yes |
| wikidata | Q42.json | wikidata | 327430 | 592 | 600 | 30 | 9856 | 29975 | 734b2fa13de75e90 | yes |
| wikidata | Q5.json | wikidata | 233008 | 1194 | 1202 | 19 | 9344 | 50978 | 2a6255c658e108b8 | yes |
| wikidata | Q35120.json | wikidata | 98727 | 427 | 432 | 18 | 7552 | 18683 | 3daed1e55fb7e63d | yes |
| wikidata | Q146.json | wikidata | 207848 | 1037 | 1045 | 24 | 9216 | 39748 | 94d930e777b121a1 | yes |
| wikidata | P31.json | wikidata | 529956 | 1153 | 957 | 31 | 12416 | 55832 | 6b1db89ddb333751 | yes |
| wikidata | P279.json | wikidata | 192526 | 717 | 687 | 22 | 8320 | 44256 | bcc6e50814de461c | yes |
| conceptnet | conceptnet.csv | conceptnet | 46975205 | 126732 | 126733 | 978 | 94652 | 5994413 | f6227c42f83dd67d | yes |
| wordnet-schema | wordnet-schema.rdf | rdfxml | 35332 | 468 | 408 | 12 | 6656 | 30035 | dbf6dc9f0b96be94 | yes |
| wordnet | wordnet.ttl | turtle | 170318139 | 2892034 | 2892047 | 25779 | 1211064 | 161604488 | 72be9a0866f817fb | - |
| bfo | bfo.owl | rdfxml | 157931 | 1221 | 1229 | 38 | 6912 | 116213 | fe7bfdeea119267e | yes |
| dolce | dolce.owl | rdfxml | 261663 | 1914 | 1920 | 27 | 7424 | 214854 | 26e2cd64566edce8 | yes |
| lemon | lemon.rdf | rdfxml | 81581 | 986 | 991 | 16 | 6656 | 45380 | 3d179fb058374d0d | yes |
| opencyc | opencyc.owl | rdfxml | 252122090 | 2453247 | 2413913 | 21968 | 1381028 | 196616593 | e709823597559e98 | - |
| go | go.owl | rdfxml | 118080840 | 1283913 | 1283922 | 9843 | 668088 | 85512821 | e25bfaecfd4b0ef3 | - |
| framenet | 1223 documents (0 failed) | framenet | 14542462 | 142732 | 146396 | 27418 | - | 14209382 | 1683bbf7e43c3d35 | - |

In all: 7052673 statements read into 7016954 links from 32 lines of the table.

## One ontology in five serialisations

Schema.org publishes the same vocabulary as Turtle, N-Triples, N-Quads, RDF/XML and
JSON-LD. Equal named hashes mean that the readers produced the same links.

| file | named_hash | links_not_in_turtle | of_which_rdfs_comment |
|---|---|---|---|
| schema.ttl | 05ff538d0a901e23c3d59c9b8ea38ed3648017aa8c4abe4257d556e4484d9d6c | 0 | 0 |
| schema.jsonld | 05ff538d0a901e23c3d59c9b8ea38ed3648017aa8c4abe4257d556e4484d9d6c | 0 | 0 |
| schema.nq | 05ff538d0a901e23c3d59c9b8ea38ed3648017aa8c4abe4257d556e4484d9d6c | 0 | 0 |
| schema.nt | 05ff538d0a901e23c3d59c9b8ea38ed3648017aa8c4abe4257d556e4484d9d6c | 0 | 0 |
| schema.rdf | 09d4fdb200638623a6f25ef95a149599a4ac9055b3159eb6e518c33aeabfa018 | 50 | 50 |

## Merge

`kernel merge` over the downloaded files themselves, every source but the three
dumps of more than a million links, with the alignment network of this repository.

| merge | exit | documents | facts | conflicts | isolated | ms | peak_kb | lino_bytes |
|---|---|---|---|---|---|---|---|---|
| everything-but-the-large-dumps | 0 | 1247 | 706634 | 0 | 0 | 18812 | 1151820 | 65328245 |
| with-the-gene-ontology | 134 | 0 | - | - | - | 29323 | 2379312 | 0 |

| of the merged network | value |
|---|---|
| lines | 815978 |
| sha256 | ea3b44db73315479 |
| repeatable | yes |
| provenance_links | 356965 |

## Proofs across the merged ontologies

`kernel prove` over the merged network (bounds: 5000000 derived links, 200 rounds).

| n | goal | expected | verdict | ms | peak_kb | shows |
|---|---|---|---|---|---|---|
| 1 | wd.Q42: rdf.type sumo.Entity | proven | proven (derived) | 49286 | 1876920 | Wikidata item, DBpedia class mapping and hierarchy, alignment of the top classes |
| 2 | wd.Q42: rdf.type schema.Person | proven | proven (derived) | 46166 | 1877184 | Wikidata item typed with a Schema.org class through the mapping DBpedia publishes |
| 3 | sumo.Human: rdfs.subClassOf schema.Thing | proven | proven (derived) | 52909 | 1877076 | SUMO `subclass` read as `rdfs:subClassOf`, up to the top class of Schema.org |
| 4 | framenet.frame/Abandonment: rdfs.subClassOf framenet.frame/Intentionally_affect | proven | proven (derived) | 49321 | 1876928 | FrameNet inheritance between frames read as `rdfs:subClassOf` |
| 5 | wd.Q42: rdf.type sumo.Organization | unknown | unknown (not-derivable-within-axioms) | 44356 | 1877436 | what does not follow is not proven: nothing makes a person an organization |

The first proof, as the kernel prints it:

```text
proven (derived)
  wd.Q42: rdf.type wd.Q5 by alignments.sub-property from (wdt.P31: rdfs.subPropertyOf rdf.type) (wd.Q42: wdt.P31 wd.Q5)
  wd.Q5: rdfs.subClassOf dbo.Person by alignments.equivalent-class from (dbo.Person: owl.equivalentClass wd.Q5)
  wd.Q5: rdfs.subClassOf dbo.Animal by alignments.sub-class from (wd.Q5: rdfs.subClassOf dbo.Person) (dbo.Person: rdfs.subClassOf dbo.Animal)
  wd.Q42: rdf.type dbo.Animal by alignments.instance from (wd.Q42: rdf.type wd.Q5) (wd.Q5: rdfs.subClassOf dbo.Animal)
  dbo.Animal: rdfs.subClassOf dbo.Species by alignments.sub-class from (dbo.Animal: rdfs.subClassOf dbo.Eukaryote) (dbo.Eukaryote: rdfs.subClassOf dbo.Species)
  owl.Thing: rdfs.subClassOf sumo.Entity by alignments.equivalent-class from (owl.Thing: owl.equivalentClass sumo.Entity)
  dbo.Species: rdfs.subClassOf sumo.Entity by alignments.sub-class from (dbo.Species: rdfs.subClassOf owl.Thing) (owl.Thing: rdfs.subClassOf sumo.Entity)
  dbo.Animal: rdfs.subClassOf sumo.Entity by alignments.sub-class from (dbo.Animal: rdfs.subClassOf dbo.Species) (dbo.Species: rdfs.subClassOf sumo.Entity)
  wd.Q42: rdf.type sumo.Entity by alignments.instance from (wd.Q42: rdf.type dbo.Animal) (dbo.Animal: rdfs.subClassOf sumo.Entity)
```
