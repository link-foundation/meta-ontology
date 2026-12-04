use super::*;

fn namer() -> Namer {
    Namer::new(&Options::named("doc"))
}

#[test]
fn well_known_namespaces_have_one_prefix() {
    let mut n = namer();
    assert_eq!(
        n.iri("http://www.w3.org/2000/01/rdf-schema#Class"),
        "rdfs.Class"
    );
    assert_eq!(n.iri("http://schema.org/Person"), "schema.Person");
    assert_eq!(n.iri("https://schema.org/Person"), "schema.Person");
    assert_eq!(n.iri("http://www.wikidata.org/prop/direct/P31"), "wdt.P31");
    assert_eq!(n.iri("http://www.wikidata.org/prop/P31"), "wdp.P31");
    assert_eq!(n.iri("http://www.wikidata.org/entity/Q5"), "wd.Q5");
    // The namespace itself has no local part and keeps its IRI.
    assert_eq!(
        n.iri("http://www.w3.org/2002/07/owl#"),
        "http://www.w3.org/2002/07/owl#"
    );
    assert_eq!(n.iri("http://example.org/x"), "http://example.org/x");
    assert_eq!(n.used["schema"], "https://schema.org/");
    assert!(!n.used.contains_key("owl"));
}

fn declare_all(n: &mut Namer) {
    n.declare("s", "http://schema.org/");
    n.declare("owl", "http://example.org/not-owl#");
    n.declare("ex", "http://example.org/");
    n.declare("ex", "http://example.org/again/");
    n.declare("", "http://example.org/default#");
    n.declare("bad label", "http://example.org/bad/");
    n.declare("unused", "http://example.org/unused/");
}

const IRIS: [&str; 6] = [
    "http://schema.org/Thing",
    "http://example.org/not-owl#Thing",
    "http://example.org/default#a",
    "http://example.org/bad/a",
    "http://example.org/again/a",
    "http://example.net/a",
];

/// One link for every IRI of `IRIS`, named by `n`.
fn named(n: &mut Namer) -> Vec<(Arc<str>, Duplet)> {
    IRIS.iter()
        .map(|iri| {
            let duplet = Duplet::new(
                Term::name(n.iri(iri)),
                Term::name(n.iri(&format!("{RDF}type"))),
                Term::name(n.iri(&format!("{RDFS}Class"))),
            );
            (Arc::from("doc"), duplet)
        })
        .collect()
}

#[test]
fn a_declaration_is_wanted_by_an_iri_and_not_by_the_text_of_a_literal() {
    let options = Options::named("doc");
    let read = |object: &Node, graph: Option<&Node>| {
        let mut sink = Sink::new(&options);
        sink.namer.declare("ex", "http://example.org/");
        sink.namer.declare("kind", "http://example.net/kind#");
        let subject = Node::iri("https://schema.org/Thing");
        sink.triple(&subject, &format!("{RDFS}seeAlso"), object, graph);
        sink.finish().declared
    };
    let ex = BTreeMap::from([("ex".to_owned(), "http://example.org/".to_owned())]);
    assert_eq!(read(&Node::iri("http://example.org/a"), None), ex);
    // The text of a literal names nothing, its datatype does.
    assert!(read(&Node::string("http://example.org/a"), None).is_empty());
    assert!(read(&Node::tagged("http://example.org/a", "en"), None).is_empty());
    let typed = Node::typed("http://example.org/a", "http://example.net/kind#url");
    assert_eq!(read(&typed, None).into_keys().collect::<Vec<_>>(), ["kind"]);
    // A named graph is a name of the document too.
    let graph = Node::iri("http://example.org/graph");
    assert_eq!(read(&Node::string("x"), Some(&graph)), ex);
}

#[test]
fn what_a_document_declares_names_nothing() {
    let mut n = namer();
    declare_all(&mut n);
    let names: Vec<String> = IRIS.iter().map(|iri| n.iri(iri)).collect();
    assert_eq!(
        names,
        [
            "schema.Thing",
            "http://example.org/not-owl#Thing",
            "http://example.org/default#a",
            "http://example.org/bad/a",
            "http://example.org/again/a",
            "http://example.net/a",
        ]
    );
    // Declared after or before its use: an IRI has one name.
    n.declare("net", "http://example.net/");
    assert_eq!(n.iri("http://example.net/a"), "http://example.net/a");
    // The declarations that would have shortened a name are handed
    // back: not the unused one, not the well-known namespace's, and a
    // prefix stands for the first namespace it was given.
    let links = named(&mut n);
    let declared: Vec<(String, String)> = n.declared(&links).into_iter().collect();
    assert_eq!(
        declared,
        [
            ("doc", "http://example.org/default#"),
            ("ex", "http://example.org/"),
            ("net", "http://example.net/"),
            ("owl", "http://example.org/not-owl#"),
        ]
        .map(|(label, namespace)| (label.to_owned(), namespace.to_owned()))
    );
}

