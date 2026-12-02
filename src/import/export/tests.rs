use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::super::{api, import, Format, Options};
use super::*;

const RDFS: &str = "http://www.w3.org/2000/01/rdf-schema#";

/// A document with prefixes, a language-tagged and a typed literal, an
/// escaped string, blank nodes (labelled and not) and a named graph.
const NQUADS: &str = "\
<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://example.org/Animal> .
<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#label> \"cat\"@en .
<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#label> \"кошка\"@ru .
<http://example.org/Cat> <http://example.org/legs> \"4\"^^<http://www.w3.org/2001/XMLSchema#integer> .
<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#comment> \"says \\\"meow\\\"\\n\\tand purrs\" .
_:tom <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <http://example.org/Cat> .
_:tom <http://example.org/likes> _:b0 .
<http://example.org/Mouse%20Deer> <http://example.org/eats> <http://example.org/Cheese> <http://example.org/kitchen> .
_:tom <http://example.org/sees> <http://example.org/Mouse> <http://example.org/kitchen> .
";

/// The `(context, link)` pairs of a network, as text.
fn links(net: &Network) -> BTreeSet<(String, String)> {
    net.facts()
        .iter()
        .map(|fact| (fact.context.to_string(), fact.duplet.to_string()))
        .collect()
}

/// Read `text` in `format` back into a network under `context`.
fn read_back(format: Format, text: &str, context: &str) -> Network {
    import(format, text, &Options::named(context))
        .unwrap_or_else(|e| panic!("{} does not read back: {e}\n{text}", format.name()))
        .to_network()
}

#[test]
fn a_name_is_encoded_into_an_iri_and_decoded_back() {
    for name in [
        "Cat",
        "rdfs.label",
        "a name with spaces",
        "кошка",
        "50%",
        "#?/&=",
        "_.zoo.b.x",
    ] {
        let iri = encode(name);
        assert!(is_iri(&iri), "{iri}");
        assert!(iri.starts_with(NAME_NS), "{iri}");
        assert_eq!(decode(&iri).as_deref(), Some(name), "{iri}");
    }
    assert_eq!(encode("a b"), format!("{NAME_NS}a%20b"));
    // A variable is not a name an IRI stands for; nor is the empty name.
    assert_eq!(decode(&format!("{NAME_NS}%24x")), None);
    assert_eq!(decode(NAME_NS), None);
    // Escapes that are not escapes, or not UTF-8, are refused.
    for bad in ["%", "%2", "%zz", "%ff", "a%c3"] {
        assert_eq!(decode(&format!("{NAME_NS}{bad}")), None, "{bad}");
    }
    assert_eq!(decode("http://example.org/Cat"), None);
}

#[test]
fn every_format_reads_back_as_the_same_links() {
    let net = read_back(Format::NQuads, NQUADS, "zoo");
    let original = links(&net);
    assert!(original.iter().any(|(c, _)| c != "zoo"), "{original:?}");
    for format in FORMATS {
        let exported = export(format, &net, &Options::named("zoo")).unwrap();
        assert_eq!(exported.context, "zoo");
        assert_eq!(exported.triples, original.len(), "{}", format.name());
        // Only the import's declarations of `rdf`, `rdfs` and `xsd` are not
        // triples: they are written whole, so that they read back too.
        assert_eq!(exported.links, 3, "{}", exported.text);
        let back = links(&read_back(format, &exported.text, "zoo"));
        if matches!(format, Format::NQuads | Format::JsonLd) {
            assert_eq!(back, original, "{}:\n{}", format.name(), exported.text);
            assert!(!exported.notes.iter().any(|n| n.contains("other contexts")));
        } else {
            // One graph: every link is in the default context.
            let flat: BTreeSet<_> = original
                .iter()
                .map(|(_, link)| ("zoo".to_owned(), link.clone()))
                .collect();
            assert_eq!(back, flat, "{}:\n{}", format.name(), exported.text);
            assert!(
                exported
                    .notes
                    .iter()
                    .any(|n| n.contains("1 other contexts")),
                "{:?}",
                exported.notes
            );
        }
        assert!(
            exported.notes.iter().any(|n| n.contains("--context zoo")),
            "{:?}",
            exported.notes
        );
    }
}

#[test]
fn turtle_is_written_with_the_prefixes_it_uses() {
    let net = read_back(Format::NQuads, NQUADS, "zoo");
    let exported = export(Format::Turtle, &net, &Options::named("zoo")).unwrap();
    let text = &exported.text;
    assert!(
        text.contains("@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n"),
        "{text}"
    );
    assert!(text.contains("rdfs:label \"cat\"@en"), "{text}");
    assert!(text.contains("\"4\"^^xsd:integer"), "{text}");
    assert!(
        text.contains("\"says \\\"meow\\\"\\n\\tand purrs\""),
        "{text}"
    );
    assert!(text.contains("_:tom"), "{text}");
    assert_eq!(
        exported.prefixes["rdfs"],
        "http://www.w3.org/2000/01/rdf-schema#"
    );
    assert!(
        !exported.prefixes.contains_key("owl"),
        "{:?}",
        exported.prefixes
    );
}

