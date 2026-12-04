# Ontology fixtures

Small documents in the formats the popular ontologies are published in. The
importers (`src/import`) are tested on them, in Rust
(`rust/tests/integration/import.rs`) and through the WASM build
(`js/tests/kernel.test.mjs`, `js/tests/parity.mjs`).

They are written by hand for these tests. Each one restates a few well-known
facts in the vocabulary and the serialisation of its publisher; none of them is
an excerpt of a published file, so none of them carries a publisher's licence.
The full ontologies are read by `experiments/popular-ontologies`, which
downloads them and commits nothing of them.

| File | Format | In the style of | Says |
| --- | --- | --- | --- |
| `schema.ttl`, `schema.nt`, `schema.nq`, `schema.rdf`, `schema.jsonld` | Turtle, N-Triples, N-Quads, RDF/XML, JSON-LD | Schema.org | `schema:Person` is a subclass of `schema:Thing`; `schema:name` with its label, domain and range |
| `dbpedia.nt` | N-Triples | the DBpedia ontology | `dbo:Person` is equivalent to `wd:Q5` and to `schema:Person`, and lies below `owl:Thing` |
| `sumo.kif` | SUO-KIF | SUMO | `Human` below `Hominid`, `Primate` and `Entity`; a relation with a domain; a documentation string of two lines; one implication |
| `Q42.json` | Wikidata entity JSON | Wikidata | the item `Q42` with labels in two languages, a description, `P31` and a date |
| `conceptnet.csv` | ConceptNet assertions (tab-separated) | ConceptNet 5 | three `IsA` edges |
| `framenet/Abandonment.xml` | FrameNet frame XML | FrameNet 1.7 | a frame with two frame elements, two relations to other frames and one lexical unit |
| `text.txt` | plain text | `networks/grammar/en.lino` | two English sentences, one of them with two parses (who has the telescope); every line parses under `networks/grammar/parser.lino` |

The five `schema.*` files hold the same twelve statements, so they import to
the same links: `kernel hash --mode named` gives one hash for all five.

Together with `networks/alignments` the documents tell one story that no one of
them tells. Wikidata states that `wd.Q42` is an instance of `wd.Q5`; DBpedia
maps `wd.Q5` to its own `dbo.Person`, places that below `owl.Thing`, and maps
it to `schema.Person`; the alignment network joins the top classes of the
ontologies. So:

```sh
F=rust/tests/fixtures/ontologies
meta-ontology kernel prove 'wd.Q42 (rdf.type sumo.Entity)' --network \
  schema=$F/schema.ttl dbpedia=$F/dbpedia.nt sumo=$F/sumo.kif \
  wikidata=$F/Q42.json alignments=networks/alignments
```

answers `proven (derived)` with the steps, and the same question without
`alignments=networks/alignments` answers
`unknown (not-derivable-within-axioms)`.
