use super::*;

fn net(text: &str) -> Network {
    Network::from_lino("t", text).unwrap()
}

#[test]
fn transitivity_rule_reaches_fixed_point_on_cycles() {
    let n = net("rdfs9: rule (($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\nc: a c\n");
    let d = n.saturate(Bounds::default());
    assert_eq!(d.stop, Stop::FixedPoint);
    assert!(d.holds(&Duplet::new(
        Term::name("a"),
        Term::name("c"),
        Term::name("a")
    )));
    assert!(d.holds(&Duplet::new(
        Term::name("a"),
        Term::name("a"),
        Term::name("a")
    )));
    let chain = d.explain(&Duplet::new(
        Term::name("a"),
        Term::name("c"),
        Term::name("a"),
    ));
    assert_ne!(chain.len(), 0);
}

/// A side of a rule is a link. Plain names state nothing, so a link
/// from the rule word to two of them is no rule and derives nothing.
#[test]
fn a_rule_of_plain_names_is_no_rule() {
    for text in [
        "r: rule a b\n",
        "r: rule a (b: c b)\n",
        "r: rule (a: c a) b\n",
    ] {
        let n = net(&format!("a: a a\nb: b b\n{text}"));
        assert!(n.rules().is_empty(), "{text}");
        assert!(n.saturate(Bounds::default()).steps.is_empty(), "{text}");
    }
    assert_eq!(net("r: rule (a: c a) (b: c b)\n").rules().len(), 1);
}

#[test]
fn unbounded_growth_stops_at_bound() {
    let n = net("succ: rule (nat $n) (nat (s $n))\n(nat zero)\n");
    let d = n.saturate(Bounds {
        max_facts: 5,
        max_rounds: 64,
        max_depth: 64,
    });
    assert!(matches!(d.stop, Stop::Bound { .. }));
    assert_eq!(d.steps.len(), 5);
    let shallow = n.saturate(Bounds::default());
    assert_eq!(shallow.stop, Stop::FixedPoint);
    assert_eq!(shallow.steps.len(), Bounds::default().max_depth - 1);
}

#[test]
fn negative_premises_and_conclusions() {
    let n = net("r: rule ($x: dead $x) (not ($x: alive $x))\nbob: dead bob\n");
    let d = n.saturate(Bounds::default());
    let alive = Duplet::new(Term::name("bob"), Term::name("alive"), Term::name("bob"));
    let core = Foundation::core();
    assert!(d.holds(&negation(&alive, &core)));
    let patterns = patterns_of(
        &Term::pair(
            Term::name("not"),
            Term::link(Term::name("$x"), Term::name("alive"), Term::name("$x")),
        ),
        &core,
    );
    assert_eq!(patterns.len(), 1);
    let listed = patterns_of(
        &Term::pair(
            Term::pair(
                Term::name("and"),
                Term::link(Term::name("$x"), Term::name("a"), Term::name("$x")),
            ),
            Term::pair(Term::name("nat"), Term::name("$n")),
        ),
        &core,
    );
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].source, Term::name("nat"));
    assert_ne!(d.solutions(&patterns[0]).len(), 0);
}
