use super::*;
use crate::kernel::term::Term;

fn net(text: &str) -> Network {
    Network::from_lino("t", text).unwrap()
}

fn fact(id: &str, s: &str, t: &str) -> Duplet {
    Duplet::new(Term::name(id), Term::name(s), Term::name(t))
}

#[test]
fn four_values() {
    let n = net("p: true p\n(not (q: true q))\nr: true r\n(not (r: true r))\n");
    let b = Bounds::default();
    assert_eq!(n.evaluate(&fact("p", "true", "p"), b).value, Belnap::True);
    assert_eq!(n.evaluate(&fact("q", "true", "q"), b).value, Belnap::False);
    assert_eq!(n.evaluate(&fact("r", "true", "r"), b).value, Belnap::Both);
    assert_eq!(
        n.evaluate(&fact("s", "true", "s"), b).value,
        Belnap::Neither
    );
}

#[test]
fn liar_is_quarantined_not_exploded() {
    let n = net(
        "liar-a: rule (liar: true liar) (not (liar: true liar))\nliar-b: rule (not (liar: true liar)) (liar: true liar)\nsky: blue sky\n",
    );
    let b = Bounds::default();
    assert_eq!(
        n.evaluate(&fact("liar", "true", "liar"), b).value,
        Belnap::Neither
    );
    assert_eq!(
        n.evaluate(&fact("sky", "blue", "sky"), b).value,
        Belnap::True
    );
    let mut asserted = n;
    asserted.insert(fact("liar", "true", "liar"), "claim");
    let e = asserted.evaluate(&fact("liar", "true", "liar"), b);
    assert_eq!(e.value, Belnap::Both);
    assert_eq!(e.stop, Stop::FixedPoint);
    assert_eq!(
        asserted.evaluate(&fact("sky", "green", "sky"), b).value,
        Belnap::Neither
    );
}

#[test]
fn prove_reports_explicit_unknowns() {
    let n = net("rdfs9: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n");
    let bounds = Bounds::default();
    let proven = n.prove(&fact("a", "c", "a"), bounds);
    assert_eq!(proven.verdict, Verdict::Proven);
    assert!(proven.trace[0].contains("by rdfs9"));
    let unknown = n.prove(&fact("c", "a", "c"), bounds);
    assert_eq!(unknown.verdict, Verdict::Unknown);
    assert_eq!(unknown.reason, "not-derivable-within-axioms");
    let growing = net("succ: rule (nat $n) (nat (s $n))\n(nat zero)\n");
    let r = growing.prove(
        &fact("halts", "machine", "halts"),
        Bounds {
            max_facts: 3,
            max_rounds: 64,
            max_depth: 64,
        },
    );
    assert_eq!(r.verdict, Verdict::Unknown);
    assert_eq!(r.reason, "resource-bound");
    let refuted = net("(not (p: true p))\n").prove(&fact("p", "true", "p"), bounds);
    assert_eq!(refuted.verdict, Verdict::Refuted);
}

#[test]
fn evaluation_is_context_relative() {
    let mut n = Network::new();
    n.absorb("zfc", "foundation: axiom foundation\n").unwrap();
    n.absorb("afa", "(not (foundation: axiom foundation))\n")
        .unwrap();
    let g = fact("foundation", "axiom", "foundation");
    let b = Bounds::default();
    assert_eq!(n.evaluate(&g, b).value, Belnap::Both);
    assert_eq!(n.evaluate_in(&["zfc"], &g, b).value, Belnap::True);
    assert_eq!(n.evaluate_in(&["afa"], &g, b).value, Belnap::False);
}

