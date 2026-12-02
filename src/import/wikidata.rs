//! Wikidata entity JSON: what `Special:EntityData/Q42.json`, the
//! `wbgetentities` API and the JSON dumps return.
//!
//! An entity is read the way Wikidata's own "truthy" RDF export writes it,
//! so that an entity read from JSON and one read from that RDF meet on the
//! same links:
//!
//! | JSON | link |
//! |---|---|
//! | item `Q42` | `(wd.Q42 (rdf.type wikibase.Item))` |
//! | label `en: Douglas Adams` | `(wd.Q42 (rdfs.label (@en 'Douglas Adams')))` |
//! | description | `(wd.Q42 (schema.description (@en ...)))` |
//! | alias | `(wd.Q42 (skos.altLabel (@en ...)))` |
//! | claim `P31: Q5` | `(wd.Q42 (wdt.P31 wd.Q5))` |
//! | property `P31` | `(wd.P31 (wikibase.directClaim wdt.P31))` and its `wikibase.propertyType` |
//!
//! Only the best statements of a property are read (the preferred ones if
//! there are any, the normal ones otherwise, never a deprecated one), which
//! is what "truthy" means. Qualifiers, references, sitelinks, the units and
//! precisions of values and statements without a value are not read; how
//! many of each were left out is reported.

use serde_json::{Map, Value};

use super::names::{Node, Sink, RDF, RDFS, XSD};
use super::{ImportError, Options};

const ENTITY: &str = "http://www.wikidata.org/entity/";
const DIRECT: &str = "http://www.wikidata.org/prop/direct/";
const WIKIBASE: &str = "http://wikiba.se/ontology#";
const DESCRIPTION: &str = "https://schema.org/description";
const ALT_LABEL: &str = "http://www.w3.org/2004/02/skos/core#altLabel";
const WKT: &str = "http://www.opengis.net/ont/geosparql#wktLiteral";
const COMMONS: &str = "http://commons.wikimedia.org/wiki/Special:FilePath/";

/// True when a JSON text is Wikidata entity JSON rather than JSON-LD.
#[must_use]
pub fn looks_like(text: &str) -> bool {
    let mut end = text.len().min(4096);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let head = &text[..end];
    if ["\"@context\"", "\"@graph\"", "\"@id\""]
        .iter()
        .any(|mark| head.contains(mark))
    {
        return false;
    }
    ["\"entities\"", "\"claims\"", "\"labels\"", "\"snaktype\""]
        .iter()
        .any(|mark| head.contains(mark))
}

/// `wikibase-item` is `WikibaseItem`, `commonsMedia` is `CommonsMedia`.
fn upper_camel(name: &str) -> String {
    name.split('-')
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect()
}

/// The members of an object in the order of their keys.
fn sorted(map: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut members: Vec<_> = map.iter().collect();
    members.sort_by(|a, b| a.0.cmp(b.0));
    members
}

/// A value as a list: an array is its items, anything else is one item.
fn items(value: &Value) -> &[Value] {
    match value {
        Value::Array(items) => items,
        other => std::slice::from_ref(other),
    }
}

/// A number that may be written as a JSON number or as a string.
fn decimal(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.strip_prefix('+').unwrap_or(text).to_owned()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

struct Reader<'a> {
    sink: &'a mut Sink,
    languages: &'a [String],
}

