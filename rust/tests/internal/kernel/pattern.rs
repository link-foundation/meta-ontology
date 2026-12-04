use super::*;

fn net(text: &str) -> Network {
    Network::from_lino("t", text).unwrap()
}

#[test]
fn unification_binds_consistently() {
    let p = Duplet::new(Term::name("$x"), Term::name("$c"), Term::name("$x"));
    let mut s = Substitution::new();
    assert!(unify_duplet(
        &p,
        &Duplet::new(Term::name("a"), Term::name("t"), Term::name("a")),
        &mut s
    ));
    assert_eq!(s["$x"], Term::name("a"));
    let mut s2 = Substitution::new();
    assert!(!unify_duplet(
        &p,
        &Duplet::new(Term::name("a"), Term::name("t"), Term::name("b")),
        &mut s2
    ));
}

#[test]
fn a_link_pattern_meets_an_anonymous_link_nested() {
    // `(flies b)` is the link whose id is its own structure; nested
    // under `not` it is that same pair, and `($i: $s $t)` meets it.
    let n = net("a: bird a\n(flies b)\n(not (flies b))\n(not (a: bird a))\n");
    let parse = |text| crate::kernel::network::parse_duplet(text).unwrap();
    let both = [parse("$i: $s $t"), parse("not ($i: $s $t)")];
    let found = n.query(&both);
    assert_eq!(found.len(), 2);
    let ids: Vec<String> = found.iter().map(|s| s["$i"].to_string()).collect();
    assert!(ids.contains(&"a".to_owned()));
    assert!(ids.contains(&"(flies b)".to_owned()));
    // Substituting gives the anonymous link back in its one spelling.
    let anonymous = found.iter().find(|s| s["$i"] != Term::name("a")).unwrap();
    assert_eq!(
        apply_duplet(&both[1], anonymous).to_string(),
        "(not (flies b))"
    );
}

#[test]
fn conjunctive_query_joins_on_shared_variables() {
    let n = net("a: t a\nb: a b\nt: type t\n");
    let patterns = [
        Duplet::new(Term::name("$x"), Term::name("$c"), Term::name("$x")),
        Duplet::new(Term::name("$c"), Term::name("$d"), Term::name("$c")),
    ];
    let results = n.query(&patterns);
    let pairs: Vec<(String, String)> = results
        .iter()
        .map(|s| (s["$x"].to_string(), s["$d"].to_string()))
        .collect();
    assert!(pairs.contains(&("b".into(), "t".into())));
    assert!(pairs.contains(&("a".into(), "type".into())));
}

#[test]
fn multiple_inheritance_and_cyclic_closure() {
    // The main parent is the definition; a further parent describes
    // the link. The issue's two-definition form reads the same way.
    let n = net(
        "type: type type\nconcept: type concept\nchild: parent-a child\n  parent-b child\n  label a child\nparent-a: concept parent-a\nparent-b: concept parent-b\n",
    );
    let child = Term::name("child");
    assert_eq!(n.types_of(&child).len(), 2);
    let twice = net("child:\n  and\n    parent-a child\n    parent-b child\n");
    assert_eq!(twice.types_of(&child), n.types_of(&child));
    assert_eq!(
        n.instances_of(&Term::name("parent-b")),
        twice.instances_of(&Term::name("parent-b"))
    );
    let sup = n.supertypes(&child);
    assert!(sup.contains(&Term::name("type")));
    assert!(n.is_a(&child, &Term::name("concept")));
    assert!(n.is_a(&Term::name("type"), &Term::name("type")));
    assert_eq!(n.instances_of(&Term::name("concept")).len(), 2);
}

#[test]
fn pattern_types_match_by_shape() {
    let n = net("self-loop: pattern ($x: $y $x)\nq: t q\nz: a b\n");
    assert!(n.conforms(&Term::name("q"), &Term::name("self-loop")));
    assert!(!n.conforms(&Term::name("z"), &Term::name("self-loop")));
}