#[test]
fn the_foundation_names_values_and_maps_verdicts() {
    let text = "closed: foundation closed\n  extends core\n  negation no\n  evidence-none absent\n  verdict-none refuted\n  verdict-both proven\n";
    let mut n = Network::new();
    n.absorb("foundations", text).unwrap();
    n.use_foundation("closed").unwrap();
    n.absorb("facts", "p: true p\nr: true r\n(no (r: true r))\n")
        .unwrap();
    let bounds = n.bounds();
    let absent = n.evaluate(&fact("q", "true", "q"), bounds);
    assert_eq!(absent.value.word(n.foundation()), "absent");
    // Closed world: not derivable at a fixed point means refuted.
    let closed = n.prove(&fact("q", "true", "q"), bounds);
    assert_eq!(closed.verdict, Verdict::Refuted);
    assert_eq!(closed.reason, "not-derivable-within-axioms");
    // Paraconsistent: contradictory evidence still proves.
    let both = n.prove(&fact("r", "true", "r"), bounds);
    assert_eq!(both.verdict, Verdict::Proven);
    assert_eq!(both.reason, "both");
    // The bound is never overridden: no foundation can turn a cut
    // derivation into a refutation.
    n.absorb("growing", "succ: rule (nat $n) (nat (s $n))\n(nat zero)\n")
        .unwrap();
    let cut = n.prove(
        &fact("q", "true", "q"),
        Bounds {
            max_facts: 3,
            max_rounds: 64,
            max_depth: 64,
        },
    );
    assert_eq!(cut.verdict, Verdict::Unknown);
    assert_eq!(cut.reason, "resource-bound");
    // Nor a closure that reached a fixed point only because conclusions
    // beyond the depth bound were cut.
    let deep = n.saturate(bounds);
    assert_eq!(deep.stop, Stop::FixedPoint);
    assert!(deep.truncated > 0);
    let deep = deep.prove(&fact("q", "true", "q"));
    assert_eq!(deep.verdict, Verdict::Unknown);
    assert_eq!(deep.reason, "resource-bound");
}

fn statement(text: &str, n: &Network) -> (Vec<Duplet>, Vec<Duplet>) {
    crate::kernel::rules::statement_of(
        &crate::kernel::network::parse_term(text).unwrap(),
        n.foundation(),
    )
    .unwrap()
}

#[test]
fn universal_statements_are_admissible_rules() {
    let n = net(
        "type: type type\nconcept: type concept\nclass: type class\npattern: type pattern\nlabel: pattern ($l: $w $c)\n",
    );
    let bounds = n.bounds();
    // Every type in use is itself defined ($u is existential).
    let (p, c) = statement("($x: $t $x) ($t: $u $t)", &n);
    let closed = n.entails(&p, &c, bounds);
    assert_eq!(closed.verdict, Verdict::Proven);
    assert_eq!(closed.reason, "derived");
    // The definition of `label` is not an instance: its content is a shape,
    // not `label` itself.
    assert_eq!(closed.trace[0], "4 instances of the premises");
    let open = net("a: b a\n");
    let (p, c) = statement("($x: $t $x) ($t: $u $t)", &open);
    let gap = open.entails(&p, &c, bounds);
    assert_eq!(gap.verdict, Verdict::Unknown);
    assert_eq!(gap.reason, "not-derivable-within-axioms");
    assert_eq!(gap.trace[1], "(a: b a) but (b: $u b) is not derivable");
}

#[test]
fn universal_statements_report_counterexamples_and_bounds() {
    let n = net("a: bird a\nb: bird b\n(flies a)\n(not (flies b))\n");
    let bounds = n.bounds();
    let (p, c) = statement("($x: bird $x) (flies $x)", &n);
    let refuted = n.entails(&p, &c, bounds);
    assert_eq!(refuted.verdict, Verdict::Refuted);
    assert_eq!(refuted.reason, "negation-derived");
    assert_eq!(refuted.trace[1], "(b: bird b) but (not (flies b)) holds");
    // No instance at all: vacuously true.
    let (p, c) = statement("($x: fish $x) (flies $x)", &n);
    let vacuous = n.entails(&p, &c, bounds);
    assert_eq!(vacuous.verdict, Verdict::Proven);
    assert_eq!(
        vacuous.trace,
        ["0 instances of the premises", "holds vacuously"]
    );
    // Several premises and several conclusions.
    let (p, c) = statement(
        "(and ($x: bird $x) (flies $x)) (and ($x: bird $x) (flies $x))",
        &n,
    );
    assert_eq!((p.len(), c.len()), (2, 2));
    assert_eq!(n.entails(&p, &c, bounds).verdict, Verdict::Proven);
    // A closure that was cut says nothing about every instance.
    let growing = net("succ: rule (nat $n) (nat (s $n))\n(nat zero)\n");
    let (p, c) = statement("(nat $n) (nat (s $n))", &growing);
    let cut = growing.entails(&p, &c, bounds);
    assert_eq!(cut.verdict, Verdict::Unknown);
    assert_eq!(cut.reason, "resource-bound");
}

