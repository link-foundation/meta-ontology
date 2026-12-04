use super::super::{import, Format, Imported};
use super::*;

const DOUGLAS: &str = r#"{"entities": {
"Q42": {
  "type": "item", "id": "Q42",
  "labels": {"en": {"language": "en", "value": "Douglas Adams"},
             "ru": {"language": "ru", "value": "Дуглас Адамс"}},
  "descriptions": {"en": {"language": "en", "value": "English writer and humorist"}},
  "aliases": {"en": [{"language": "en", "value": "Douglas Noel Adams"},
                     {"language": "en", "value": "DNA"}]},
  "claims": {
    "P31": [{"mainsnak": {"snaktype": "value", "property": "P31", "datatype": "wikibase-item",
              "datavalue": {"type": "wikibase-entityid",
                            "value": {"entity-type": "item", "numeric-id": 5, "id": "Q5"}}},
             "type": "statement", "rank": "normal",
             "references": [{"snaks": {}}]}],
    "P569": [{"mainsnak": {"snaktype": "value", "datatype": "time",
               "datavalue": {"type": "time", "value": {"time": "+1952-03-11T00:00:00Z", "precision": 11}}},
              "rank": "normal"}],
    "P106": [{"mainsnak": {"snaktype": "value", "datatype": "wikibase-item",
               "datavalue": {"type": "wikibase-entityid", "value": {"entity-type": "item", "numeric-id": 36180}}},
              "rank": "preferred", "qualifiers": {"P580": []}},
             {"mainsnak": {"snaktype": "value", "datatype": "wikibase-item",
               "datavalue": {"type": "wikibase-entityid", "value": {"id": "Q28389"}}},
              "rank": "normal", "qualifiers": {"P580": [{}]}},
             {"mainsnak": {"snaktype": "value", "datatype": "wikibase-item",
               "datavalue": {"type": "wikibase-entityid", "value": {"id": "Q1"}}},
              "rank": "deprecated"}],
    "P2048": [{"mainsnak": {"snaktype": "value", "datatype": "quantity",
                "datavalue": {"type": "quantity",
                  "value": {"amount": "+1.96", "unit": "http://www.wikidata.org/entity/Q11573"}}},
               "rank": "normal"}],
    "P856": [{"mainsnak": {"snaktype": "value", "datatype": "url",
               "datavalue": {"type": "string", "value": "https://douglasadams.com/"}}}],
    "P214": [{"mainsnak": {"snaktype": "value", "datatype": "external-id",
               "datavalue": {"type": "string", "value": "113230702"}}}],
    "P18": [{"mainsnak": {"snaktype": "value", "datatype": "commonsMedia",
              "datavalue": {"type": "string", "value": "Douglas adams portrait.jpg"}}}],
    "P1477": [{"mainsnak": {"snaktype": "value", "datatype": "monolingualtext",
                "datavalue": {"type": "monolingualtext", "value": {"text": "Douglas Noël Adams", "language": "en"}}}}],
    "P625": [{"mainsnak": {"snaktype": "value", "datatype": "globe-coordinate",
               "datavalue": {"type": "globecoordinate", "value": {"latitude": 52.2, "longitude": 0.12}}}}],
    "P570": [{"mainsnak": {"snaktype": "value", "datatype": "time",
               "datavalue": {"type": "time", "value": {"time": "+2001-00-00T00:00:00Z"}}}}],
    "P40": [{"mainsnak": {"snaktype": "somevalue", "datatype": "wikibase-item"}}],
    "P999": [{"mainsnak": {"snaktype": "value", "datatype": "math",
               "datavalue": {"type": "unheard-of", "value": {}}}}]
  },
  "sitelinks": {"enwiki": {"site": "enwiki", "title": "Douglas Adams"}}
},
"P31": {
  "type": "property", "id": "P31", "datatype": "wikibase-item",
  "labels": {"en": {"language": "en", "value": "instance of"}}
},
"Q0": {"id": "Q0", "missing": ""}
}}"#;

fn read(text: &str, languages: &[&str]) -> Imported {
    let mut options = Options::named("wd");
    options.languages = languages.iter().map(|&l| l.to_owned()).collect();
    import(Format::Wikidata, text, &options).unwrap()
}

fn links(imported: &Imported) -> Vec<String> {
    imported
        .links
        .iter()
        .map(|(_, d)| d.to_string())
        .filter(|l| !l.contains(": namespace "))
        .collect()
}

