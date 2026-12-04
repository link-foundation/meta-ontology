use super::super::{import, Format};
use super::*;

const HEAD: &str = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
  xmlns:rdfs="http://www.w3.org/2000/01/rdf-schema#"
  xmlns:owl="http://www.w3.org/2002/07/owl#"
  xmlns:ex="http://example.org/ns#"
  xml:base="http://example.org/doc">
"#;

/// Options that use the prefixes the document declares.
fn declared() -> Options {
    let mut options = Options::named("doc");
    options.declared_prefixes = true;
    options
}

fn links(body: &str) -> Vec<String> {
    let text = format!("{HEAD}{body}</rdf:RDF>");
    let imported = import(Format::RdfXml, &text, &declared()).unwrap();
    imported
        .links
        .iter()
        .map(|(_, d)| d.to_string())
        .filter(|l| !l.contains(": namespace "))
        .collect()
}

fn error(body: &str) -> String {
    let text = format!("{HEAD}{body}</rdf:RDF>");
    import(Format::RdfXml, &text, &Options::named("doc"))
        .unwrap_err()
        .to_string()
}

#[test]
fn typed_nodes_resources_and_literals() {
    assert_eq!(
        links(
            r##"<owl:Class rdf:about="http://example.org/ns#Cat" ex:legs="4">
  <rdfs:subClassOf rdf:resource="http://example.org/ns#Animal"/>
  <rdfs:label xml:lang="en">cat</rdfs:label>
  <rdfs:comment>A small animal</rdfs:comment>
  <ex:lives rdf:datatype="http://www.w3.org/2001/XMLSchema#integer">9</ex:lives>
  <ex:note></ex:note>
</owl:Class>
<rdf:Description rdf:ID="local" rdf:type="http://example.org/ns#Cat">
  <ex:knows rdf:resource="#other"/>
  <ex:sees rdf:resource="relative"/>
</rdf:Description>
"##
        ),
        [
            "(ex.Cat (rdf.type owl.Class))",
            "(ex.Cat (ex.legs (xsd.string 4)))",
            "(ex.Cat (rdfs.subClassOf ex.Animal))",
            "(ex.Cat (rdfs.label (@en cat)))",
            "(ex.Cat (rdfs.comment (xsd.string 'A small animal')))",
            "(ex.Cat (ex.lives (xsd.integer 9)))",
            "(ex.Cat (ex.note (xsd.string ~1{})))",
            "('http://example.org/doc#local' (rdf.type ex.Cat))",
            "('http://example.org/doc#local' (ex.knows 'http://example.org/doc#other'))",
            "('http://example.org/doc#local' (ex.sees 'http://example.org/relative'))",
        ]
    );
}

#[test]
fn nested_nodes_blank_nodes_and_parse_types() {
    assert_eq!(
        links(
            r#"<owl:Class rdf:about="http://example.org/ns#Pet">
  <rdfs:subClassOf>
    <owl:Restriction>
      <owl:onProperty rdf:resource="http://example.org/ns#owner"/>
    </owl:Restriction>
  </rdfs:subClassOf>
  <owl:unionOf rdf:parseType="Collection">
    <owl:Class rdf:about="http://example.org/ns#Cat"/>
    <rdf:Description rdf:nodeID="d"/>
  </owl:unionOf>
  <ex:address rdf:parseType="Resource">
    <ex:city>Paris</ex:city>
  </ex:address>
  <ex:markup rdf:parseType="Literal">a <b>bold</b> word</ex:markup>
  <ex:made ex:by="hand"/>
  <ex:same rdf:nodeID="d"/>
</owl:Class>
"#
        ),
        [
            "(ex.Pet (rdf.type owl.Class))",
            "(_.doc.g.1 (rdf.type owl.Restriction))",
            "(_.doc.g.1 (owl.onProperty ex.owner))",
            "(ex.Pet (rdfs.subClassOf _.doc.g.1))",
            "(ex.Cat (rdf.type owl.Class))",
            "(_.doc.g.2 (rdf.first ex.Cat))",
            "(_.doc.g.2 (rdf.rest _.doc.g.3))",
            "(_.doc.g.3 (rdf.first _.doc.b.d))",
            "(_.doc.g.3 (rdf.rest rdf.nil))",
            "(ex.Pet (owl.unionOf _.doc.g.2))",
            "(_.doc.g.4 (ex.city (xsd.string Paris)))",
            "(ex.Pet (ex.address _.doc.g.4))",
            "(ex.Pet (ex.markup (rdf.XMLLiteral 'a <b>bold</b> word')))",
            "(_.doc.g.5 (ex.by (xsd.string hand)))",
            "(ex.Pet (ex.made _.doc.g.5))",
            "(ex.Pet (ex.same _.doc.b.d))",
        ]
    );
}