impl Reader<'_> {
    fn keeps(&self, language: &str) -> bool {
        self.languages.is_empty() || self.languages.iter().any(|kept| kept == language)
    }

    /// Labels, descriptions or aliases: `{"en": {"language", "value"}}`,
    /// with an array of such objects per language for aliases.
    fn texts(&mut self, subject: &Node, predicate: &str, texts: Option<&Value>) {
        let Some(Value::Object(by_language)) = texts else {
            return;
        };
        for (language, entries) in sorted(by_language) {
            if !self.keeps(language) {
                self.sink
                    .count("labels, descriptions and aliases in languages that were not asked for");
                continue;
            }
            for entry in items(entries) {
                if let Some(text) = entry.get("value").and_then(Value::as_str) {
                    let object = Node::tagged(text, language.as_str());
                    self.sink.triple(subject, predicate, &object, None);
                }
            }
        }
    }

    /// The node of a `datavalue`; `None` (and counted) when its type is
    /// not one that is read.
    fn value(&mut self, datatype: &str, datavalue: &Value) -> Option<Node> {
        let kind = datavalue.get("type").and_then(Value::as_str).unwrap_or("");
        let value = datavalue.get("value")?;
        let node = match kind {
            "wikibase-entityid" => {
                let id = value.get("id").and_then(Value::as_str).map(str::to_owned);
                let id = id.or_else(|| {
                    let n = value.get("numeric-id")?.as_u64()?;
                    let letter = match value.get("entity-type")?.as_str()? {
                        "item" => 'Q',
                        "property" => 'P',
                        _ => return None,
                    };
                    Some(format!("{letter}{n}"))
                });
                id.map(|id| Node::iri(format!("{ENTITY}{id}")))
            }
            "string" => value.as_str().map(|text| match datatype {
                "url" => Node::iri(text),
                "commonsMedia" => Node::iri(format!("{COMMONS}{}", text.replace(' ', "_"))),
                _ => Node::string(text),
            }),
            "monolingualtext" => {
                let text = value.get("text").and_then(Value::as_str);
                let language = value.get("language").and_then(Value::as_str);
                text.zip(language)
                    .map(|(text, language)| Node::tagged(text, language))
            }
            "time" => value.get("time").and_then(Value::as_str).map(|time| {
                // `+1952-00-00T00:00:00Z` is the year 1952: the RDF export
                // writes the first day of what the precision covers.
                let time = time.strip_prefix('+').unwrap_or(time);
                let time = time.replace("-00-00T", "-01-01T").replace("-00T", "-01T");
                Node::typed(time, format!("{XSD}dateTime"))
            }),
            "quantity" => {
                if value
                    .get("unit")
                    .and_then(Value::as_str)
                    .is_some_and(|unit| unit != "1")
                {
                    self.sink.count("units of quantities, which were dropped");
                }
                value
                    .get("amount")
                    .and_then(decimal)
                    .map(|amount| Node::typed(amount, format!("{XSD}decimal")))
            }
            "globecoordinate" => {
                let latitude = value.get("latitude").and_then(decimal);
                let longitude = value.get("longitude").and_then(decimal);
                latitude
                    .zip(longitude)
                    .map(|(lat, lon)| Node::typed(format!("Point({lon} {lat})"), WKT))
            }
            _ => None,
        };
        if node.is_none() {
            self.sink
                .count("values of a type that is not read, which were skipped");
        }
        node
    }

    fn claims(&mut self, subject: &Node, claims: &Map<String, Value>) {
        for (property, statements) in sorted(claims) {
            let statements = items(statements);
            let rank = |statement: &Value| {
                statement
                    .get("rank")
                    .and_then(Value::as_str)
                    .unwrap_or("normal")
                    .to_owned()
            };
            let best = if statements.iter().any(|s| rank(s) == "preferred") {
                "preferred"
            } else {
                "normal"
            };
            for statement in statements {
                if rank(statement) != best {
                    self.sink
                        .count("statements that are not the best of their property (deprecated, or normal beside a preferred one)");
                    continue;
                }
                if statement
                    .get("qualifiers")
                    .and_then(Value::as_object)
                    .is_some_and(|q| !q.is_empty())
                {
                    self.sink.count("statements whose qualifiers were not read");
                }
                if statement
                    .get("references")
                    .and_then(Value::as_array)
                    .is_some_and(|r| !r.is_empty())
                {
                    self.sink.count("statements whose references were not read");
                }
                let Some(snak) = statement.get("mainsnak") else {
                    continue;
                };
                if snak.get("snaktype").and_then(Value::as_str) != Some("value") {
                    self.sink
                        .count("statements of an unknown value or of no value, which were skipped");
                    continue;
                }
                let datatype = snak.get("datatype").and_then(Value::as_str).unwrap_or("");
                let Some(object) = snak
                    .get("datavalue")
                    .and_then(|datavalue| self.value(datatype, datavalue))
                else {
                    continue;
                };
                self.sink
                    .triple(subject, &format!("{DIRECT}{property}"), &object, None);
            }
        }
    }

    fn entity(&mut self, entity: &Map<String, Value>) {
        let Some(id) = entity.get("id").and_then(Value::as_str) else {
            self.sink
                .count("entities without an id, which were skipped");
            return;
        };
        if entity.contains_key("missing") {
            self.sink
                .count("entities the server does not have, which were skipped");
            return;
        }
        let subject = Node::iri(format!("{ENTITY}{id}"));
        let kind = entity.get("type").and_then(Value::as_str).unwrap_or("item");
        let class = Node::iri(format!("{WIKIBASE}{}", upper_camel(kind)));
        self.sink
            .triple(&subject, &format!("{RDF}type"), &class, None);
        if kind == "property" {
            if let Some(datatype) = entity.get("datatype").and_then(Value::as_str) {
                let datatype = Node::iri(format!("{WIKIBASE}{}", upper_camel(datatype)));
                self.sink.triple(
                    &subject,
                    &format!("{WIKIBASE}propertyType"),
                    &datatype,
                    None,
                );
            }
            let direct = Node::iri(format!("{DIRECT}{id}"));
            self.sink
                .triple(&subject, &format!("{WIKIBASE}directClaim"), &direct, None);
        }
        self.texts(&subject, &format!("{RDFS}label"), entity.get("labels"));
        self.texts(&subject, DESCRIPTION, entity.get("descriptions"));
        self.texts(&subject, ALT_LABEL, entity.get("aliases"));
        if let Some(Value::Object(claims)) = entity.get("claims") {
            self.claims(&subject, claims);
        }
        if entity
            .get("sitelinks")
            .and_then(Value::as_object)
            .is_some_and(|links| !links.is_empty())
        {
            self.sink.count("entities whose sitelinks were not read");
        }
        for part in ["lemmas", "forms", "senses"] {
            if entity.contains_key(part) {
                self.sink
                    .count("lexeme parts (lemmas, forms, senses) that were not read");
            }
        }
    }

    /// A parsed JSON value: an API response, one entity, or an array.
    fn document(&mut self, value: &Value) -> Result<(), ImportError> {
        match value {
            Value::Array(entities) => {
                for entity in entities {
                    self.document(entity)?;
                }
            }
            Value::Object(object) => match object.get("entities") {
                Some(Value::Object(entities)) => {
                    for (_, entity) in sorted(entities) {
                        if let Value::Object(entity) = entity {
                            self.entity(entity);
                        }
                    }
                }
                _ => self.entity(object),
            },
            _ => return Err(ImportError::at(
                0,
                "Wikidata JSON is an entity object, an `entities` object or an array of entities",
            )),
        }
        Ok(())
    }
}

/// Read Wikidata entity JSON into `sink`.
pub fn read(text: &str, options: &Options, sink: &mut Sink) -> Result<(), ImportError> {
    let mut reader = Reader {
        sink,
        languages: &options.languages,
    };
    let whole = match serde_json::from_str::<Value>(text) {
        Ok(value) => return reader.document(&value),
        Err(error) => error,
    };
    // A dump may also be one entity per line.
    let mut read_any = false;
    for (at, line) in text.lines().enumerate() {
        let line = line.trim().trim_end_matches(',');
        if line.is_empty() || line == "[" || line == "]" {
            continue;
        }
        let value: Value = serde_json::from_str(line).map_err(|e| {
            if read_any {
                ImportError::at(at + 1, format!("not JSON: {e}"))
            } else {
                ImportError::at(whole.line(), format!("not JSON: {whole}"))
            }
        })?;
        reader.document(&value)?;
        read_any = true;
    }
    if read_any {
        Ok(())
    } else {
        Err(ImportError::at(whole.line(), format!("not JSON: {whole}")))
    }
}

#[cfg(test)]
mod tests {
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
        let entity =
            r#"{"type":"item","id":"Q5","labels":{"en":{"language":"en","value":"human"}}}"#;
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
}
