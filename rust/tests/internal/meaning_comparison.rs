use super::*;
use clap::error::ErrorKind;

fn claim(subject: &str, class: &str, polarity: Polarity) -> Claim {
    Claim {
        subject: subject.into(),
        class: class.into(),
        polarity,
    }
}

#[test]
fn paraphrases_and_redundant_consequences_have_equal_meaning() {
    let profile = Profile::load();
    let bounds = profile.network.bounds();
    let left = profile.interpret(" THE    robin is a bird. ", bounds);
    let right = profile.interpret(
        "The redbreast is an animal. The redbreast is avian. The robin is a bird.",
        bounds,
    );
    let Interpretation::Grounded { inferred, .. } = &left else {
        panic!("the robin is covered by the profile");
    };
    assert_eq!(inferred.len(), 2);
    assert!(inferred.iter().all(|step| step.rule == "rdfs9"));
    let comparison = compare(&left, &right).unwrap();
    assert_eq!(comparison.relation, Relation::Equivalent);
    assert!((comparison.similarity - 1.0).abs() < f64::EPSILON);
    assert_eq!(comparison.shared.len(), 3);
    assert!(comparison.left_only.is_empty() && comparison.right_only.is_empty());
}

#[test]
fn broader_claim_has_directional_difference_and_fractional_similarity() {
    let profile = Profile::load();
    let bounds = profile.network.bounds();
    let bird = profile.interpret("The robin is a bird.", bounds);
    let animal = profile.interpret("The robin is an animal.", bounds);
    let forward = compare(&bird, &animal).unwrap();
    let reverse = compare(&animal, &bird).unwrap();
    assert_eq!(forward.relation, Relation::LeftEntailsRight);
    assert_eq!(reverse.relation, Relation::RightEntailsLeft);
    assert!((forward.similarity - 1.0 / 3.0).abs() < f64::EPSILON);
    assert!((forward.similarity - reverse.similarity).abs() < f64::EPSILON);
    assert_eq!(
        forward.shared,
        [&claim("robin", "animal", Polarity::Affirmed)]
    );
    assert_eq!(
        forward.left_only,
        [
            &claim("robin", "bird", Polarity::Affirmed),
            &claim("robin", "vertebrate", Polarity::Affirmed)
        ]
    );
    assert_eq!(forward.left_only, reverse.right_only);
    assert!(forward.right_only.is_empty() && reverse.left_only.is_empty());
}

#[test]
fn absence_distinct_referents_and_explicit_conflict_are_distinguished() {
    let profile = Profile::load();
    let bounds = profile.network.bounds();
    let bird = profile.interpret("The robin is a bird.", bounds);
    let other_bird = profile.interpret("The sparrow is a bird.", bounds);
    let denied = profile.interpret("The redbreast is not an animal.", bounds);
    let other = compare(&bird, &other_bird).unwrap();
    assert_eq!(other.relation, Relation::Incomparable);
    assert!(other.shared.is_empty() && other.conflicts.is_empty());
    assert!(other.similarity.abs() < f64::EPSILON);

    let comparison = compare(&bird, &denied).unwrap();
    assert_eq!(comparison.relation, Relation::Incomparable);
    assert_eq!(comparison.conflicts, comparison.left_only);
    assert_eq!(comparison.conflicts.len(), 3);
    assert_eq!(comparison.right_only.len(), 3);

    let mixed = profile.interpret("The robin is avian. The robin is not avian.", bounds);
    let comparison = compare(&mixed, &mixed).unwrap();
    assert_eq!(comparison.relation, Relation::Equivalent);
    assert_eq!(comparison.shared.len(), 4);
    assert_eq!(comparison.conflicts.len(), 2);
}

