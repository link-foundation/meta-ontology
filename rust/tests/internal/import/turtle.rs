use super::*;
use crate::import::{import, Format};

fn links(format: Format, text: &str) -> Vec<String> {
    let mut options = Options::named("doc");
    options.base = Some("http://example.org/base/".to_owned());
    options.declared_prefixes = true;
    import(format, text, &options)
        .unwrap()
        .links
        .iter()
        .filter(|(_, d)| d.source.as_name() != Some("namespace"))
        .map(|(c, d)| {
            if &**c == "doc" {
                d.to_string()
            } else {
                format!("{d} @ {c}")
            }
        })
        .collect()
}

fn error(format: Format, text: &str) -> String {
    import(format, text, &Options::named("doc"))
        .unwrap_err()
        .to_string()
}

#[test]
fn turtle_statements_become_links() {
    let text = r#"
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
PREFIX ex: <http://example.org/>
@prefix : <http://example.org/default#> .
# A class with two parents and three labels.
ex:Dog a rdfs:Class ;
    rdfs:subClassOf ex:Animal , ex:Pet ;
    rdfs:label "dog"@en , "Hund"@DE, 'plain' ;
    ex:legs 4 ; ex:weight 12.5 ; ex:speed 1.2e1 ; ex:tame true ;
    ex:born "2020-01-02"^^xsd:date ;
    ex:note """two
lines with a "quote" and a tab\t""" ;
    .
:local ex:sees <relative> , <#fragment> , ex:a.b , ex:with\,comma .
"#;
    assert_eq!(
        links(Format::Turtle, text),
        [
            "(ex.Dog (rdf.type rdfs.Class))",
            "(ex.Dog (rdfs.subClassOf ex.Animal))",
            "(ex.Dog (rdfs.subClassOf ex.Pet))",
            "(ex.Dog (rdfs.label (@en dog)))",
            "(ex.Dog (rdfs.label (@de Hund)))",
            "(ex.Dog (rdfs.label (xsd.string plain)))",
            "(ex.Dog (ex.legs (xsd.integer 4)))",
            "(ex.Dog (ex.weight (xsd.decimal 12.5)))",
            "(ex.Dog (ex.speed (xsd.double 1.2e1)))",
            "(ex.Dog (ex.tame (xsd.boolean true)))",
            "(ex.Dog (ex.born (xsd.date 2020-01-02)))",
            format!(
                "(ex.Dog (ex.note (xsd.string {})))",
                links_notation::quote_reference("two\nlines with a \"quote\" and a tab\t")
            )
            .as_str(),
            "(doc.local (ex.sees ex.base/relative))",
            "(doc.local (ex.sees ex.base/#fragment))",
            "(doc.local (ex.sees ex.a.b))",
            "(doc.local (ex.sees ex.with,comma))",
        ]
    );
}

#[test]
fn blank_nodes_and_collections_are_written_out() {
    let text = r"
@prefix ex: <http://example.org/> .
ex:a ex:knows [ ex:name 'Bob' ; ex:knows _:c ] , [] .
_:c ex:items ( ex:x 2 ( ) ) .
[ ex:p ex:o ] .
";
    assert_eq!(
        links(Format::Turtle, text),
        [
            "(_.doc.g.1 (ex.name (xsd.string Bob)))",
            "(_.doc.g.1 (ex.knows _.doc.b.c))",
            "(ex.a (ex.knows _.doc.g.1))",
            "(ex.a (ex.knows _.doc.g.2))",
            "(_.doc.g.3 (rdf.first ex.x))",
            "(_.doc.g.3 (rdf.rest _.doc.g.4))",
            "(_.doc.g.4 (rdf.first (xsd.integer 2)))",
            "(_.doc.g.4 (rdf.rest _.doc.g.5))",
            "(_.doc.g.5 (rdf.first rdf.nil))",
            "(_.doc.g.5 (rdf.rest rdf.nil))",
            "(_.doc.b.c (ex.items _.doc.g.3))",
            "(_.doc.g.6 (ex.p ex.o))",
        ]
    );
}

