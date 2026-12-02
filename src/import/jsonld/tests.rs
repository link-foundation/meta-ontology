//! Tests of the JSON-LD reader.

use super::super::{import, Format, Imported};
use super::*;

fn read(text: &str) -> Imported {
    let mut options = Options::named("doc");
    options.base = Some("http://example.org/base/".to_owned());
    options.declared_prefixes = true;
    import(Format::JsonLd, text, &options).unwrap()
}

fn links(text: &str) -> Vec<String> {
    read(text)
        .links
        .iter()
        .map(|(context, d)| {
            if &**context == "doc" {
                d.to_string()
            } else {
                format!("{context} | {d}")
            }
        })
        .filter(|l| !l.contains(": namespace "))
        .collect()
}

fn error(text: &str) -> String {
    import(Format::JsonLd, text, &Options::named("doc"))
        .unwrap_err()
        .to_string()
}

#[test]
fn a_schema_org_style_graph() {
    assert_eq!(
        links(
            r#"{
  "@context": {
"rdfs": "http://www.w3.org/2000/01/rdf-schema#",
"schema": "https://schema.org/",
"rdf": "http://www.w3.org/1999/02/22-rdf-syntax-ns#"
  },
  "@graph": [
{
  "@id": "schema:Person",
  "@type": "rdfs:Class",
  "rdfs:comment": "A person (alive, dead, undead, or fictional).",
  "rdfs:label": {"@language": "en", "@value": "Person"},
  "rdfs:subClassOf": {"@id": "schema:Thing"}
},
{
  "@id": "schema:knows",
  "@type": "rdf:Property",
  "schema:domainIncludes": [{"@id": "schema:Person"}],
  "schema:rangeIncludes": {"@id": "schema:Person"}
}
  ]
}"#
        ),
        [
            "(schema.Person (rdf.type rdfs.Class))",
            "(schema.Person (rdfs.comment (xsd.string 'A person (alive, dead, undead, or fictional).')))",
            "(schema.Person (rdfs.label (@en Person)))",
            "(schema.Person (rdfs.subClassOf schema.Thing))",
            "(schema.knows (rdf.type rdf.Property))",
            "(schema.knows (schema.domainIncludes schema.Person))",
            "(schema.knows (schema.rangeIncludes schema.Person))",
        ]
    );
}

#[test]
fn terms_aliases_coercion_and_native_values() {
    assert_eq!(
        links(
            r#"{
  "@context": {
"@vocab": "http://example.org/v#",
"@language": "en",
"id": "@id",
"type": "@type",
"ex": "http://example.org/v#",
"knows": {"@id": "ex:knows", "@type": "@id"},
"kind": {"@id": "ex:kind", "@type": "@vocab"},
"born": {"@id": "ex:born", "@type": "http://www.w3.org/2001/XMLSchema#date"},
"code": {"@id": "ex:code", "@language": null},
"parentOf": {"@reverse": "ex:childOf"},
"hidden": null
  },
  "id": "alice",
  "type": "Person",
  "name": "Alice",
  "code": "A1",
  "born": "1990-01-01",
  "knows": ["bob", "_:someone"],
  "kind": "Human",
  "parentOf": {"id": "carol"},
  "age": 33,
  "height": 1.7,
  "big": 1e30,
  "whole": 5.0,
  "alive": true,
  "nothing": null,
  "hidden": "not written",
  "ex:price": "$5",
  "@reverse": {"ex:likes": {"id": "dave"}}
}"#
        ),
        [
            "('http://example.org/base/dave' (ex.likes 'http://example.org/base/alice'))",
            "('http://example.org/base/alice' (ex.age (xsd.integer 33)))",
            "('http://example.org/base/alice' (ex.alive (xsd.boolean true)))",
            "('http://example.org/base/alice' (ex.big (xsd.double 1.0E30)))",
            "('http://example.org/base/alice' (ex.born (xsd.date 1990-01-01)))",
            "('http://example.org/base/alice' (ex.code (xsd.string A1)))",
            "('http://example.org/base/alice' (ex.price (@en \\$5)))",
            "('http://example.org/base/alice' (ex.height (xsd.double 1.7E0)))",
            "('http://example.org/base/alice' (ex.kind ex.Human))",
            "('http://example.org/base/alice' (ex.knows 'http://example.org/base/bob'))",
            "('http://example.org/base/alice' (ex.knows _.doc.b.someone))",
            "('http://example.org/base/alice' (ex.name (@en Alice)))",
            "('http://example.org/base/carol' (ex.childOf 'http://example.org/base/alice'))",
            "('http://example.org/base/alice' (rdf.type ex.Person))",
            "('http://example.org/base/alice' (ex.whole (xsd.integer 5)))",
        ]
    );
}

