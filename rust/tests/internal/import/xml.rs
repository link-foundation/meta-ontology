use super::*;

#[test]
fn elements_attributes_namespaces_and_entities() {
    let text = r#"<?xml version="1.0"?>
<!DOCTYPE rdf:RDF [
  <!-- namespaces as entities, the OWL way -->
  <!ENTITY owl "http://www.w3.org/2002/07/owl#" >
  <!ENTITY base 'http://example.org/' >
  <!ENTITY thing "&base;thing" >
  <!ELEMENT ignored (#PCDATA)>
]>
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
         xmlns:owl="&owl;" xmlns="&base;">
  <owl:Class rdf:about="&thing;" plain='a &lt; b &#65;&#x42;'>
    <label xml:lang="en">Tom &amp; Jerry <![CDATA[<raw> & more]]></label>
    <empty/>
  </owl:Class>
</rdf:RDF>
"#;
    let doc = parse(text).unwrap();
    assert_eq!(
        doc.namespaces,
        [
            (
                "rdf".to_owned(),
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#".to_owned()
            ),
            (
                "owl".to_owned(),
                "http://www.w3.org/2002/07/owl#".to_owned()
            ),
            (String::new(), "http://example.org/".to_owned()),
        ]
    );
    assert_eq!(doc.notes, [""; 0]);
    assert_eq!(doc.root.local, "RDF");
    let class = doc.root.elements().next().unwrap();
    assert_eq!(class.namespace, "http://www.w3.org/2002/07/owl#");
    assert_eq!(class.line, 11);
    assert_eq!(
        class.attribute("http://www.w3.org/1999/02/22-rdf-syntax-ns#", "about"),
        Some("http://example.org/thing")
    );
    assert_eq!(class.attribute("", "plain"), Some("a < b AB"));
    let label = class.elements().next().unwrap();
    assert_eq!(label.namespace, "http://example.org/");
    assert_eq!(label.attribute(XML, "lang"), Some("en"));
    assert_eq!(label.text(), "Tom & Jerry <raw> & more");
    assert_eq!(
        label.inner(text),
        "Tom &amp; Jerry <![CDATA[<raw> & more]]>"
    );
    let empty = class.elements().nth(1).unwrap();
    assert_eq!(empty.local, "empty");
    assert_eq!(empty.children.len(), 0);
}

#[test]
fn external_entities_are_reported_and_never_read() {
    let text = r#"<!DOCTYPE a SYSTEM "http://example.org/a.dtd" [
  <!ENTITY secret SYSTEM "file:///etc/passwd">
  <!ENTITY % param "x">
]>
<a/>"#;
    let doc = parse(text).unwrap();
    assert_eq!(
        doc.notes,
        [
            "an external DTD is named and was not read",
            "the external entity `secret` was not read; references to it are errors",
            "a parameter entity declaration was skipped",
        ]
    );
    let text = "<!DOCTYPE a [<!ENTITY secret SYSTEM \"file:///etc/passwd\">]>\n<a>&secret;</a>";
    assert_eq!(
        parse(text).unwrap_err().to_string(),
        "line 2: the entity `&secret;` is not declared"
    );
}

#[test]
fn expansion_and_nesting_are_bounded() {
    let mut text = String::from("<!DOCTYPE a [\n<!ENTITY e0 \"0123456789\">\n");
    for i in 1..8 {
        let previous = format!("&e{};", i - 1).repeat(10);
        text += &["<!ENTITY e", &i.to_string(), " \"", &previous, "\">\n"].concat();
    }
    text.push_str("]>\n<a>&e7;</a>");
    assert!(parse(&text)
        .unwrap_err()
        .message
        .starts_with("entity references expand to more than"));
    let cyclic = "<!DOCTYPE a [<!ENTITY x \"&y;\"><!ENTITY y \"&x;\">]><a>&x;</a>";
    assert_eq!(
        parse(cyclic).unwrap_err().message,
        "entities are nested more than 8 deep"
    );
    let deep = "<a>".repeat(MAX_DEPTH + 1);
    assert_eq!(
        parse(&deep).unwrap_err().message,
        "elements are nested more than 256 deep"
    );
}

#[test]
fn malformed_documents_are_errors() {
    for (text, message) in [
        ("", "line 1: the document has no element"),
        ("<a>", "line 1: `<a>` opened on line 1 is not closed"),
        ("<a>\n</b>", "line 2: `</b>` closes `<a>` opened on line 1"),
        ("</a>", "line 1: `</a>` closes nothing"),
        ("<a/><b/>", "line 1: a second document element"),
        ("text<a/>", "line 1: text outside the document element"),
        ("<a b></a>", "line 1: the attribute `b` has no value"),
        (
            "<a b='1' b='2'/>",
            "line 1: the attribute `b` is given twice",
        ),
        (
            "<x:a/>",
            "line 1: the namespace prefix `x:` is not declared",
        ),
        (
            "<a x:b='1'/>",
            "line 1: the namespace prefix `x:` is not declared",
        ),
        (
            "<a>&nope;</a>",
            "line 1: the entity `&nope;` is not declared",
        ),
        (
            "<a>&#xD800;</a>",
            "line 1: `&#xD800;` is not a character reference",
        ),
        ("<a>&amp</a>", "line 1: a reference is not closed with `;`"),
        (
            "<a><!-- open</a>",
            "line 1: a comment is not closed with `-->`",
        ),
        ("<a b=c/>", "line 1: expected a quoted value, found `c/>`"),
    ] {
        assert_eq!(parse(text).unwrap_err().to_string(), message, "{text}");
    }
}