#[test]
fn ntriples_and_nquads_are_read_by_the_same_reader() {
    let nt = "<http://example.org/a> <http://example.org/p> \"caf\\u00e9\"@fr . # note\n\
                  _:b1 <http://example.org/p> \"1\"^^<http://www.w3.org/2001/XMLSchema#integer> .\n";
    assert_eq!(
        links(Format::NTriples, nt),
        [
            "('http://example.org/a' ('http://example.org/p' (@fr café)))",
            "(_.doc.b.b1 ('http://example.org/p' (xsd.integer 1)))"
        ]
    );
    let nq = "<http://example.org/a> <http://example.org/p> <http://example.org/o> <http://example.org/g> .\n\
                  <http://example.org/a> <http://example.org/p> <http://example.org/o> _:g .\n\
                  <http://example.org/a> <http://example.org/p> <http://example.org/o> .\n";
    assert_eq!(
            links(Format::NQuads, nq),
            [
                "('http://example.org/a' ('http://example.org/p' 'http://example.org/o')) @ http://example.org/g",
                "('http://example.org/a' ('http://example.org/p' 'http://example.org/o')) @ _.doc.b.g",
                "('http://example.org/a' ('http://example.org/p' 'http://example.org/o'))",
            ]
        );
}

#[test]
fn mistakes_are_reported_with_their_line() {
    assert_eq!(
        error(Format::Turtle, "ex:a ex:b ex:c ."),
        "line 1: the prefix `ex:` is not declared"
    );
    assert_eq!(
        error(Format::Turtle, "\n<a> <b> \"open\n"),
        "line 3: a string is not closed before the line ends"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> <c>"),
        "line 1: expected `.` to end the statement, found the end of the text"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> << <c> <d> <e> >> ."),
        "line 1: quoted triples (`<< ... >>`) are not supported"
    );
    assert_eq!(
        error(Format::Turtle, "{ <a> <b> <c> . }"),
        "line 1: graph blocks (`{ ... }`, TriG) are not supported; use N-Quads"
    );
    assert_eq!(
        error(Format::Turtle, "\"x\" <b> <c> ."),
        "line 1: a literal cannot be the subject of a triple"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> ?x ."),
        "line 1: expected an IRI, a prefixed name or a literal, found `?x .`"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> <c d> ."),
        "line 1: an IRI is not closed with `>`"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> \"x\"@ ."),
        "line 1: a language tag is empty"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> \"\\q\" ."),
        "line 1: unknown escape in a string"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> _: ."),
        "line 1: a blank node has no label after `_:`"
    );
    assert_eq!(
        error(Format::Turtle, "@prefix ex <http://e/> ."),
        "line 1: expected `prefix:` in a prefix declaration"
    );
    assert_eq!(
        error(Format::Turtle, "<a> <b> (<c> ."),
        "line 1: expected an IRI, a prefixed name or a literal, found `.`"
    );
    let deep = format!("<a> <b> {} .", "[ <p> ".repeat(200));
    assert_eq!(
        error(Format::Turtle, &deep),
        "line 1: `[` and `(` are nested more than 128 deep"
    );
}

#[test]
fn numbers_end_where_the_statement_does() {
    let text = "@prefix e: <http://e/> .\n\
                    e:a e:p 1, -2.50, +3E-2, .5, 7.e1 .\ne:b e:p 8.\ne:c e:p false, e:trueish .";
    assert_eq!(
        links(Format::Turtle, text),
        [
            "(e.a (e.p (xsd.integer 1)))",
            "(e.a (e.p (xsd.decimal -2.50)))",
            "(e.a (e.p (xsd.double +3E-2)))",
            "(e.a (e.p (xsd.decimal .5)))",
            "(e.a (e.p (xsd.double 7.e1)))",
            "(e.b (e.p (xsd.integer 8)))",
            "(e.c (e.p (xsd.boolean false)))",
            "(e.c (e.p e.trueish))",
        ]
    );
}
