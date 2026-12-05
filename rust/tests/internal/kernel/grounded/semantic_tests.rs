use std::fmt::Write as _;

use serde_json::{json, Value};

use super::tests::{poles_mirrored, renamed, theory, THEORY};
use crate::kernel::api::run_value;

const EXPLICIT: &str = include_str!("../../../../../examples/grounded/replaceable-anchor.lino");

fn explicit() -> Value {
    json!({
        "command": "grounded",
        "operation": "prove",
        "network": EXPLICIT.replace("anchor: first-form second-form", "anchor: anchor anchor"),
        "root": "anchor",
        "body": "first-form",
        "context": "context",
        "grammar": "grammar-1",
        "package": "package",
        "goal": "derived"
    })
}

fn with_extra(req: &Value, extra: &str) -> String {
    format!("{}{extra}", req["network"].as_str().unwrap())
}

fn semantic(req: &Value) -> Value {
    let mut req = req.clone();
    req["identity"] = json!("semantic");
    run_value(&req)
}

#[test]
fn semantic_root_alias_and_type_inheritance() {
    let mut request = theory();
    request["network"] = json!(with_extra(
        &request,
        "another-root: another-root another-root\n"
    ));
    request["relation"] = json!(["meaning-binding", "type"]);
    let original = semantic(&request);
    assert_eq!(original["verdict"], "PROVED", "{original}");
    assert_eq!(original["links"], 104);
    assert_eq!(original["facts"], 14);
    assert_eq!(run_value(&request)["relation_status"], "BOUND");

    request["relation"] = json!(["meaning-binding", "another-root"]);
    assert_eq!(run_value(&request)["relation_status"], "UNBOUND");
    assert_eq!(semantic(&request), original);
    assert_eq!(original["objects"].as_array().unwrap().len(), 1);
    assert!(original["objects"][0]["class"].is_string());
    let mut duplicates = request.clone();
    duplicates["network"] = json!(with_extra(
        &request,
        "root-binding-copy: meaning-binding another-root\n\
         admit-root-copy: context-direct root-binding-copy\n\
         extra-root: admit-root-copy input-1\n",
    )
    .replace(
        "input-package: context-direct input-1",
        "input-package: context-direct extra-root",
    ));
    let duplicate_result = semantic(&duplicates);
    assert_eq!(duplicate_result["objects"], original["objects"]);
    assert_eq!(duplicate_result["fact_classes"], original["fact_classes"]);
    assert_eq!(
        duplicate_result["receipt"]["profile"]["admissions"]
            .as_array()
            .unwrap()
            .len(),
        14
    );

    request["relation"] = json!(["instance-of", "object-x"]);
    let members = semantic(&request);
    assert_eq!(members["objects"].as_array().unwrap().len(), 3);
    request["relation"] = json!(["subtype-of", "object-x"]);
    assert_eq!(semantic(&request)["relation_status"], "UNBOUND");
    request["network"] = json!(with_extra(&request,
        "type-category-copy: meaning-role declares-type\nparent-a-copy: type-category-copy first-form\n")
        .replace("declare-a: declares-type parent-a", "declare-a: declares-type parent-a-copy"));
    request["relation"] = json!(["instance-of", "object-x"]);
    request["goal"] = json!(["instance-of", "object-x", "parent-a-copy"]);
    let aliases = semantic(&request);
    assert_eq!(aliases["verdict"], "PROVED", "{aliases}");
    assert_eq!(aliases["objects"], members["objects"]);
    assert_eq!(aliases["fact_classes"], members["fact_classes"]);
}

#[test]
fn literal_and_repeated_variable_tests_use_the_selected_identity() {
    let mut request = explicit();
    let base = request["network"].as_str().unwrap().to_owned();
    let occurrence = run_value(&request);
    assert_eq!(occurrence["verdict"], "PROVED");
    assert_eq!(occurrence["facts"], 2);
    let projected = semantic(&request);
    assert_eq!(projected["verdict"], "PROVED");
    let inspected = semantic(&json!({"command": "grounded", "network": base}));
    let expected: Vec<_> = inspected["projection"]["classes"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, class)| {
            matches!(
                class["occurrences"][0]["name"].as_str(),
                Some("derived" | "stated")
            )
        })
        .map(|(key, _)| key)
        .collect();
    assert_eq!(projected["fact_classes"], json!(expected));
    let extra = "first-copy: first-copy anchor\nstated-copy: first-copy variable-tag\n";
    request["network"] = json!(format!("{base}{extra}").replace(
        "stated-pattern: literal-tag stated",
        "stated-pattern: literal-tag stated-copy"
    ));
    assert_eq!(run_value(&request)["verdict"], "UNKNOWN");
    assert_eq!(semantic(&request)["verdict"], "PROVED");

    let extra = "first-copy: first-copy anchor\nvar: variable-tag first-form\nvar-pair: var var\n";
    let repeat = format!("{base}{extra}")
        .replace(
            "stated: first-form variable-tag",
            "stated: first-form first-copy",
        )
        .replace(
            "stated-pattern: literal-tag stated",
            "stated-pattern: pair-tag var-pair",
        );
    request["network"] = json!(repeat);
    assert_eq!(run_value(&request)["verdict"], "UNKNOWN");
    assert_eq!(semantic(&request)["verdict"], "PROVED");
    request["network"] = json!(repeat.replace(
        "stated: first-form first-copy",
        "stated: first-form second-form"
    ));
    assert_eq!(semantic(&request)["verdict"], "UNKNOWN");
}

