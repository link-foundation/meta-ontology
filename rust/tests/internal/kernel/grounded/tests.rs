use std::fmt::Write as _;

use serde_json::{json, Value};

use crate::kernel::api::run_value;
use crate::kernel::bisimulation::{Mode, Verdict};
use crate::kernel::network::{parse_duplet, Network};
use crate::kernel::pattern::Substitution;
use crate::kernel::term::Term;

const BASIS: &str = include_str!("../../../../../examples/grounded/mts-basis.lino");
pub(super) const THEORY: &str = include_str!("../../../../../examples/grounded/type-anchor.lino");
const CYCLE: &str = "anchor: a b\na: a anchor\nb: anchor b\n";
const LABELS: [&str; 5] = [
    "type",
    "first-form",
    "second-form",
    "forward-link",
    "reverse-link",
];

fn inspect(network: &str) -> Value {
    run_value(&json!({"command": "grounded", "network": network}))
}

pub(super) fn theory() -> Value {
    json!({
        "command": "grounded",
        "operation": "prove",
        "network": THEORY,
        "context": "context-direct",
        "body": "forward-link",
        "package": "input-package",
        "relation": ["instance-of", "object-x"],
        "goal": ["instance-of", "object-x", "parent-b"],
    })
}

fn local_names(result: &Value) -> Vec<&str> {
    result["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|object| object["name"].as_str().unwrap())
        .collect()
}

pub(super) fn poles_mirrored(network: &str) -> String {
    let mut mirrored = String::new();
    for line in network.lines() {
        let [id, source, target] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        writeln!(mirrored, "{id} {target} {source}").unwrap();
    }
    mirrored
}

pub(super) fn renamed(network: &str) -> String {
    let mut renamed = String::new();
    for line in network.lines().rev() {
        let [id, source, target] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        writeln!(renamed, "rel-{id} rel-{source} rel-{target}").unwrap();
    }
    renamed
}

#[test]
fn grounded_form_is_distinct_from_occurrence_bisimulation_and_exact_graph() {
    let loops = "x: x x\ny: y y\nz: z z\np: p p\nq: q q\n";
    assert_eq!(inspect(loops)["grounded_classes"], 1);
    assert_eq!(inspect(loops)["links"], 5);
    let response = run_value(&json!({
        "command": "grounded", "network": loops, "compare": ["x", "z"], "targets": ["x", "z"],
    }));
    assert_eq!(
        response["comparison"],
        json!({
            "occurrence": false, "exact": true, "observed": true, "grounded": true,
        })
    );
    assert_eq!(response["targets"][1]["ordinal"], 2);

    let basis = Network::from_lino("basis", BASIS).unwrap();
    let mut pairs = 0;
    for (i, &name) in LABELS.iter().enumerate() {
        for &other in &LABELS[i + 1..] {
            let a = Term::name(name);
            let b = Term::name(other);
            assert_eq!(
                basis.prove_equivalent(&a, &b, Mode::Structural).verdict,
                Verdict::Proven
            );
            assert_eq!(
                basis.prove_equivalent(&a, &b, Mode::Named).verdict,
                Verdict::Refuted
            );
            let result = run_value(&json!({
                "command": "grounded", "network": BASIS, "compare": [name, other],
            }));
            assert_eq!(
                result["comparison"],
                json!({
                    "occurrence": false, "exact": false, "observed": false, "grounded": false,
                })
            );
            pairs += 1;
        }
    }
    assert_eq!(pairs, 10);
    assert_eq!(inspect(BASIS)["grounded_classes"], 5);
    let tables = |network: &str, targets: &[&str]| {
        let result = run_value(&json!({
            "command": "grounded", "network": network, "targets": targets
        }));
        result["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|link| (link["canonical"].clone(), link["grounded"].clone()))
            .collect::<Vec<_>>()
    };
    let renamed_targets = LABELS.map(|name| format!("rel-{name}"));
    assert_eq!(
        tables(BASIS, &LABELS),
        tables(
            &renamed(BASIS),
            &renamed_targets.each_ref().map(String::as_str)
        ),
    );
    let sharing = run_value(&json!({
        "command": "grounded",
        "network": format!("{loops}same: x x\nsplit: x y\n"),
        "compare": ["same", "split"],
    }));
    assert_eq!(
        sharing["comparison"],
        json!({
            "occurrence": false, "exact": false, "observed": true, "grounded": true,
        })
    );
}

#[test]
fn recursion_materialization_and_renaming_are_explicit() {
    let mut request = json!({
        "command": "grounded", "network": CYCLE, "targets": ["anchor"],
    });
    let cycle = run_value(&request);
    assert_eq!(cycle["grounded_links"], 0);
    assert_eq!(
        cycle["targets"][0]["canonical"],
        json!([[1, 2], [1, 0], [0, 2]])
    );
    assert!(cycle["targets"][0]["grounded"].is_null());
    let nested = "anchor: (a: a anchor) (b: anchor b)";
    let nominal = Network::from_lino("nested", nested).unwrap();
    assert_eq!(nominal.len(), 1);
    assert!(!nominal.contains(&parse_duplet("a: a anchor").unwrap()));
    request["network"] = json!(nested);
    assert_eq!(run_value(&request)["ok"], false);
    request["materialize"] = json!(true);
    assert_eq!(run_value(&request), cycle);

    request["network"] = json!("d: w d\ng: g w\nw: g d");
    request["targets"] = json!(["w"]);
    let renamed = run_value(&request);
    assert_eq!(renamed["grounded_links"], 0);
    assert_eq!(
        renamed["targets"][0]["canonical"],
        cycle["targets"][0]["canonical"]
    );
    for bad in [
        "x: a x",
        "x: x x\nx: x x",
        "x: x x\nx: y y",
        "x: x",
        "x: x x x",
    ] {
        assert_eq!(inspect(bad)["ok"], false, "{bad}");
    }
}

#[test]
fn marker_orientation_and_recursive_mirror() {
    let network = format!("{BASIS}direct: direct forward-link\nmirror: forward-link mirror\n");
    let mut request = json!({
        "command": "grounded", "network": network, "body": "forward-link",
        "targets": ["first-form", "second-form", "type", "forward-link"],
    });
    assert_eq!(run_value(&request)["status"], "AMBIGUOUS_CONTEXT");
    for invalid in ["forward-link", "type"] {
        request["context"] = json!(invalid);
        assert_eq!(run_value(&request)["status"], "INVALID_CONTEXT");
    }
    request["context"] = json!("direct");
    let direct = run_value(&request);
    request["context"] = json!("mirror");
    let mirror = run_value(&request);
    assert_eq!(
        direct["targets"][0]["canonical"],
        mirror["targets"][1]["canonical"]
    );
    assert_eq!(
        direct["targets"][2]["canonical"],
        mirror["targets"][2]["canonical"]
    );
    assert_eq!(
        direct["targets"][3]["canonical"],
        mirror["targets"][3]["canonical"]
    );
    request["context"] = json!("direct");
    request["network"] = json!(poles_mirrored(&network));
    assert_eq!(direct, run_value(&request));
}

#[test]
fn patterns_preserve_variable_repetition_positions_and_match_sets() {
    let independent = "($id: $source $target)";
    let repeated = "($id: $id $id)";
    let results = |a, b| {
        run_value(&json!({"command": "pattern-equivalent", "a": a, "b": b}))["equivalent"].clone()
    };
    assert_eq!(results(independent, repeated), false);
    assert_eq!(results(repeated, "($a: $a $a)"), true);
    assert_eq!(results("($a b $a)", "($x $x b)"), false);
    let basis = Network::from_lino("basis", BASIS).unwrap();
    let matches = |s| {
        basis
            .matches(&parse_duplet(s).unwrap(), &Substitution::new())
            .len()
    };
    assert_eq!(matches(independent), 5);
    assert_eq!(matches(repeated), 1);
}

#[test]
fn admitted_meaning_membership_and_independent_receipts() {
    let mut request = theory();
    let inferred = run_value(&request);
    assert_eq!(inferred["ok"], true, "{inferred}");
    assert_eq!(inferred["links"], 107);
    assert_eq!(inferred["facts"], 14);
    assert_eq!(inferred["verdict"], "PROVED");
    assert_eq!(local_names(&inferred), ["child", "parent-a", "parent-b"]);
    request["relation"] = json!(["subtype-of", "object-x"]);
    assert_eq!(local_names(&run_value(&request)), [] as [&str; 0]);
    request["relation"] = json!(["instance-of", "second-form"]);
    assert_eq!(local_names(&run_value(&request)), [] as [&str; 0]);
    request["relation"] = json!(["instance-of", "type"]);
    assert_eq!(local_names(&run_value(&request)), [] as [&str; 0]);

    request["relation"] = json!(["meaning-binding", "type"]);
    assert_eq!(local_names(&run_value(&request)), ["type"]);
    request["relation"] = json!(["meaning-binding", "forward-link"]);
    assert_eq!(local_names(&run_value(&request)), ["link-meaning"]);

    request["operation"] = json!("verify");
    request["receipt"] = inferred["receipt"].clone();
    assert_eq!(run_value(&request)["status"], "VALID");
    request["receipt"]["steps"][0]["premises"][0] = json!(9_999);
    assert_eq!(run_value(&request)["status"], "INVALID_PROOF");
    request["receipt"] = inferred["receipt"].clone();
    request["receipt"]["steps"][0]["binding"] = json!({});
    assert_eq!(run_value(&request)["status"], "INVALID_PROOF");
    request["receipt"] = inferred["receipt"].clone();
    request["network"] = json!(THEORY.replace("object-x: object type", "object-x: concept type"));
    assert_eq!(run_value(&request)["status"], "INVALID_PROOF");

    request = theory();
    request["network"] = json!(poles_mirrored(THEORY));
    assert_eq!(run_value(&request), inferred);
    let renamed_proof = run_value(&json!({
        "command": "grounded", "operation": "prove", "network": renamed(THEORY),
        "root": "rel-type", "context": "rel-context-direct", "body": "rel-forward-link",
        "package": "rel-input-package", "goal": ["rel-instance-of", "rel-object-x", "rel-parent-b"],
    }));
    assert_eq!(renamed_proof["verdict"], inferred["verdict"]);
    assert_eq!(renamed_proof["facts"], inferred["facts"]);
    request["network"] = json!(THEORY.replace(
        "input-12: x-is-child-in-context input-13",
        "input-12: x-is-child-in-context type"
    ));
    assert_eq!(local_names(&run_value(&request)), ["child"]);
    request["relation"] = json!(["meaning-binding", "forward-link"]);
    request["network"] = json!(THEORY.replace(
        "input-4: link-binding-in-context input-5",
        "input-4: start-binding-in-context input-5",
    ));
    let unbound = run_value(&request);
    assert_eq!(unbound["relation_status"], "UNBOUND");
    assert_eq!(unbound["objects"], json!([]));
}

#[test]
fn type_errors_and_search_limits_are_transactional() {
    let mut request = theory();
    request["network"] = json!(THEORY.replace(
        "input-7: declare-a-in-context input-8",
        "input-7: declare-b-in-context input-8"
    ));
    assert_eq!(run_value(&request)["status"], "INVALID_FACT");

    request["network"] = json!(
        format!("{THEORY}unused-var: variable-tag reverse-link\n").replace(
            "pattern-x-b-data: var-x var-b",
            "pattern-x-b-data: unused-var var-b"
        )
    );
    assert_eq!(run_value(&request)["status"], "INVALID_RULE");

    request = theory();
    request["max_rounds"] = json!(1);
    let limited = run_value(&request);
    assert_eq!(limited["status"], "RESOURCE_LIMIT");
    assert!(limited.get("receipt").is_none());
    request["max_rounds"] = json!(32);
    request["max_work"] = json!(1);
    assert_eq!(run_value(&request)["status"], "RESOURCE_LIMIT");
    assert_eq!(run_value(&theory())["status"], "COMPLETE");
}

#[test]
fn explicit_grammar_runs_over_a_mutually_recursive_anchor() {
    let network = include_str!("../../../../../examples/grounded/replaceable-anchor.lino");
    assert_eq!(inspect(network)["grounded_links"], 0);
    let mut request = json!({
        "command": "grounded", "operation": "prove", "network": network,
        "context": "context", "body": "first-form", "root": "anchor",
        "grammar": "grammar-1", "package": "package", "goal": "derived",
    });
    assert_eq!(run_value(&request)["verdict"], "PROVED");
    request["against"] = json!("stated");
    assert_eq!(run_value(&request)["verdict"], "CONFLICT");
    request["goal"] = json!("anchor");
    assert_eq!(run_value(&request)["verdict"], "REFUTED");
    request.as_object_mut().unwrap().remove("against");
    assert_eq!(run_value(&request)["verdict"], "UNKNOWN");
    request["grammar"] = json!("entries");
    assert_eq!(run_value(&request)["status"], "INVALID_PROFILE");
}

#[test]
fn open_search_that_grows_a_term_respects_round_and_work_limits() {
    let network = include_str!("../../../../../examples/grounded/replaceable-anchor.lino")
        .replace(
            "stated-pattern: literal-tag stated",
            "stated-pattern: variable-tag stated",
        )
        .replace(
            "derived-pattern: literal-tag derived",
            "first-as-literal: literal-tag first-form\n\
             pair-body: first-as-literal stated-pattern\n\
             derived-pattern: pair-tag pair-body",
        );
    let mut request = json!({
        "command": "grounded", "operation": "prove", "network": network,
        "context": "context", "body": "first-form", "root": "anchor",
        "grammar": "grammar-1", "package": "package", "max_rounds": 8
    });
    let bounded = run_value(&request);
    assert_eq!(bounded["status"], "RESOURCE_LIMIT");
    assert_eq!(
        bounded["error"],
        "invalid request: RESOURCE_LIMIT: rule rounds"
    );
    assert!(bounded.get("receipt").is_none());
    request["max_work"] = json!(100);
    let bounded = run_value(&request);
    assert_eq!(bounded["status"], "RESOURCE_LIMIT");
    assert_eq!(
        bounded["error"],
        "invalid request: RESOURCE_LIMIT: rule work"
    );
    assert!(bounded.get("receipt").is_none());
}

#[test]
fn separate_contexts_can_bind_different_meanings_and_redefine_roles() {
    let extra = "context-second: context-second reverse-link\n\
                 second-link-payload: forward-link inverse-link-meaning\n\
                 second-link-binding: meaning-binding second-link-payload\n\
                 admit-second-link: context-second second-link-binding\n\
                 second-list: admit-second-link type\n\
                 second-package: context-second second-list\n";
    let mut request = theory();
    request["network"] = json!(format!("{THEORY}{extra}"));
    request["relation"] = json!(["meaning-binding", "forward-link"]);
    assert_eq!(local_names(&run_value(&request)), ["link-meaning"]);
    request["package"] = json!("second-package");
    assert_eq!(run_value(&request)["status"], "INVALID_PROGRAM");
    request["context"] = json!("context-second");
    request["body"] = json!("reverse-link");
    assert_eq!(local_names(&run_value(&request)), ["inverse-link-meaning"]);

    let mut request = theory();
    request["network"] = json!(THEORY.replace(
        "lit-member: literal-tag instance-of",
        "lit-member: literal-tag denotes",
    ));
    assert_eq!(local_names(&run_value(&request)), ["child"]);
}

#[test]
fn structural_document_interchange_recovers_typed_values_with_all_names_changed() {
    let document = json!({
        "kind": "program",
        "type": ["int", "text", "bool", "array"],
        "source": "let n = 64; // café, пример, mañana, 北京, 😀, \u{0}\n",
        "instructions": [["let", "n", 64], ["if", true, null], [-12.5, 16, false, ""]],
        "empty": {},
    });
    let encoded = run_value(&json!({
        "command": "grounded", "operation": "encode-document", "document": document,
    }));
    assert_eq!(encoded["ok"], true, "{encoded}");
    let network = encoded["network"].as_str().unwrap();
    let entry = encoded["entry"].as_str().unwrap();
    let mut request = json!({
        "command": "grounded", "operation": "decode-document", "network": network, "entry": entry,
    });
    assert_eq!(run_value(&request)["document"], document);
    request["network"] = json!(renamed(network));
    request["entry"] = json!(format!("rel-{entry}"));
    assert_eq!(run_value(&request)["document"], document);
    request["max_work"] = json!(3);
    assert_eq!(run_value(&request)["status"], "RESOURCE_LIMIT");
    request["max_work"] = json!(10_000);
    request["entry"] = json!("rel-type");
    assert_eq!(run_value(&request)["status"], "INVALID_DOCUMENT");
}

#[test]
fn merge_keeps_occurrences_and_requires_explicit_alignment() {
    let mut request = json!({
        "command": "grounded", "operation": "merge",
        "inputs": [
          {"name": "a", "text": "type: type type\nequivalent: equivalent type\n"},
          {"name": "b", "text": "type: type type\nequivalent: type equivalent\n"},
        ],
        "alignments": [{
            "name": "top", "role": ["a", "equivalent"], "left": ["a", "type"], "right": ["b", "type"],
        }]
    });
    let merged = run_value(&request);
    assert_eq!(merged["links"], 6, "{merged}");
    assert_eq!(merged["provenance"].as_array().unwrap().len(), 4);
    assert_eq!(merged["provenance"][2]["name"], "b::type");
    request["inputs"].as_array_mut().unwrap().reverse();
    assert_eq!(merged, run_value(&request));
    assert_eq!(
        inspect(merged["network"].as_str().unwrap())["grounded_links"],
        6
    );

    request["alignments"][0]["right"][0] = json!("c");
    assert_eq!(run_value(&request)["ok"], false);
    request.as_object_mut().unwrap().remove("alignments");
    let union = run_value(&request);
    assert_eq!(union["links"], 4);
    let comparison = run_value(&json!({
        "command": "grounded", "network": union["network"], "compare": ["a::type", "b::type"],
    }));
    assert_eq!(comparison["comparison"]["exact"], true);
    assert_eq!(comparison["comparison"]["occurrence"], false);
}
