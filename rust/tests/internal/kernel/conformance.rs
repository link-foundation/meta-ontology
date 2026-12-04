use super::*;

const SUITE: &str = "case self-loops\n  given k\n    a: a a\n    b: b b\n  expect (equivalent a b) proven\n  expect (equivalent a b named) refuted\n  expect (count k) 2\n  expect (count) 2\ncase rules\n  given t\n    rdfs9: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\n    a: b a\n    b: c b\n  expect (prove (a: c a)) proven\n  expect (prove (c: a c)) unknown\n  expect (reason (c: a c)) not-derivable-within-axioms\n  expect (is-a a c) true\n  expect (derived) 1\n";

#[test]
fn parses_and_runs() {
    let report = run_document("t", SUITE, &Network::new()).unwrap();
    assert!(report.ok(), "{}", report.summary());
    assert_eq!(report.cases.len(), 2);
    assert_eq!(report.passed(), 9);
}

#[test]
fn reports_failures_and_includes() {
    let base = Network::from_lino("theory", "set: type set\n").unwrap();
    let text = "case inc\n  include theory\n  given more\n    (not (x: y x))\n  expect (count) 2\n  expect (count theory) 1\n  expect (value (x: y x)) true\n  expect (contains (set: type set)) true\n";
    let report = run_document("t", text, &base).unwrap();
    assert_eq!(report.passed(), 3);
    assert_eq!(report.failed(), 1);
    assert!(report.summary().contains("expected true got false"));
    assert!(matches!(
        run_document("t", "case x\n  include nope\n", &base),
        Err(KernelError::NotFound(_))
    ));
    assert!(matches!(
        run_document("t", "a: b c\n", &base),
        Err(KernelError::Invalid(_))
    ));
}

#[test]
fn the_retired_colon_spelling_is_explained() {
    let err = run_document("t", "case: x\n  expect: (count) 0\n", &Network::new()).unwrap_err();
    assert!(err.to_string().contains("write `case ...`"), "{err}");
}

#[test]
fn merge_and_render_queries() {
    let text = "case m\n  given policy\n    exclusive\n      foundation anti-foundation\n    ru: lexicon ru\n    ru.set: множество set\n    ru.type: тип type\n  given zfc\n    set: type set\n    foundation: axiom foundation\n  given afa\n    set: type set\n    anti-foundation: axiom anti-foundation\n  expect (merge-conflicts zfc afa) 1\n  expect (merge-contains zfc afa (zfc.foundation: axiom zfc.foundation)) true\n  expect (merge-contains zfc afa (set: type set)) true\n  expect (render ru (set: type set)) (множество: тип множество)\n  expect (lossless ru zfc) true\n  expect (missing ru zfc) 2\n  expect (same-shape zfc afa) true\n";
    let report = run_document("t", text, &Network::new()).unwrap();
    assert!(report.ok(), "{}", report.summary());
}

#[test]
fn every_listed_query_kind_is_answered() {
    let net = Network::from_lino("t", "a: a a\n").unwrap();
    for kind in QUERIES {
        // Without its arguments a known kind complains about them (or
        // answers); only an unknown kind is rejected by name.
        let outcome = answer_bounded(&net, &Term::name(kind), net.bounds(), &mut None);
        if let Err(e) = outcome {
            assert!(!e.to_string().contains("unknown query kind"), "{kind}: {e}");
        }
    }
    let err = answer_bounded(&net, &Term::name("nope"), net.bounds(), &mut None).unwrap_err();
    assert!(err.to_string().contains("unknown query kind `nope`"));
}

#[test]
fn a_case_selects_and_declares_its_foundation() {
    let text = "case closed-world\n  given foundations\n    closed: foundation closed\n      extends core\n      negation no\n      evidence-none absent\n      verdict-none refuted\n  expect (foundation) core\n  expect (prove (q: true q)) unknown\ncase closed-world-selected\n  given foundations\n    closed: foundation closed\n      extends core\n      negation no\n      evidence-none absent\n      verdict-none refuted\n  foundation closed\n  given facts\n    p: true p\n    (no (r: true r))\n  expect (foundation) closed\n  expect (word negation) no\n  expect (status negation) user-overridden\n  expect (status rule) host-seed\n  expect (value (q: true q)) absent\n  expect (prove (q: true q)) refuted\n  expect (reason (q: true q)) not-derivable-within-axioms\n  expect (prove (r: true r)) refuted\n  expect (reason (r: true r)) negation-derived\n  expect (prove (p: true p)) proven\n";
    let report = run_document("t", text, &Network::new()).unwrap();
    assert!(report.ok(), "{}", report.summary());
    let err = run_document("t", "case x\n  foundation nope\n", &Network::new()).unwrap_err();
    assert!(err.to_string().contains("is not declared"), "{err}");
}

#[test]
fn statements_nest_under_given_statements() {
    // A line indented under a definition describes the defined link: the
    // additional parent `b x` is the anonymous link `(x (b x))`, and the
    // definition of `x` stays the one link `x: a x`.
    let text = "case nested\n  given k\n    x: a x\n      b x\n  expect (count) 2\n  expect (contains (x (b x))) true\n  expect (contains (x: a x)) true\n  expect (is-a x a) true\n  expect (is-a x b) true\n  expect (reads 'x: (a x) and (b x)') 2\n  expect (reads 'x: (a x) and b') invalid\n  expect (reads-as 'x: a x' k) false\n";
    let report = run_document("t", text, &Network::new()).unwrap();
    assert!(report.ok(), "{}", report.summary());
}