#[test]
fn constructor_keeps_self_incidence_distinct_and_interns_equivalent_input_poles() {
    let mut request = explicit();
    request["network"] = json!(with_extra(
        &request,
        concat!(
            "other: other other\n",
            "pair-of-roots: anchor other\n",
            "root-lit: literal-tag anchor\n",
            "other-lit: literal-tag other\n",
            "arg-pair: root-lit other-lit\n",
            "root-pair: pair-tag arg-pair\n",
        )
    )
    .replace(
        "conclusions: derived-pattern anchor",
        "conclusions: root-pair anchor"
    ));
    request["goal"] = json!("pair-of-roots");
    request["against"] = json!("anchor");
    let result = semantic(&request);
    assert_eq!(result["verdict"], "PROVED", "{result}");
    request["network"] = json!(request["network"]
        .as_str()
        .unwrap()
        .replace("pair-of-roots: anchor other\n", ""));
    request.as_object_mut().unwrap().remove("goal");
    let generated = semantic(&request);
    assert_eq!(generated["verdict"], "UNKNOWN");
    assert_eq!(generated["fact_classes"], result["fact_classes"]);
    assert_eq!(generated["classes"], result["classes"]);
    assert_eq!(generated["receipt"]["steps"].as_array().unwrap().len(), 1);

    let basis = include_str!("../../../../../examples/grounded/mts-basis.lino");
    assert_eq!(
        semantic(&json!({"command": "grounded", "network": basis}))["grounded_classes"],
        5
    );
}

#[test]
fn semantic_receipt_replay_pins_class_substitution_context_and_admission() {
    let mut request = theory();
    let result = semantic(&request);
    let receipt = result["receipt"].clone();
    assert_eq!(receipt["steps"].as_array().unwrap().len(), 2);
    request["operation"] = json!("verify");
    request["receipt"] = receipt;
    assert_eq!(semantic(&request)["status"], "VALID");
    assert_eq!(run_value(&request)["status"], "INVALID_PROOF");
    for (field, changed) in [
        ("fact", json!(5_000)),
        ("binding", json!({})),
        ("rule", json!(5_000)),
    ] {
        let mut tampered = request.clone();
        tampered["receipt"]["steps"][0][field] = changed;
        assert_eq!(semantic(&tampered)["status"], "INVALID_PROOF");
    }
    for (field, changed) in [
        ("context", "context-mirror"),
        ("normalization", "other"),
        ("package", "other-package"),
        ("identity", "occurrence"),
    ] {
        let mut tampered = request.clone();
        tampered["receipt"]["profile"][field] = json!(changed);
        assert_eq!(semantic(&tampered)["status"], "INVALID_PROOF");
    }
    let mut tampered = request.clone();
    tampered["receipt"]["profile"]["admissions"] = json!([]);
    assert_eq!(semantic(&tampered)["status"], "INVALID_PROOF");
    request["network"] = json!(THEORY.replace(
        "input-12: x-is-child-in-context input-13",
        "input-12: x-is-child-in-context type",
    ));
    assert_eq!(semantic(&request)["status"], "INVALID_PROOF");
    request["operation"] = json!("prove");
    request.as_object_mut().unwrap().remove("receipt");
    assert_eq!(semantic(&request)["verdict"], "UNKNOWN");
    request = theory();
    request["receipt"] = run_value(&request)["receipt"].clone();
    request["operation"] = json!("verify");
    assert_eq!(semantic(&request)["status"], "INVALID_PROOF");
}

