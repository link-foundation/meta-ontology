use super::*;

#[test]
fn any_name_reads_back_from_what_is_written() {
    let names = [
        "plain",
        "has space",
        "12:30",
        "http://www.w3.org/2000/01/rdf-schema#Class",
        "#release",
        "it's",
        "say \"hi\"",
        "both ' and \"",
        "(parenthesised)",
        "two\nlines",
        "tab\there",
        "",
        "ünïcödé — 日本語",
        "back\\slash",
        "`tick`",
    ];
    for name in names {
        let d = Duplet::new(
            Term::name("id"),
            Term::name(name),
            Term::pair(Term::name("type"), Term::name(name)),
        );
        let net = Network::from_lino("t", &format!("{d}\n")).unwrap();
        assert!(net.contains(&d), "{name:?} written as {d}");
        let again = Network::from_lino("t", &net.to_lino()).unwrap();
        assert!(
            again.contains(&d),
            "{name:?} serialised as {}",
            net.to_lino()
        );
    }
}

#[test]
fn desugars_every_shape_into_duplets() {
    let net = Network::from_lino(
        "t",
        "type: type type\nx: a b c\n(a b)\nsolo\nu: v\nr: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\nu\n  p o\n",
    )
    .unwrap();
    let lines: Vec<String> = net.facts().iter().map(|f| f.duplet.to_string()).collect();
    assert_eq!(
        lines,
        [
            "type: type type",
            "x: a b c",
            "(a b)",
            // A name alone only refers; it is not a link.
            "u: v v",
            "r: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)",
            "(u (p o))",
        ]
    );
    assert_eq!(net.len(), 6);
    assert!(net.facts().iter().all(|f| &*f.context == "t"));
}

#[test]
fn blank_lines_and_crlf_are_tolerated() {
    let net = Network::from_lino("t", "a: b c\r\n\r\nd: e f\n\n").unwrap();
    assert_eq!(net.len(), 2);
}

#[test]
fn duplicates_are_idempotent_per_context() {
    let mut net = Network::new();
    assert!(net.insert(Duplet::point("a"), "x"));
    assert!(!net.insert(Duplet::point("a"), "x"));
    assert!(net.insert(Duplet::point("a"), "y"));
    assert_eq!(net.len(), 2);
    assert_eq!(net.contexts(), ["x", "y"]);
    assert_eq!(net.restrict(&["y"]).len(), 1);
}

#[test]
fn indexes_answer_by_position() {
    let net = Network::from_lino(
        "t",
        "child: parent-a child\n  parent-b child\n  label a child\n",
    )
    .unwrap();
    let child = Term::name("child");
    assert_eq!(net.with_id(&child).count(), 1);
    assert_eq!(net.with_target(&child).count(), 1);
    assert_eq!(net.with_source(&Term::name("parent-a")).count(), 1);
    // The descriptions of a link are found from it and by property.
    assert_eq!(net.with_source(&child).count(), 2);
    assert_eq!(net.with_property(&Term::name("parent-b")).count(), 1);
    assert_eq!(net.with_property(&Term::name("label")).count(), 1);
    assert_eq!(net.names().len(), 5);
}

#[test]
fn sorted_lino_is_order_independent() {
    let a = Network::from_lino("t", "b: b b\na: a a\n").unwrap();
    let b = Network::from_lino("t", "a: a a\nb: b b\n").unwrap();
    assert_eq!(a.to_sorted_lino(), b.to_sorted_lino());
    assert_ne!(a.to_lino(), b.to_lino());
}