#[test]
fn containers_reification_and_inherited_language() {
    assert_eq!(
        links(
            r#"<rdf:Seq rdf:about="http://example.org/ns#seq" xml:lang="fr">
  <rdf:li>un</rdf:li>
  <rdf:li xml:lang="">deux</rdf:li>
  <rdf:li rdf:ID="third" rdf:resource="http://example.org/ns#trois"/>
</rdf:Seq>
"#
        ),
        [
            "(ex.seq (rdf.type rdf.Seq))",
            "(ex.seq (rdf._1 (@fr un)))",
            "(ex.seq (rdf._2 (xsd.string deux)))",
            "(ex.seq (rdf._3 ex.trois))",
            "('http://example.org/doc#third' (rdf.type rdf.Statement))",
            "('http://example.org/doc#third' (rdf.subject ex.seq))",
            "('http://example.org/doc#third' (rdf.predicate rdf._3))",
            "('http://example.org/doc#third' (rdf.object ex.trois))",
        ]
    );
}

#[test]
fn a_document_may_be_one_node_and_declare_its_namespaces_as_entities() {
    let text = r#"<?xml version="1.0"?>
<!DOCTYPE owl:Ontology [ <!ENTITY owl "http://www.w3.org/2002/07/owl#"> ]>
<owl:Ontology xmlns:owl="&owl;" xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
    xmlns:my="http://example.org/my/" rdf:about="http://example.org/my/">
  <owl:imports rdf:resource="&owl;"/>
  <my:title>Mine</my:title>
</owl:Ontology>"#;
    let imported = import(Format::RdfXml, text, &declared()).unwrap();
    let written: Vec<String> = imported.links.iter().map(|(_, d)| d.to_string()).collect();
    assert_eq!(
        written,
        [
            "('http://example.org/my/' (rdf.type owl.Ontology))",
            "('http://example.org/my/' (owl.imports 'http://www.w3.org/2002/07/owl#'))",
            "('http://example.org/my/' (my.title (xsd.string Mine)))",
            "my: namespace 'http://example.org/my/'",
            "owl: namespace 'http://www.w3.org/2002/07/owl#'",
            "rdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'",
            "xsd: namespace 'http://www.w3.org/2001/XMLSchema#'",
        ]
    );
    assert_eq!(imported.notes, [""; 0]);
}

#[test]
fn what_is_not_rdf_is_an_error_with_its_line() {
    assert_eq!(
        error("<rdf:Description rdf:about='a' rdf:nodeID='b'/>\n"),
        "line 6: a node has more than one of `rdf:about`, `rdf:ID` and `rdf:nodeID`"
    );
    assert_eq!(
        error("<rdf:Description>\n<ex:p><ex:A/><ex:B/></ex:p></rdf:Description>"),
        "line 7: the property `<p>` holds more than one node; \
             `rdf:parseType=\"Collection\"` would make them a list"
    );
    assert_eq!(
        error("<rdf:Description rdf:bagID='b'/>"),
        "line 6: `rdf:bagID` was removed from RDF"
    );
    assert_eq!(error("<rdf:li/>"), "line 6: `rdf:li` cannot be a node");
    assert_eq!(
        error("<rdf:Description><rdf:Description/></rdf:Description>"),
        "line 6: `rdf:Description` cannot be a property"
    );
    assert_eq!(
        error("<rdf:Description>stray</rdf:Description>"),
        "line 6: text between the properties of `<Description>`: `stray`"
    );
    assert_eq!(
        import(Format::RdfXml, "<html><body/></html>", &Options::named("x"))
            .unwrap_err()
            .to_string(),
        "line 1: the element `<html>` has no namespace and cannot name a class"
    );
}

#[test]
fn what_is_left_out_is_said() {
    let text = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
    xmlns:ex="http://example.org/ns#">
  <rdf:Description about="relative" plain="x" rdf:ID="a">
    <ex:p rdf:ID="a">v</ex:p>
  </rdf:Description>
</rdf:RDF>"#;
    let err = import(Format::RdfXml, text, &Options::named("doc")).unwrap_err();
    assert!(err.message.starts_with("a node has more than one"));
    let text = text.replace(" rdf:ID=\"a\">\n", ">\n").replace(
        "rdf:ID=\"a\">v",
        "rdf:ID=\"a\">v</ex:p><ex:p rdf:ID=\"a\">w",
    );
    let imported = import(Format::RdfXml, &text, &Options::named("doc")).unwrap();
    assert_eq!(
        imported.notes,
        [
            "attributes written without the `rdf:` prefix were read as RDF's",
            "relative IRIs were kept as written: no base IRI is known",
            "attributes without a namespace that were skipped: 1",
            "rdf:ID values that were used more than once: 1",
        ]
    );
}

#[test]
fn deep_documents_do_not_exhaust_the_stack() {
    let mut text = String::from(
        "<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\" \
             xmlns:ex=\"http://example.org/ns#\">",
    );
    let levels = (xml::MAX_DEPTH - 2) / 2;
    for _ in 0..levels {
        text.push_str("<ex:A><ex:p>");
    }
    for _ in 0..levels {
        text.push_str("</ex:p></ex:A>");
    }
    text.push_str("</rdf:RDF>");
    let imported = import(Format::RdfXml, &text, &Options::named("doc")).unwrap();
    // Every level is typed and linked to the next; the innermost
    // property is empty, so it holds the empty string.
    assert_eq!(imported.statements, 2 * levels);
}