#[test]
fn renaming_mirroring_and_representation_counts_are_independent() {
    let request = theory();
    let original = semantic(&request);
    let mut mirrored = request.clone();
    mirrored["network"] = json!(poles_mirrored(THEORY));
    assert_eq!(semantic(&mirrored), original);

    let mut renamed_request = request.clone();
    renamed_request["network"] = json!(renamed(THEORY));
    renamed_request["root"] = json!("rel-type");
    for key in ["body", "context", "package"] {
        renamed_request[key] = json!(format!("rel-{}", request[key].as_str().unwrap()));
    }
    for key in ["goal", "relation"] {
        renamed_request[key] = json!(request[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| format!("rel-{}", value.as_str().unwrap()))
            .collect::<Vec<_>>());
    }
    let changed = semantic(&renamed_request);
    assert_eq!(changed["verdict"], original["verdict"]);
    assert_eq!(changed["objects"], original["objects"]);
    assert_eq!(changed["fact_classes"], original["fact_classes"]);
    assert_ne!(changed["receipt"], original["receipt"]);
    let with_copy = with_extra(&request, "other-marker: other-marker forward-link\n");
    mirrored["network"] = json!(with_copy);
    mirrored.as_object_mut().unwrap().remove("context");
    assert_eq!(semantic(&mirrored)["status"], "AMBIGUOUS_CONTEXT");
    mirrored["context"] = json!("type");
    assert_eq!(semantic(&mirrored)["status"], "INVALID_CONTEXT");

    let inspection = |context| {
        semantic(&json!({
            "command": "grounded", "network": THEORY, "body": "forward-link", "context": context,
        }))
    };
    let key_for_first_form = |projection: &Value| {
        projection["projection"]["classes"]
            .as_object()
            .unwrap()
            .iter()
            .find(|(_, class)| class["occurrences"][0]["name"] == "first-form")
            .unwrap()
            .0
            .clone()
    };
    assert_ne!(
        key_for_first_form(&inspection("context-direct")),
        key_for_first_form(&inspection("context-mirror"))
    );
}

#[test]
fn observed_context_alias_cannot_admit_packages_or_rules() {
    let extra = concat!(
        "context-copy: context-copy forward-link\n",
        "second-payload: forward-link inverse-link-meaning\n",
        "second-binding: meaning-binding second-payload\n",
        "second-entry: context-copy second-binding\n",
        "second-list: second-entry type\n",
        "second-package: context-copy second-list\n",
    );
    let mut request = theory();
    request["network"] = json!(with_extra(&request, extra));
    request["relation"] = json!(["meaning-binding", "forward-link"]);
    let first = semantic(&request);
    assert_eq!(first["relation_status"], "BOUND", "{first}");
    request["package"] = json!("second-package");
    assert_eq!(semantic(&request)["status"], "INVALID_PROGRAM");
    request["context"] = json!("context-copy");
    let second = semantic(&request);
    assert_eq!(second["relation_status"], "BOUND", "{second}");
    assert_ne!(second["objects"], first["objects"]);
    request["network"] = json!(request["network"]
        .as_str()
        .unwrap()
        .replace("second-entry: context-copy", "second-entry: context-direct"));
    assert_eq!(semantic(&request)["status"], "INVALID_PROGRAM");

    request = theory();
    request["network"] = json!(THEORY
        .replace(
            "input-12: x-is-child-in-context input-13",
            "input-12: x-is-child-in-context type",
        )
        .replace(
            "input-4: link-binding-in-context input-5",
            "input-4: start-binding-in-context input-5",
        ));
    request["relation"] = json!(["meaning-binding", "forward-link"]);
    let unbound = semantic(&request);
    assert_eq!(unbound["relation_status"], "UNBOUND");
    assert_eq!(unbound["verdict"], "UNKNOWN");
    assert_eq!(unbound["receipt"]["steps"], json!([]));
}

