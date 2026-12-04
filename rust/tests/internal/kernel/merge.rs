use super::*;
use crate::kernel::network::{lint, parse_duplet};

fn inputs() -> Vec<(String, Network)> {
    vec![
        (
            "zfc".into(),
            Network::from_lino("zfc", "set: type set\nfoundation: axiom foundation\nextensionality: axiom extensionality\n").unwrap(),
        ),
        (
            "afa".into(),
            Network::from_lino("afa", "set: type set\nanti-foundation: axiom anti-foundation\nextensionality: axiom extensionality\n").unwrap(),
        ),
    ]
}

#[test]
fn isolates_exclusive_axioms_and_keeps_provenance() {
    let policy = Policy::from_network(
        &Network::from_lino("p", "exclusive\n  foundation anti-foundation\n").unwrap(),
    );
    let m = merge(&inputs(), &policy);
    assert_eq!(m.conflicts.len(), 1);
    assert_eq!(m.conflicts[0].kind, "exclusive");
    let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
    assert!(has("zfc.foundation: axiom zfc.foundation"));
    assert!(has("afa.anti-foundation: axiom afa.anti-foundation"));
    assert!(has("set: type set"));
    assert!(has("((set: type set)) (provenance zfc)"));
    assert!(has("((set: type set)) (provenance afa)"));
    assert!(has("zfc.foundation (isolated zfc)"));
    assert!(has("afa.anti-foundation (conflict zfc.foundation)"));
    assert!(!has("foundation: axiom foundation"));
    // One definition per name in the serialised result.
    let lino = m.network.to_lino();
    assert_eq!(lint("merged", &lino).unwrap(), Vec::new());
    assert_eq!(
        Network::from_lino("merged", &lino).unwrap().duplets(),
        m.network.duplets()
    );
    let idx = provenance_index(&m.network);
    assert_eq!(idx["zfc"].len(), 3);
    assert_eq!(idx["afa"].len(), 3);
}

#[test]
fn a_policy_written_as_a_definition_is_refused() {
    let described = "exclusive: role.word exclusive\nexclusive\n  a b\nfunctional\n  p\n";
    let policy = Policy::read(&Network::from_lino("policy", described).unwrap()).unwrap();
    assert_eq!(policy.exclusive, [("a".to_owned(), "b".to_owned())]);
    assert_eq!(policy.functional, ["p"]);
    for (defined, word, body) in [
        ("exclusive: a b\n", "exclusive", "a b"),
        ("functional: p q\n", "functional", "p q"),
    ] {
        let net = Network::from_lino("policy", defined).unwrap();
        // Read loosely it is no policy at all, which is why it is refused.
        assert_eq!(Policy::from_network(&net), Policy::default());
        let error = Policy::read(&net).unwrap_err().to_string();
        assert!(
            error.contains(&format!("defines the policy word `{word}`")),
            "{error}"
        );
        assert!(
            error.contains(&format!("`{word}` with `{body}` indented under it")),
            "{error}"
        );
    }
}

#[test]
fn deterministic_and_functional_conflicts() {
    let policy = Policy::from_network(&Network::from_lino("p", "functional\n  capital\n").unwrap());
    let a = (
        "a".to_owned(),
        Network::from_lino("a", "france\n  capital paris\n").unwrap(),
    );
    let b = (
        "b".to_owned(),
        Network::from_lino("b", "france\n  capital lyon\nspain\n  capital madrid\n").unwrap(),
    );
    let m1 = merge(&[a.clone(), b.clone()], &policy);
    let m2 = merge(&[a, b], &policy);
    assert_eq!(m1.network.to_lino(), m2.network.to_lino());
    assert_eq!(m1.conflicts.len(), 1);
    assert_eq!(m1.conflicts[0].kind, "functional");
    let has = |text: &str| m1.network.contains(&parse_duplet(text).unwrap());
    assert!(has("france (a.capital paris)"));
    assert!(has("france (b.capital lyon)"));
    assert!(has("spain (capital madrid)"));
    let none = merge(&inputs(), &Policy::default());
    assert_eq!(none.conflicts, Vec::new());
    assert_eq!(none.network.contexts(), ["zfc+afa", "provenance"]);
}