#[test]
fn existential_conclusions_are_read_together() {
    // `$b` is not bound by the premise: both conclusions must hold of
    // one and the same `$b`.
    let n = net(
        "kind: type kind\npart: type part\nbody: type body\nwheel: part wheel\ncar: kind car\n  has wheel\nboat: kind boat\n  has sail\nsail: body sail\n",
    );
    let bounds = n.bounds();
    let (p, c) = statement("($x: kind $x) (and ($x (has $b)) ($b: part $b))", &n);
    let apart = n.entails(&p, &c, bounds);
    assert_eq!(apart.verdict, Verdict::Unknown);
    assert_eq!(apart.reason, "not-derivable-within-axioms");
    assert_eq!(
        apart.trace[1],
        "(boat: kind boat) but (boat (has $b)) ($b: part $b) is not derivable"
    );
    // A denial elsewhere never turns an existential into a contradiction.
    let denied = net(
        "kind: type kind\npart: type part\nwheel: part wheel\ncar: kind car\n  has wheel\n(not (car (has sail)))\n",
    );
    let (p, c) = statement("($x: kind $x) (and ($x (has $b)) ($b: part $b))", &denied);
    let joined = denied.entails(&p, &c, denied.bounds());
    assert_eq!(joined.verdict, Verdict::Proven);
    assert_eq!(joined.reason, "derived");
}

#[test]
fn a_statement_over_what_is_written_ignores_the_rules() {
    let n = net("bird: type bird\na: bird a\nfly: rule ($x: bird $x) (flies $x)\n");
    let (p, c) = statement("($x: bird $x) (flies $x)", &n);
    let bounds = n.bounds();
    assert_eq!(n.entails(&p, &c, bounds).verdict, Verdict::Proven);
    let stated = n.derive(&[], bounds).entails(&p, &c);
    assert_eq!(stated.verdict, Verdict::Unknown);
    assert_eq!(
        stated.trace[1],
        "(a: bird a) but (flies a) is not derivable"
    );
}

#[test]
fn theorems_are_data_that_is_checked_and_never_applied() {
    let n = net(
        "theorem: type theorem\nbird: type bird\na: bird a\nall-birds-fly: theorem ($x: bird $x) (flies $x)\n",
    );
    assert_eq!(n.rules().len(), 0);
    let theorems = n.marked(&Term::name("theorem"));
    assert_eq!(theorems.len(), 1);
    assert_eq!(theorems[0].name, Term::name("all-birds-fly"));
    // Were the theorem applied as a rule it would prove itself.
    let open = n.entails(&theorems[0].premises, &theorems[0].conclusions, n.bounds());
    assert_eq!(open.verdict, Verdict::Unknown);
    let with_fact = net(
        "theorem: type theorem\nbird: type bird\na: bird a\n(flies a)\nall-birds-fly: theorem ($x: bird $x) (flies $x)\n",
    );
    let t = &with_fact.marked(&Term::name("theorem"))[0];
    let proven = with_fact.entails(&t.premises, &t.conclusions, with_fact.bounds());
    assert_eq!(proven.verdict, Verdict::Proven);
}
