use super::*;

#[test]
fn display_round_trip_shapes() {
    let d = Duplet::new(
        Term::name("rule"),
        Term::pair(
            Term::name("a"),
            Term::link(Term::name("x"), Term::name("y"), Term::name("x")),
        ),
        Term::name("b c"),
    );
    assert_eq!(d.to_string(), "rule: (a (x: y x)) 'b c'");
    assert_eq!(Duplet::point("type").to_string(), "type: type type");
    let anon = Term::pair(Term::name("a"), Term::name("b")).to_duplet();
    assert!(anon.is_anonymous());
    assert_eq!(anon.to_string(), "(a b)");
}

/// A description `(x (p o))` shows its property three times: in its id,
/// as its target, and wherever the link is copied. It holds it once.
#[test]
fn a_copy_of_a_term_shares_its_parts() {
    let said = Term::pair(Term::name("p"), Term::name("a long object"));
    let described = Term::pair(Term::name("x"), said).to_duplet();
    let (Term::Pair(_, in_id), Term::Pair(property, object)) = (&described.id, &described.target)
    else {
        panic!("a description is a pair of a subject and a pair");
    };
    let Term::Pair(id_property, id_object) = &**in_id else {
        panic!("the id of a description ends in its property");
    };
    assert!(Arc::ptr_eq(property, id_property) && Arc::ptr_eq(object, id_object));
    let copy = described.clone();
    let (Term::Pair(_, copied), Term::Pair(_, original)) = (&copy.id, &described.id) else {
        panic!("a copy has the shape of what it copies");
    };
    assert!(Arc::ptr_eq(copied, original));
    assert_eq!(copy, described);
}

#[test]
fn variables_and_groundness() {
    let v = Term::name("$x");
    assert!(v.is_variable());
    assert!(!v.is_ground());
    let d = Duplet::new(v, Term::name("a"), Term::name("b"));
    assert!(!d.is_ground());
    assert!(Duplet::point("a").is_ground());
}

#[test]
fn compound_ids_are_normalised_to_lists() {
    let d = Duplet::new(
        Term::pair(Term::name("s"), Term::name("zero")),
        Term::name("nat"),
        Term::pair(Term::name("s"), Term::name("zero")),
    )
    .normalized();
    assert!(d.is_anonymous());
    // Written as the list that names it: `((s zero) (nat (s zero)))`.
    assert_eq!(d.to_string(), "(s zero (nat (s zero)))");
    assert_eq!(Duplet::point("a").normalized(), Duplet::point("a"));
}

#[test]
fn flatten_and_depth() {
    let list = Term::pair(
        Term::pair(Term::name("a"), Term::name("b")),
        Term::name("c"),
    );
    let items: Vec<String> = list
        .flatten_list()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(items, ["a", "b", "c"]);
    assert_eq!(list.depth(), 2);
    assert_eq!(list.to_string(), "(a b c)");
    assert_eq!(list.head(), &Term::name("a"));
    let tail_nested = Term::pair(
        Term::name("a"),
        Term::pair(Term::name("b"), Term::name("c")),
    );
    assert_eq!(tail_nested.to_string(), "(a (b c))");
    assert_eq!(tail_nested.flatten_list().len(), 2);
}