/// What describes an isolated link follows it: the description of a
/// description, and every other mention the context makes of the name.
#[test]
fn what_describes_an_isolated_link_follows_it() {
    let read = |name: &str, text: &str| (name.to_owned(), Network::from_lino(name, text).unwrap());
    let policy = Policy::from_network(&Network::from_lino("p", "functional\n  age\n").unwrap());
    let first = read(
        "a",
        "bob\n  age 5\n    since 2020\n      checked yes\n  small\n",
    );
    let second = read("b", "bob\n  age 6\n    since 2021\n");
    let m = merge(&[first, second], &policy);
    let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
    assert!(has("bob (a.age 5)") && has("bob (b.age 6)"));
    assert!(has("(bob (a.age 5)) (since 2020)"));
    assert!(has("((bob (a.age 5)) (since 2020)) (checked yes)"));
    assert!(has("(bob (b.age 6)) (since 2021)"));
    assert!(!has("(bob (age 5)) (since 2020)"));
    assert!(has("bob small"));
    assert!(has("a.age (isolated a)") && !has("a.since (isolated a)"));
    assert_eq!(m.isolated.len(), 5);

    let policy =
        Policy::from_network(&Network::from_lino("p", "exclusive\n  foundation anti\n").unwrap());
    let first = read(
        "z",
        "foundation: axiom foundation\n  label well founded\n    lang en\nother\n  uses foundation\n",
    );
    let second = read("y", "anti: axiom anti\nthird\n  uses foundation\n");
    let m = merge(&[first, second], &policy);
    let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
    assert!(has("z.foundation: axiom z.foundation"));
    assert!(has("z.foundation (label well founded)"));
    assert!(has("(z.foundation (label well founded)) (lang en)"));
    assert!(has("other (uses z.foundation)"));
    // Another context that says the word is not the one that defined it.
    assert!(has("third (uses foundation)"));
    let lino = m.network.to_lino();
    assert_eq!(
        Network::from_lino("merged", &lino).unwrap().duplets(),
        m.network.duplets()
    );
}

#[test]
fn the_foundation_names_the_policy_and_the_records() {
    let registry = "ru: foundation ru\n  extends core\n  exclusive несовместимо\n  provenance происхождение\n  isolated изолировано\n  conflict конфликт\n";
    let mut policy_net = Network::from_lino("foundations", registry).unwrap();
    policy_net.use_foundation("ru").unwrap();
    policy_net
        .absorb("p", "несовместимо\n  foundation anti-foundation\n")
        .unwrap();
    let policy = Policy::from_network(&policy_net);
    assert_eq!(policy.exclusive.len(), 1);
    let ru = policy_net.foundation_handle();
    let inputs: Vec<(String, Network)> = inputs()
        .into_iter()
        .map(|(name, mut net)| {
            net.set_foundation(ru.clone());
            (name, net)
        })
        .collect();
    let m = merge(&inputs, &policy);
    assert_eq!(m.conflicts.len(), 1);
    let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
    assert!(has("((set: type set)) (происхождение zfc)"));
    assert!(has("zfc.foundation (изолировано zfc)"));
    assert!(has("afa.anti-foundation (конфликт zfc.foundation)"));
    assert_eq!(m.network.contexts(), ["zfc+afa", "происхождение"]);
    assert_eq!(provenance_index(&m.network)["zfc"].len(), 3);
}

#[test]
fn conflict_detection_scales_with_the_input_not_its_square() {
    // 20 000 facts per side and one real conflict: an all-pairs scan
    // would compare 400 million pairs.
    let mut a = Network::new();
    let mut b = Network::new();
    for k in 0..20_000 {
        let name = Term::name(format!("n{k}"));
        a.insert(
            Duplet::new(name.clone(), Term::name("type"), name.clone()),
            "a",
        );
        b.insert(Duplet::new(name.clone(), Term::name("kind"), name), "b");
    }
    a.insert(parse_duplet("france (capital paris)").unwrap(), "a");
    b.insert(parse_duplet("france (capital lyon)").unwrap(), "b");
    let policy = Policy {
        exclusive: Vec::new(),
        functional: vec!["capital".to_owned()],
    };
    let m = merge(&[("a".to_owned(), a), ("b".to_owned(), b)], &policy);
    assert_eq!(m.conflicts.len(), 1);
    assert_eq!(m.isolated.len(), 2);
}
