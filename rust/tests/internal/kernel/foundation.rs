use super::*;

#[test]
fn the_default_is_the_host_seed() {
    let core = Foundation::core();
    assert_eq!(core.name(), "core");
    assert_eq!(core.word(role::CONJUNCTION), "and");
    assert_eq!(core.word(role::NEGATION), "not");
    assert_eq!(core.try_word(role::NEGATION), Some("not"));
    assert_eq!(core.try_word("no-such-role"), None);
    assert_eq!(core.bounds(), [10_000, 64, 16]);
    assert_eq!(
        core.verdicts(),
        [
            Verdict::Proven,
            Verdict::Refuted,
            Verdict::Unknown,
            Verdict::Unknown
        ]
    );
    assert!(core.is_seed());
    assert!(core.bindings().iter().all(|b| b.status == Status::HostSeed));
    let empty = Network::new();
    assert_eq!(Foundation::resolve("core", &empty).unwrap(), *core);
    assert_eq!(Foundation::registered(&empty), ["core"]);
}

#[test]
fn the_seed_declaration_resolves_back_to_the_seed() {
    let seed = Foundation::seed();
    let net = Network::from_lino("f", &seed.to_lino()).unwrap();
    let resolved = Foundation::resolve("core", &net).unwrap();
    assert!(resolved.is_seed());
    assert!(resolved
        .bindings()
        .iter()
        .all(|b| b.status == Status::LinksDefined && b.defined_by == "core"));
}

#[test]
fn foundations_extend_and_override() {
    let net = Network::from_lino(
        "f",
        "closed-world: foundation closed-world\n  extends core\n  evidence-none false\n  verdict-none refuted\nstrict: foundation strict\n  extends closed-world\n  max-rounds 8\n",
    )
    .unwrap();
    let strict = Foundation::resolve("strict", &net).unwrap();
    assert_eq!(strict.lineage(), ["strict", "closed-world", "core"]);
    assert_eq!(strict.word(role::EVIDENCE_NONE), "false");
    assert_eq!(strict.verdicts()[3], Verdict::Refuted);
    assert_eq!(strict.bounds(), [10_000, 8, 16]);
    assert!(!strict.is_seed());
    let by = |role: &str| {
        let b = strict.bindings().iter().find(|b| b.role == role).unwrap();
        (b.defined_by.clone(), b.status)
    };
    assert_eq!(
        by(role::EVIDENCE_NONE),
        ("closed-world".to_owned(), Status::UserOverridden)
    );
    assert_eq!(
        by(role::MAX_ROUNDS),
        ("strict".to_owned(), Status::UserOverridden)
    );
    assert_eq!(by(role::RULE), ("host".to_owned(), Status::HostSeed));
    assert_eq!(
        Foundation::registered(&net),
        ["closed-world", "core", "strict"]
    );
    let report = strict.report(&[&net]);
    assert!(report.starts_with("foundation strict\nlineage strict closed-world core\n"));
    assert!(report.contains("capability kernel.store host-primitive\n"));
    assert!(report.contains("role max-rounds bound 8 user-overridden strict\n"));
}

#[test]
fn the_default_itself_is_redefinable() {
    let net = Network::from_lino("f", "core: foundation core\n  max-depth 4\n").unwrap();
    let core = Foundation::resolve("core", &net).unwrap();
    assert_eq!(core.bounds(), [10_000, 64, 4]);
    assert_eq!(core.lineage(), ["core"]);
}

#[test]
fn cyclic_inheritance_terminates() {
    let net = Network::from_lino(
        "f",
        "a: foundation a\n  extends b\n  negation no\nb: foundation b\n  extends a\n  rule law\n",
    )
    .unwrap();
    let a = Foundation::resolve("a", &net).unwrap();
    assert_eq!(a.word(role::NEGATION), "no");
    assert_eq!(a.word(role::RULE), "law");
    assert_eq!(a.lineage(), ["a", "b", "core"]);
}

#[test]
fn broken_declarations_are_explicit_errors() {
    let net = Network::from_lino(
        "f",
        "typo: foundation typo\n  negatoin no\nbad-bound: foundation bad-bound\n  max-facts many\nbad-verdict: foundation bad-verdict\n  verdict-for maybe\nsame: foundation same\n  disjunction and\norphan: foundation orphan\n  extends nowhere\n",
    )
    .unwrap();
    let err = |name: &str| Foundation::resolve(name, &net).unwrap_err().to_string();
    assert!(err("missing").contains("foundation `missing` is not declared"));
    assert!(err("missing").contains("known foundations: bad-bound, bad-verdict, core"));
    assert!(err("typo").contains("unknown role `negatoin`"));
    assert!(err("bad-bound").contains("not a positive whole number"));
    assert!(err("bad-verdict").contains("verdicts are proven, refuted and unknown"));
    assert!(err("same").contains("same word `and`"));
    assert!(err("orphan").contains("foundation `nowhere` is not declared"));
    let twice = Network::from_lino("f", "old: foundation old\nold: negation no\n").unwrap();
    let message = Foundation::resolve("old", &twice).unwrap_err().to_string();
    assert!(message.contains("defined a second time as `old: negation no`"));
    assert!(message.contains("write `negation no` on an indented line under it"));
    let word = Network::from_lino("f", "odd: foundation odd\n  strange\n").unwrap();
    let message = Foundation::resolve("odd", &word).unwrap_err().to_string();
    assert!(message.contains("described by `strange`, which is not a binding"));
}

#[test]
fn renaming_keeps_bounds_and_verdicts() {
    let core = Foundation::seed();
    let ru = core.map_names(&|n| match n {
        "and" => "и".to_owned(),
        "rule" => "правило".to_owned(),
        other => other.to_owned(),
    });
    assert_eq!(ru.word(role::CONJUNCTION), "и");
    assert_eq!(ru.word(role::RULE), "правило");
    assert_eq!(ru.bounds(), core.bounds());
    assert_eq!(ru.verdicts(), core.verdicts());
}