#[test]
fn declared_prefixes_can_be_adopted_but_never_rename_a_known_namespace() {
    let mut first = namer();
    declare_all(&mut first);
    let links = named(&mut first);
    let mut n = Namer::adopting(&Options::named("doc"), &first.declared(&links));
    let names: Vec<String> = IRIS.iter().map(|iri| n.iri(iri)).collect();
    assert_eq!(
        names,
        [
            "schema.Thing",
            // `owl` is the prefix of OWL and of nothing else.
            "ex.not-owl#Thing",
            "doc.a",
            "ex.bad/a",
            "ex.again/a",
            "http://example.net/a",
        ]
    );
    assert_eq!(n.used["ex"], "http://example.org/");
}

#[test]
fn the_caller_decides_first() {
    let mut options = Options::named("doc");
    options
        .prefixes
        .push(("s".to_owned(), "https://schema.org/".to_owned()));
    let mut n = Namer::new(&options);
    assert_eq!(n.iri("https://schema.org/Person"), "s.Person");
    assert_eq!(n.iri("http://schema.org/Person"), "schema.Person");
    // English WordNet calls the Dublin Core terms `dc`; a caller who
    // goes along does not run them together with the Dublin Core
    // elements, which the table calls `dc`.
    let mut options = Options::named("doc");
    options
        .prefixes
        .push(("dc".to_owned(), "http://purl.org/dc/terms/".to_owned()));
    let mut n = Namer::new(&options);
    assert_eq!(n.iri("http://purl.org/dc/terms/title"), "dc.title");
    assert_eq!(
        n.iri("http://purl.org/dc/elements/1.1/title"),
        "http://purl.org/dc/elements/1.1/title"
    );
}

#[test]
fn literals_are_typed_pairs_and_never_variables() {
    let mut n = namer();
    assert_eq!(
        n.term(&Node::string("Person")).to_string(),
        "(xsd.string Person)"
    );
    assert_eq!(
        n.term(&Node::typed("42", format!("{XSD}integer")))
            .to_string(),
        "(xsd.integer 42)"
    );
    assert_eq!(
        n.term(&Node::tagged("A person", "en-GB")).to_string(),
        "(@en-gb 'A person')"
    );
    let price = n.term(&Node::string("$5"));
    assert!(price.is_ground());
    assert_eq!(price.to_string(), "(xsd.string \\$5)");
    assert_eq!(lexical_name("\\x"), Term::name("\\\\x"));
    assert_eq!(n.term(&Node::Blank("x".into())).to_string(), "_.doc.b.x");
    assert_eq!(n.term(&Node::Fresh(3)).to_string(), "_.doc.g.3");
    assert_eq!(n.local("Human"), "doc.Human");
}

#[test]
fn the_sink_drops_repetitions_and_records_prefixes() {
    let mut sink = Sink::new(&Options::named("doc"));
    let s = Node::iri("http://schema.org/Person");
    let o = Node::iri(format!("{RDFS}Class"));
    sink.triple(&s, &format!("{RDF}type"), &o, None);
    sink.triple(&s, &format!("{RDF}type"), &o, None);
    sink.triple(
        &s,
        &format!("{RDF}type"),
        &o,
        Some(&Node::iri("http://example.org/g")),
    );
    sink.note("left out");
    sink.note("left out");
    sink.count("statements without a value");
    sink.count("statements without a value");
    let imported = sink.finish();
    assert_eq!(imported.statements, 3);
    let written: Vec<String> = imported
        .links
        .iter()
        .map(|(c, d)| format!("{c} | {d}"))
        .collect();
    assert_eq!(
        written,
        [
            "doc | (schema.Person (rdf.type rdfs.Class))",
            "http://example.org/g | (schema.Person (rdf.type rdfs.Class))",
            "doc | rdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'",
            "doc | rdfs: namespace 'http://www.w3.org/2000/01/rdf-schema#'",
            "doc | schema: namespace 'https://schema.org/'",
        ]
    );
    assert_eq!(
        imported.notes,
        ["left out", "statements without a value: 2"]
    );
}

#[test]
fn references_resolve_against_a_base() {
    let base = Some("http://a/b/c/d;p?q");
    for (reference, expected) in [
        ("g:h", "g:h"),
        ("g", "http://a/b/c/g"),
        ("./g", "http://a/b/c/g"),
        ("g/", "http://a/b/c/g/"),
        ("/g", "http://a/g"),
        ("//g", "http://g"),
        ("?y", "http://a/b/c/d;p?y"),
        ("g?y", "http://a/b/c/g?y"),
        ("#s", "http://a/b/c/d;p?q#s"),
        ("g#s", "http://a/b/c/g#s"),
        ("", "http://a/b/c/d;p?q"),
        (".", "http://a/b/c/"),
        ("..", "http://a/b/"),
        ("../g", "http://a/b/g"),
        ("../..", "http://a/"),
        ("../../g", "http://a/g"),
        ("../../../g", "http://a/g"),
        ("g/../h", "http://a/b/c/h"),
    ] {
        assert_eq!(resolve(base, reference), expected, "{reference}");
    }
    assert_eq!(resolve(None, "g"), "g");
    assert_eq!(resolve(Some("http://a"), "g"), "http://a/g");
    assert!(is_absolute("urn:isbn:1"));
    assert!(!is_absolute("a/b:c"));
    assert!(!is_absolute("#x"));
}