#[test]
fn unsupported_ambiguous_and_truncated_pairs_have_no_comparison() {
    let profile = Profile::load();
    let bounds = profile.network.bounds();
    let resolved = profile.interpret("The sandhill crane is a bird.", bounds);
    let ambiguous = profile.interpret("The crane is a bird.", bounds);
    let partial = profile.interpret("The robin is a bird. The robin can fly.", bounds);
    let empty = profile.interpret("", bounds);
    let extra_period = profile.interpret("The robin is a bird..", bounds);
    let depth_limited = profile.interpret(
        "The robin is a bird.",
        Bounds {
            max_depth: 1,
            ..bounds
        },
    );
    let round_limited = profile.interpret(
        "The robin is a bird.",
        Bounds {
            max_rounds: 1,
            ..bounds
        },
    );
    assert!(matches!(resolved, Interpretation::Grounded { .. }));
    assert!(matches!(
        &ambiguous,
        Interpretation::Ungrounded { issues }
            if matches!(&issues[..], [GroundingIssue::Ambiguous { candidates, .. }]
                if candidates.len() == 2)
    ));
    for unsupported in [&partial, &empty, &extra_period] {
        assert!(matches!(
            unsupported,
            Interpretation::Ungrounded { issues }
                if matches!(&issues[..], [GroundingIssue::Unsupported { .. }])
        ));
    }
    for bounded in [&depth_limited, &round_limited] {
        assert!(matches!(bounded, Interpretation::Bounded));
    }
    for unknown in [
        &ambiguous,
        &partial,
        &empty,
        &extra_period,
        &depth_limited,
        &round_limited,
    ] {
        assert!(compare(&resolved, unknown).is_none());
    }
}

#[test]
fn batch_reports_every_pair_and_keeps_unresolved_inputs_in_place() {
    let args = [
        "meaning_comparison",
        "The robin is a bird.",
        "Unknown.",
        "The robin is avian.",
    ];
    let args = Args::try_parse_from(args).unwrap();
    assert_eq!(
        Args::try_parse_from(["meaning_comparison", "One argument"])
            .err()
            .unwrap()
            .kind(),
        ErrorKind::TooFewValues
    );
    let profile = Profile::load();
    let meanings: Vec<_> = args
        .expressions
        .iter()
        .map(|text| profile.interpret(text, profile.network.bounds()))
        .collect();
    let pairs = pairs(&meanings);
    assert_eq!(
        pairs
            .iter()
            .map(|pair| (pair.left, pair.right))
            .collect::<Vec<_>>(),
        [(0, 1), (0, 2), (1, 2)]
    );
    assert!(pairs[0].comparison.is_none() && pairs[2].comparison.is_none());
    assert_eq!(
        pairs[1].comparison.as_ref().unwrap().relation,
        Relation::Equivalent
    );
}

#[test]
fn negative_closure_preserves_provenance_and_redundant_denials() {
    let profile = Profile::load();
    let bounds = profile.network.bounds();
    let denied = profile.interpret("The robin is not an animal.", bounds);
    let redundant = profile.interpret(
        "The redbreast is not avian. The robin is not a vertebrate. The robin is not an animal.",
        bounds,
    );
    let Interpretation::Grounded {
        asserted, inferred, ..
    } = &denied
    else {
        panic!("the negative animal claim is covered by the profile");
    };
    assert_eq!(
        asserted,
        &BTreeSet::from([claim("robin", "animal", Polarity::Denied)])
    );
    assert_eq!(inferred.len(), 2);
    assert!(inferred.iter().all(|step| step.rule == "negative-subclass"));
    let comparison = compare(&denied, &redundant).unwrap();
    assert_eq!(comparison.relation, Relation::Equivalent);
    assert_eq!(
        comparison.shared,
        [
            &claim("robin", "animal", Polarity::Denied),
            &claim("robin", "bird", Polarity::Denied),
            &claim("robin", "vertebrate", Polarity::Denied),
        ]
    );
    assert_eq!(comparison.conflicts, Vec::<&Claim>::new());
}

#[test]
fn fact_budget_requires_complete_positive_and_negative_closures() {
    let profile = Profile::load();
    let bounds = profile.network.bounds();
    for expression in ["The robin is a bird.", "The robin is not an animal."] {
        let complete = profile.interpret(expression, bounds);
        let exact_budget = profile.interpret(
            expression,
            Bounds {
                max_facts: 2,
                ..bounds
            },
        );
        assert_eq!(
            compare(&complete, &exact_budget).unwrap().relation,
            Relation::Equivalent
        );
        for max_facts in [0, 1] {
            let partial = profile.interpret(
                expression,
                Bounds {
                    max_facts,
                    ..bounds
                },
            );
            assert!(matches!(partial, Interpretation::Bounded));
            assert!(compare(&complete, &partial).is_none());
            assert!(compare(&partial, &complete).is_none());
        }
    }
}