#[test]
fn an_entity_is_read_like_its_truthy_rdf() {
    let imported = read(DOUGLAS, &["en"]);
    assert_eq!(
            links(&imported),
            [
                "(wd.P31 (rdf.type wikibase.Property))",
                "(wd.P31 (wikibase.propertyType wikibase.WikibaseItem))",
                "(wd.P31 (wikibase.directClaim wdt.P31))",
                "(wd.P31 (rdfs.label (@en 'instance of')))",
                "(wd.Q42 (rdf.type wikibase.Item))",
                "(wd.Q42 (rdfs.label (@en 'Douglas Adams')))",
                "(wd.Q42 (schema.description (@en 'English writer and humorist')))",
                "(wd.Q42 (skos.altLabel (@en 'Douglas Noel Adams')))",
                "(wd.Q42 (skos.altLabel (@en DNA)))",
                // Only the preferred occupation, never the deprecated one.
                "(wd.Q42 (wdt.P106 wd.Q36180))",
                "(wd.Q42 (wdt.P1477 (@en 'Douglas Noël Adams')))",
                "(wd.Q42 (wdt.P18 'http://commons.wikimedia.org/wiki/Special:FilePath/Douglas_adams_portrait.jpg'))",
                "(wd.Q42 (wdt.P2048 (xsd.decimal 1.96)))",
                "(wd.Q42 (wdt.P214 (xsd.string 113230702)))",
                "(wd.Q42 (wdt.P31 wd.Q5))",
                "(wd.Q42 (wdt.P569 (xsd.dateTime '1952-03-11T00:00:00Z')))",
                "(wd.Q42 (wdt.P570 (xsd.dateTime '2001-01-01T00:00:00Z')))",
                "(wd.Q42 (wdt.P625 (geo.wktLiteral 'Point(0.12 52.2)')))",
                "(wd.Q42 (wdt.P856 'https://douglasadams.com/'))",
            ]
        );
    assert_eq!(
            imported.notes,
            [
                "entities the server does not have, which were skipped: 1",
                "entities whose sitelinks were not read: 1",
                "labels, descriptions and aliases in languages that were not asked for: 1",
                "statements of an unknown value or of no value, which were skipped: 1",
                "statements that are not the best of their property (deprecated, or normal beside a preferred one): 2",
                "statements whose qualifiers were not read: 1",
                "statements whose references were not read: 1",
                "units of quantities, which were dropped: 1",
                "values of a type that is not read, which were skipped: 1",
            ]
        );
}

#[test]
fn every_language_is_kept_unless_some_are_asked_for() {
    let all = links(&read(DOUGLAS, &[]));
    assert!(
        all.contains(&"(wd.Q42 (rdfs.label (@ru 'Дуглас Адамс')))".to_owned()),
        "{all:?}"
    );
    let english = links(&read(DOUGLAS, &["en"]));
    assert!(!english.iter().any(|l| l.contains("@ru")));
}

#[test]
fn single_entities_arrays_and_dump_lines_are_read() {
    let entity = r#"{"type":"item","id":"Q5","labels":{"en":{"language":"en","value":"human"}}}"#;
    let expected = [
        "(wd.Q5 (rdf.type wikibase.Item))",
        "(wd.Q5 (rdfs.label (@en human)))",
    ];
    assert_eq!(links(&read(entity, &[])), expected);
    assert_eq!(links(&read(&format!("[{entity}]"), &[])), expected);
    assert_eq!(
        links(&read(&format!("[\n{entity},\n{entity}\n]\n"), &[])),
        expected
    );
    assert_eq!(
        links(&read(&format!("{entity}\n{entity}\n"), &[])),
        expected
    );
}

#[test]
fn the_two_json_formats_are_told_apart() {
    assert!(looks_like(DOUGLAS));
    assert!(looks_like(r#"{"type":"item","id":"Q5","labels":{}}"#));
    assert!(!looks_like(
        r#"{"@context": {"labels": "http://example.org/labels"}}"#
    ));
    assert!(!looks_like(r#"[{"@id": "http://example.org/a"}]"#));
    assert!(!looks_like("é".repeat(5000).as_str()));
}

#[test]
fn what_is_not_json_is_an_error() {
    let error = |text: &str| {
        import(Format::Wikidata, text, &Options::named("wd"))
            .unwrap_err()
            .to_string()
    };
    assert!(
        error("{").starts_with("line 1: not JSON: "),
        "{}",
        error("{")
    );
    assert!(error("").starts_with("line 1: not JSON: "), "{}", error(""));
    assert!(
        error("{\"id\":\"Q1\"}\n{oops\n").starts_with("line 2: not JSON: "),
        "{}",
        error("{\"id\":\"Q1\"}\n{oops\n")
    );
    assert_eq!(
        error("3"),
        "Wikidata JSON is an entity object, an `entities` object or an array of entities"
    );
    assert_eq!(upper_camel("wikibase-item"), "WikibaseItem");
    assert_eq!(upper_camel("commonsMedia"), "CommonsMedia");
    assert_eq!(upper_camel("globe-coordinate"), "GlobeCoordinate");
}
