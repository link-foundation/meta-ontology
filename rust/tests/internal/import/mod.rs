use super::*;

#[test]
fn a_line_end_is_one_line_feed_however_the_file_was_saved() {
    let unix = "(documentation Human EnglishLanguage \"A member\nof the species.\")\n\
                (subclass Human Hominid)\n";
    let options = Options::named("sumo");
    let read = import(Format::Kif, unix, &options).unwrap();
    assert_eq!(read.statements, 2);
    let expected = read.links;
    for saved in [unix.replace('\n', "\r\n"), unix.replace('\n', "\r")] {
        assert_eq!(
            import(Format::Kif, &saved, &options).unwrap().links,
            expected
        );
    }
    // A carriage return that a string spells as an escape is kept.
    let escaped = "<http://e.org/a> <http://e.org/b> \"one\\rtwo\" .\r\n";
    let read = import(Format::NTriples, escaped, &options).unwrap();
    assert_eq!(read.statements, 1);
    let written: Vec<String> = read.links.iter().map(|(_, d)| d.to_string()).collect();
    assert!(
        written.iter().any(|d| d.contains("6f6e650d74776f")),
        "{written:?}"
    );
}

#[test]
fn formats_are_named_and_detected() {
    for format in FORMATS {
        assert_eq!(Format::from_name(format.name()), Some(format));
    }
    assert_eq!(Format::from_name("lino"), None);
    assert_eq!(Format::detect("a/b/schema.TTL", ""), Some(Format::Turtle));
    assert_eq!(Format::detect("x.nt", ""), Some(Format::NTriples));
    assert_eq!(Format::detect("x.nq", ""), Some(Format::NQuads));
    assert_eq!(Format::detect("x.owl", ""), Some(Format::RdfXml));
    assert_eq!(Format::detect("x.jsonld", ""), Some(Format::JsonLd));
    assert_eq!(Format::detect("Merge.kif", ""), Some(Format::Kif));
    assert_eq!(Format::detect("edges.csv", ""), Some(Format::ConceptNet));
    assert_eq!(
        Format::detect("Q42.json", r#"{"entities":{"Q42":{}}}"#),
        Some(Format::Wikidata)
    );
    assert_eq!(
        Format::detect("doc.json", r#"{"@context":{}}"#),
        Some(Format::JsonLd)
    );
    assert_eq!(Format::detect("x.xml", "<rdf:RDF/>"), Some(Format::RdfXml));
    assert_eq!(
        Format::detect(
            "Abandonment.xml",
            r#"<frame xmlns="http://framenet.icsi.berkeley.edu" name="Abandonment"/>"#
        ),
        Some(Format::FrameNet)
    );
    assert_eq!(Format::detect("x.lino", ""), None);
    assert_eq!(Format::detect("README", ""), None);
}

#[test]
fn an_import_describes_each_name_once_and_defines_none() {
    let text = "<http://www.w3.org/2002/07/owl#DataRange> \
        <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> \
        <http://www.w3.org/2000/01/rdf-schema#Class> .\n\
        <http://www.w3.org/2002/07/owl#DataRange> \
        <http://www.w3.org/2000/01/rdf-schema#subClassOf> \
        <http://www.w3.org/2000/01/rdf-schema#Datatype> .\n";
    let imported = import(Format::NTriples, text, &Options::named("owl")).unwrap();
    assert_eq!(imported.statements, 2);
    let lino = imported.to_lino();
    assert!(
        lino.starts_with("owl.DataRange\n  rdf.type rdfs.Class\n  rdfs.subClassOf rdfs.Datatype\n"),
        "{lino}"
    );
    // What a document says about a name describes it: the two triples
    // are two anonymous links, and neither is a definition of the name.
    // The only definitions are the three prefixes.
    let defined = imported.links.iter().filter(|(_, d)| !d.is_anonymous());
    assert!(defined
        .clone()
        .all(|(_, d)| d.source == crate::kernel::Term::name("namespace")));
    assert_eq!(defined.count(), 3);
    assert_eq!(crate::kernel::lint("owl", &lino).unwrap().len(), 0);
    assert_eq!(
        Network::from_lino("owl", &lino).unwrap().duplets(),
        imported.to_network().duplets()
    );
}

#[test]
fn errors_carry_the_line() {
    let err = import(Format::NTriples, "\n<a> <b> .\n", &Options::named("x")).unwrap_err();
    assert_eq!(err.line, 2);
    assert!(err.to_string().starts_with("line 2: "));
    assert_eq!(ImportError::at(0, "no").to_string(), "no");
}