#[test]
fn links_that_are_not_triples_are_written_whole() {
    let lino = "zoo: context zoo\n\
        cat: zoo.Animal zoo.Cat zoo.legs\n\
        zoo.inherits: rule ($x (rdfs.subClassOf $y)) ($y (zoo.has $x))\n\
        (zoo.Cat (rdfs.subClassOf zoo.Animal))\n\
        (zoo.Cat (zoo.likes ($v (zoo.a zoo.b))))\n";
    let net = Network::from_lino("zoo", lino).unwrap();
    let original = links(&net);
    for format in FORMATS {
        let exported = export(format, &net, &Options::named("zoo")).unwrap();
        // The context, the definition, the rule and the nested description.
        assert_eq!(exported.links, 4, "{}:\n{}", format.name(), exported.text);
        assert_eq!(exported.triples, original.len());
        assert!(exported.text.contains("lino#link"), "{}", exported.text);
        // Read back, the links are the same, and the importer declares the
        // one well-known prefix the names use.
        let mut expected = original.clone();
        expected.insert(("zoo".into(), format!("rdfs: namespace '{RDFS}'")));
        let back = links(&read_back(format, &exported.text, "zoo"));
        assert_eq!(back, expected, "{}:\n{}", format.name(), exported.text);
    }
}

#[test]
fn a_whole_link_that_is_not_one_link_is_counted_not_kept() {
    let text = format!("<{LINKS}> <{LINK}> \"(unclosed\" .\n<{LINKS}> <{LINK}> \"a: b c\" .\n");
    let imported = import(Format::NTriples, &text, &Options::named("zoo")).unwrap();
    assert_eq!(imported.links.len(), 1, "{:?}", imported.links);
    assert_eq!(imported.links[0].1.to_string(), "a: b c");
    assert!(
        imported.notes.iter().any(|n| n.contains("not one link")),
        "{:?}",
        imported.notes
    );
}

#[test]
fn names_without_a_namespace_keep_their_spelling() {
    let lino = "zoo: context zoo\n\
        ('a name' (zoo.likes 'кошка'))\n\
        (zoo.Cat (zoo.label ('@en' cat)))\n";
    let net = Network::from_lino("zoo", lino).unwrap();
    for format in FORMATS {
        let exported = export(format, &net, &Options::named("zoo")).unwrap();
        assert!(exported.text.contains(NAME_NS), "{}", exported.text);
        let back = links(&read_back(format, &exported.text, "zoo"));
        assert_eq!(back, links(&net), "{}:\n{}", format.name(), exported.text);
    }
}

#[test]
fn the_networks_own_prefixes_are_used_and_noted() {
    let lino = "zoo: context zoo\n\
        zoo: namespace 'http://zoo.example/'\n\
        (zoo.Cat (zoo.eats zoo.Mouse))\n";
    let net = Network::from_lino("zoo", lino).unwrap();
    let exported = export(Format::Turtle, &net, &Options::named("zoo")).unwrap();
    assert!(
        exported
            .text
            .contains("@prefix zoo: <http://zoo.example/> ."),
        "{}",
        exported.text
    );
    assert!(
        exported.text.contains("zoo:Cat zoo:eats zoo:Mouse"),
        "{}",
        exported.text
    );
    assert!(
        exported
            .notes
            .iter()
            .any(|n| n.contains("--prefix zoo=http://zoo.example/")),
        "{:?}",
        exported.notes
    );
    // Read back with that prefix, the names are the same names.
    let mut options = Options::named("zoo");
    options
        .prefixes
        .push(("zoo".into(), "http://zoo.example/".into()));
    let back = import(Format::Turtle, &exported.text, &options)
        .unwrap()
        .to_network();
    assert!(links(&back).contains(&(
        "zoo".to_owned(),
        "(zoo.Cat (zoo.eats zoo.Mouse))".to_owned()
    )));
}

#[test]
fn a_format_an_export_does_not_write_is_refused() {
    let net = Network::from_lino("zoo", "(a (b c))\n").unwrap();
    for format in [Format::Kif, Format::RdfXml, Format::Text] {
        let error = export(format, &net, &Options::default()).unwrap_err();
        assert!(error.contains("cannot write"), "{error}");
        assert!(error.contains("turtle"), "{error}");
    }
    // An empty network writes an empty document.
    let empty = Network::from_lino("zoo", "").unwrap();
    let exported = export(Format::NTriples, &empty, &Options::default()).unwrap();
    assert_eq!((exported.context.as_str(), exported.triples), ("export", 0));
}

#[test]
fn the_api_converts_one_format_into_another() {
    let turtle = "@prefix ex: <http://example.org/> .\n\
        @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
        ex:Cat rdfs:subClassOf ex:Animal ; rdfs:label \"cat\"@en .\n";
    let response = api::run_value(&json!({
        "command": "export", "format": "jsonld", "context": "zoo",
        "network": [{ "name": "zoo", "format": "turtle", "text": turtle }],
    }));
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["format"], "jsonld");
    // Two triples, and the import's declaration of `rdfs`, written whole.
    assert_eq!(response["triples"], 3);
    assert_eq!(response["links"], 1);
    assert_eq!(response["imports"][0]["name"], "zoo", "{response}");
    let text = response["text"].as_str().unwrap();
    let parsed: Value = serde_json::from_str(text).unwrap();
    assert!(parsed.is_array() || parsed.is_object(), "{text}");
    let back = read_back(Format::JsonLd, text, "zoo");
    let source = read_back(Format::Turtle, turtle, "zoo");
    assert_eq!(links(&back), links(&source));

    let lino = api::run_value(&json!({
        "command": "export", "format": "ntriples", "network": "(a (b c))\n",
    }));
    assert_eq!(lino["ok"], true, "{lino}");
    assert_eq!(lino["triples"], 1);

    let refused = api::run_value(&json!({
        "command": "export", "format": "kif", "network": "(a (b c))\n",
    }));
    assert_eq!(refused["ok"], false, "{refused}");
    let unknown = api::run_value(&json!({
        "command": "export", "format": "nope", "network": "(a (b c))\n",
    }));
    assert_eq!(unknown["ok"], false, "{unknown}");

    let formats = api::run_value(&json!({ "command": "formats" }));
    let exports: Vec<&str> = formats["exports"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        exports,
        ["ntriples", "nquads", "turtle", "jsonld"],
        "{formats}"
    );
}