#[test]
fn ungrounded_values_are_diagnosed_only_when_the_execution_uses_them() {
    let mut request = explicit();
    request["network"] = json!(with_extra(
        &request,
        "cyc-a: cyc-a cyc-b\ncyc-b: cyc-c cyc-b\ncyc-c: cyc-a cyc-c\n"
    ));
    assert_eq!(semantic(&request)["verdict"], "PROVED");
    request["goal"] = json!("cyc-a");
    assert_eq!(run_value(&request)["verdict"], "UNKNOWN");
    assert_eq!(semantic(&request)["status"], "UNGROUNDED_VALUE");
    request["goal"] = json!("derived");
    let text = request["network"].as_str().unwrap().to_owned();
    for (before, after) in [
        (
            "admit-stated: context stated",
            "admit-stated: context cyc-a",
        ),
        (
            "stated-pattern: literal-tag stated",
            "stated-pattern: literal-tag cyc-a",
        ),
    ] {
        request["network"] = json!(text.replace(before, after));
        assert_eq!(semantic(&request)["status"], "UNGROUNDED_VALUE");
    }
    request["operation"] = json!("inspect");
    request["network"] = json!(text);
    let inspection = semantic(&request);
    assert_eq!(
        inspection["projection"]["ungrounded"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        inspection["grounded_links"],
        inspection["links"].as_u64().unwrap() - 3
    );
}

#[test]
fn semantic_resource_limits_do_not_publish_partial_results() {
    let mut request = explicit();
    let growing = request["network"]
        .as_str()
        .unwrap()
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
    request["network"] = json!(growing);
    request["max_rounds"] = json!(6);
    let rounds = semantic(&request);
    assert_eq!(rounds["status"], "RESOURCE_LIMIT");
    assert!(rounds["error"].as_str().unwrap().contains("rule rounds"));
    assert!(rounds.get("receipt").is_none());
    request["max_work"] = json!(40);
    let work = semantic(&request);
    assert_eq!(work["status"], "RESOURCE_LIMIT");
    assert!(work["error"].as_str().unwrap().contains("rule work"));
    assert!(work.get("fact_classes").is_none());
    request["network"] = json!(growing.replace(
        "entries-end: admit-rule anchor",
        "entries-end: admit-rule entries"
    ));
    request["max_work"] = json!(1000);
    assert_eq!(semantic(&request)["status"], "INVALID_PROGRAM");

    let count = 2048;
    let mut shared = String::from("n0: n0 n0\n");
    for id in 1..count {
        let previous = id - 1;
        writeln!(shared, "n{id}: n{previous} n{previous}").unwrap();
    }
    let inspection = semantic(&json!({"command": "grounded", "network": shared}));
    assert_eq!(inspection["grounded_classes"], count);
}

#[test]
fn merged_classes_preserve_original_source_names_and_ordinals() {
    let inputs = json!([{ "name": "a", "text": THEORY }, { "name": "b", "text": THEORY }]);
    let mut request = json!({
        "command": "grounded", "operation": "inspect", "inputs": inputs,
        "body": "a::forward-link", "context": "a::context-direct",
    });
    let inspected = semantic(&request);
    assert_eq!(inspected["links"], 206);
    assert_eq!(inspected["grounded_classes"], 103);
    let classes = inspected["projection"]["classes"].as_object().unwrap();
    let root = classes
        .values()
        .find(|class| class["occurrences"][0]["name"] == "a::type")
        .unwrap();
    assert_eq!(
        root["occurrences"],
        json!([
            {"source": "a", "ordinal": 0, "name": "a::type", "original": "type"},
            {"source": "b", "ordinal": 0, "name": "b::type", "original": "type"}
        ])
    );
    let forward = classes
        .values()
        .find(|class| class["occurrences"][0]["name"] == "a::forward-link")
        .unwrap();
    assert_eq!(forward["occurrences"][0]["ordinal"], 3);
    assert_eq!(forward["occurrences"][1]["ordinal"], 3);
    request["operation"] = json!("prove");
    request["root"] = json!("a::type");
    request["package"] = json!("a::input-package");
    request["relation"] = json!(["a::meaning-binding", "b::type"]);
    let result = semantic(&request);
    assert_eq!(result["relation_status"], "BOUND", "{result}");
    request["operation"] = json!("verify");
    request["receipt"] = result["receipt"].clone();
    assert_eq!(semantic(&request)["status"], "VALID");
    request["package"] = json!("b::input-package");
    assert_eq!(semantic(&request)["status"], "INVALID_PROGRAM");
}

#[test]
fn independent_three_node_signatures_agree_with_projection_and_poles() {
    use super::graph::grounded;

    // Each of the six ordered poles can point to any of three nodes.
    // The oracle expands bounded trees and detects cycles along the path.
    fn signature(poles: &[[usize; 2]], id: usize, visited: u8) -> Option<String> {
        let bit = 1 << id;
        if visited & bit != 0 {
            return None;
        }
        let pole = |next| {
            if next == id {
                Some("S".to_owned())
            } else {
                signature(poles, next, visited | bit)
            }
        };
        let [a, b] = poles[id];
        Some(format!("({}{})", pole(a)?, pole(b)?))
    }

    for mut graph in 0..3_usize.pow(6) {
        let poles = std::array::from_fn::<_, 3, _>(|_| {
            std::array::from_fn(|_| {
                let next = graph % 3;
                graph /= 3;
                next
            })
        });
        let (classes, forms) = grounded(&poles);
        let reference = std::array::from_fn::<_, 3, _>(|i| signature(&poles, i, 0));
        for (i, class) in classes.iter().enumerate() {
            assert_eq!(class.is_some(), reference[i].is_some(), "{poles:?} {i}");
            if let Some(class) = class {
                assert_eq!(forms[*class].map(Some), poles[i].map(|p| classes[p]));
                for j in 0..3 {
                    assert_eq!(
                        classes[i] == classes[j],
                        reference[i] == reference[j],
                        "{poles:?} {i} {j}"
                    );
                }
            }
        }
    }
}
