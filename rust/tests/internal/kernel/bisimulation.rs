use super::*;

fn net(text: &str) -> Network {
    Network::from_lino("t", text).unwrap()
}

#[test]
fn self_loops_are_bisimilar_structurally_but_not_by_name() {
    let n = net("type: type type\nlink: link link\n");
    let p = Partition::refine(&n, Mode::Structural);
    assert_eq!(p.class_count(), 1);
    assert_eq!(
        p.equivalent(&n, &Term::name("type"), &Term::name("link"))
            .verdict,
        Verdict::Proven
    );
    let named = Partition::refine(&n, Mode::Named);
    assert_eq!(named.class_count(), 2);
    let proof = named.equivalent(&n, &Term::name("type"), &Term::name("link"));
    assert_eq!(proof.verdict, Verdict::Refuted);
    assert!(proof.trace[0].contains("round 0"));
}

#[test]
fn cycles_of_different_shape_are_distinguished_with_witness() {
    let n = net("a: b a\nb: a b\nc: c c\nd: e d\n");
    let p = Partition::refine(&n, Mode::Structural);
    assert_eq!(
        p.equivalent(&n, &Term::name("a"), &Term::name("c")).verdict,
        Verdict::Proven
    );
    let proof = p.equivalent(&n, &Term::name("d"), &Term::name("c"));
    assert_eq!(proof.verdict, Verdict::Refuted);
    assert!(proof
        .trace
        .iter()
        .any(|l| l.contains("no bisimilar counterpart")));
    assert_eq!(
        p.equivalent(&n, &Term::name("zzz"), &Term::name("c"))
            .verdict,
        Verdict::Unknown
    );
}

/// What describes a description tells two links apart as much as the
/// description does: the move leads to the describing link, not only to
/// the property it names.
#[test]
fn the_description_of_a_description_distinguishes() {
    let same = "a: t a\n  p o\n    since 2020\nb: t b\n  p o\n    since 2020\nt: t t\n";
    let n = net(same);
    let p = Partition::refine(&n, Mode::Structural);
    let verdict =
        |p: &Partition, n: &Network| p.equivalent(n, &Term::name("a"), &Term::name("b")).verdict;
    assert_eq!(verdict(&p, &n), Verdict::Proven);
    for other in [
        "a: t a\n  p o\n    since 2020\nb: t b\n  p o\nt: t t\n",
        "a: t a\n  p o\n    since (x (y z))\nb: t b\n  p o\n    since 2020\nt: t t\n",
    ] {
        let n = net(other);
        let p = Partition::refine(&n, Mode::Structural);
        assert_eq!(verdict(&p, &n), Verdict::Refuted, "{other}");
    }
}

#[test]
fn renaming_preserves_structural_hash_only() {
    let a = net("type: type type\nconcept: type concept\nterm: type term\n");
    let b = net("тип: тип тип\nпонятие: тип понятие\nтермин: тип термин\n");
    assert!(a.bisimilar(&b, Mode::Structural));
    assert!(!a.bisimilar(&b, Mode::Named));
    assert_eq!(a.canonical_hash(Mode::Named).len(), 64);
    let p = Partition::refine(&a, Mode::Structural);
    let canon = p.canonical_lino(&a);
    assert!(canon.starts_with("h."));
    assert_eq!(
        canon,
        Partition::refine(&b, Mode::Structural).canonical_lino(&b)
    );
}

#[test]
fn order_independence_and_stability() {
    let a = net("x: a b\ny: c d\na: a a\nb: b b\nc: c c\nd: d d\n");
    let b = net("d: d d\ny: c d\nc: c c\nb: b b\nx: a b\na: a a\n");
    assert_eq!(a.canonical_hash(Mode::Named), b.canonical_hash(Mode::Named));
    assert!(Partition::refine(&a, Mode::Structural).rounds() <= a.terms().len() + 1);
}