#[test]
fn lists_sets_maps_nested_nodes_and_graphs() {
    assert_eq!(
        links(
            r#"{
  "@context": {
"ex": "http://example.org/v#",
"steps": {"@id": "ex:steps", "@container": "@list"},
"label": {"@id": "ex:label", "@container": "@language"},
"post": {"@id": "ex:post", "@container": "@index"},
"tags": {"@id": "ex:tags", "@container": "@set"}
  },
  "@id": "ex:recipe",
  "steps": ["mix", "bake"],
  "ex:order": {"@list": [1, [2, 3]]},
  "label": {"en": "Cake", "fr": ["Gâteau", "Tarte"], "@none": "?"},
  "post": {"first": {"@id": "ex:p1"}, "second": "text"},
  "tags": {"@set": ["a", "b"]},
  "ex:author": {"ex:name": "Ann", "ex:address": {"@id": "_:home", "ex:city": "Paris"}},
  "ex:data": {"@value": {"b": 1, "a": [true]}, "@type": "@json"},
  "ex:when": {"@value": "2020", "@type": "http://www.w3.org/2001/XMLSchema#gYear"},
  "@included": [{"@id": "ex:other", "ex:p": 1}],
  "@graph": [{"@id": "ex:inside", "ex:p": 2}]
}"#
        ),
        [
            // The named graph is the context of what it holds.
            "ex.recipe | (ex.inside (ex.p (xsd.integer 2)))",
            "(ex.other (ex.p (xsd.integer 1)))",
            "(_.doc.b.home (ex.city (xsd.string Paris)))",
            "(_.doc.g.1 (ex.address _.doc.b.home))",
            "(_.doc.g.1 (ex.name (xsd.string Ann)))",
            "(ex.recipe (ex.author _.doc.g.1))",
            "(ex.recipe (ex.data (rdf.JSON '{\"a\":[true],\"b\":1}')))",
            "(_.doc.g.2 (rdf.first (xsd.integer 2)))",
            "(_.doc.g.2 (rdf.rest _.doc.g.3))",
            "(_.doc.g.3 (rdf.first (xsd.integer 3)))",
            "(_.doc.g.3 (rdf.rest rdf.nil))",
            "(_.doc.g.4 (rdf.first (xsd.integer 1)))",
            "(_.doc.g.4 (rdf.rest _.doc.g.5))",
            "(_.doc.g.5 (rdf.first _.doc.g.2))",
            "(_.doc.g.5 (rdf.rest rdf.nil))",
            "(ex.recipe (ex.order _.doc.g.4))",
            "(ex.recipe (ex.when (xsd.gYear 2020)))",
            "(ex.recipe (ex.label (xsd.string ?)))",
            "(ex.recipe (ex.label (@en Cake)))",
            "(ex.recipe (ex.label (@fr Gâteau)))",
            "(ex.recipe (ex.label (@fr Tarte)))",
            "(ex.recipe (ex.post ex.p1))",
            "(ex.recipe (ex.post (xsd.string text)))",
            "(_.doc.g.6 (rdf.first (xsd.string mix)))",
            "(_.doc.g.6 (rdf.rest _.doc.g.7))",
            "(_.doc.g.7 (rdf.first (xsd.string bake)))",
            "(_.doc.g.7 (rdf.rest rdf.nil))",
            "(ex.recipe (ex.steps _.doc.g.6))",
            "(ex.recipe (ex.tags (xsd.string a)))",
            "(ex.recipe (ex.tags (xsd.string b)))",
        ]
    );
}

#[test]
fn what_is_left_out_is_said() {
    let imported = read(
        r#"[{
  "@context": ["https://schema.org", {"ex": "http://example.org/v#",
 "scoped": {"@id": "ex:scoped", "@context": {"x": "ex:x"}},
 "byId": {"@id": "ex:byId", "@container": "@id"},
 "back": {"@reverse": "ex:back"}}],
  "@id": "ex:a",
  "name": "no context, no IRI",
  "back": "a literal",
  "@direction": "ltr",
  "@unknown": 1
}]"#,
    );
    assert_eq!(imported.links.len(), 0, "{:?}", imported.links);
    assert_eq!(
        imported.notes,
        [
            "the remote context `https://schema.org` was not fetched: the terms it defines have no IRI here",
            "the container of `byId` (@id) is not read as a map: its values are read as plain values",
            "the context scoped to the term `scoped` was not applied",
            "keys that have no IRI in the context and were skipped: 1",
            "keyword members that were not read: 1",
            "reverse properties with a literal value, which were skipped: 1",
        ]
    );
}

#[test]
fn mistakes_are_errors() {
    assert!(error("{").starts_with("line 1: not JSON: "));
    assert_eq!(
        error("3"),
        "a JSON-LD document is a node object or an array of node objects"
    );
    assert_eq!(error(r#"{"@id": 1, "x": 2}"#), "`@id` is a string");
    assert_eq!(
        error(r#"{"@context": {"a": "b:x", "b": "a:y"}, "a": 1}"#),
        "the term `a` is defined through itself"
    );
    assert_eq!(
        error(r#"{"@context": 3, "a": 1}"#),
        "a context is an object, a string, null or an array of those"
    );
    assert_eq!(
        error(r#"{"@context": {"a": 3}, "a": 1}"#),
        "the definition of `a` is a string, an object or null"
    );
    assert_eq!(
        error(r#"{"@type": 3, "http://example.org/p": 1}"#),
        "`@type` is a string or an array of strings"
    );
}

#[test]
fn numbers_have_canonical_forms() {
    let n = |text: &str| number(&serde_json::from_str::<Number>(text).unwrap());
    assert_eq!(n("42"), ("42".to_owned(), "integer"));
    assert_eq!(n("-7"), ("-7".to_owned(), "integer"));
    assert_eq!(
        n("18446744073709551615"),
        ("18446744073709551615".to_owned(), "integer")
    );
    assert_eq!(n("5.0"), ("5".to_owned(), "integer"));
    assert_eq!(n("1.5"), ("1.5E0".to_owned(), "double"));
    assert_eq!(n("1e30"), ("1.0E30".to_owned(), "double"));
    assert_eq!(n("-0.001"), ("-1.0E-3".to_owned(), "double"));
}
