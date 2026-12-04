use super::*;

#[test]
fn hash_equivalent_and_errors() {
    let r: Value = serde_json::from_str(&run_json(
        r#"{"command":"hash","network":"a: a a\nb: b b\n"}"#,
    ))
    .unwrap();
    assert_eq!(r["ok"], true);
    assert_eq!(r["classes"], 1);
    let r = run_value(
        &json!({"command":"equivalent","network":"a: a a\nb: b b\n","a":"a","b":"b","mode":"named"}),
    );
    assert_eq!(r["verdict"], "refuted");
    let r: Value = serde_json::from_str(&run_json("nonsense")).unwrap();
    assert_eq!(r["ok"], false);
    let r = run_value(&json!({"command":"nope"}));
    assert!(r["error"].as_str().unwrap().contains("unknown command"));
    let r = run_value(&json!({"command":"hash","network":"a: b: c\n"}));
    assert_eq!(r["ok"], false);
}

#[test]
fn prove_merge_render_conformance() {
    let r = run_value(
        &json!({"command":"prove","network":{"t":"rdfs9: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n"},"goal":"a: c a"}),
    );
    assert_eq!(r["verdict"], "proven");
    let r = run_value(
        &json!({"command":"merge","inputs":[{"name":"zfc","text":"f: axiom f\n"},{"name":"afa","text":"g: axiom g\n"}],"policy":"exclusive\n  f g\n"}),
    );
    assert_eq!(r["conflicts"].as_array().unwrap().len(), 1);
    assert!(r["lino"].as_str().unwrap().contains("zfc.f: axiom zfc.f"));
    let r = run_value(
        &json!({"command":"render","network":"type: type type\n","lexicon":"ru: lexicon ru\nru.type: тип type\n","base":"ru"}),
    );
    assert_eq!(r["lino"], "тип: тип тип\n");
    assert_eq!(r["lossless"], true);
    assert_eq!(r["complete"], true);
    let r = run_value(
        &json!({"command":"conformance","suite":"case c\n  given k\n    a: a a\n  expect (count) 1\n"}),
    );
    assert_eq!(r["ok"], true);
    assert_eq!(r["all_passed"], true);
    assert_eq!(r["passed"], 1);
    let r = run_value(
        &json!({"command":"conformance","suite":"case c\n  given k\n    a: a a\n  expect (count) 2\n"}),
    );
    assert_eq!(r["ok"], true);
    assert_eq!(r["all_passed"], false);
    let r = run_value(&json!({"command":"value","network":"p: true p\n","goal":"p: true p"}));
    assert_eq!(r["value"], "true");
}

const CLOSED: &str = "closed: foundation closed\n  extends core\n  negation no\n  evidence-none absent\n  verdict-none refuted\n";

#[test]
fn a_request_selects_its_foundation() {
    let open = run_value(&json!({"command":"prove","network":"p: true p\n","goal":"q: true q"}));
    assert_eq!(open["verdict"], "unknown");
    assert_eq!(open["foundation"], "core");
    let closed = run_value(
        &json!({"command":"prove","network":"p: true p\n","goal":"q: true q","foundation":"closed","foundations":CLOSED}),
    );
    assert_eq!(closed["verdict"], "refuted");
    assert_eq!(closed["reason"], "not-derivable-within-axioms");
    assert_eq!(closed["foundation"], "closed");
    // A network may carry the foundation it is evaluated under.
    let carried = run_value(
        &json!({"command":"value","network":{"f":CLOSED,"k":"(no (r: true r))\n"},"goal":"q: true q","foundation":"closed"}),
    );
    assert_eq!(carried["value"], "absent");
    assert_eq!(carried["evidence"], "neither");
    let r = run_value(
        &json!({"command":"value","network":{"f":CLOSED,"k":"(no (r: true r))\n"},"goal":"r: true r","foundation":"closed"}),
    );
    assert_eq!(r["value"], "false");
    // An unknown foundation is an error, not a fallback.
    let r = run_value(
        &json!({"command":"prove","network":"p: true p\n","goal":"p: true p","foundation":"nope"}),
    );
    assert_eq!(r["ok"], false);
    assert!(r["error"]
        .as_str()
        .unwrap()
        .contains("foundation `nope` is not declared"));
    // The default itself is redefinable.
    let r = run_value(
        &json!({"command":"foundation","foundations":"core: foundation core\n  max-depth 4\n"}),
    );
    assert_eq!(r["name"], "core");
    assert!(r["report"]
        .as_str()
        .unwrap()
        .contains("role max-depth bound 4 user-overridden core\n"));
    let r = run_value(&json!({"command":"foundation"}));
    assert!(r["report"]
        .as_str()
        .unwrap()
        .contains("role conjunction notation and host-seed host\n"));
    assert_eq!(r["registered"], json!(["core"]));
}

#[test]
fn a_foundation_renames_the_notation_keywords() {
    let ru = "ru: foundation ru\n  conjunction и\n  disjunction или\n  rule правило\n";
    let r = run_value(
        &json!({"command":"prove","foundation":"ru","foundations":ru,"network":"r: правило (и ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n","goal":"a: c a"}),
    );
    assert_eq!(r["verdict"], "proven", "{r}");
    let r = run_value(
        &json!({"command":"normalize","foundation":"ru","foundations":ru,"network":"x:\n  и\n    a x\n    b x\n"}),
    );
    assert_eq!(r["facts"], 2);
    assert_eq!(r["lino"], "x:\n  и\n    a x\n    b x\n");
}

#[test]
fn lint_reports_names_defined_twice() {
    let r = run_value(
        &json!({"command":"lint","network":{"a":"x: a x\nx: b x\n","b":"x:\n  and\n    a x\n    b x\n"}}),
    );
    assert_eq!(r["clean"], false);
    assert_eq!(
        r["redefinitions"],
        json!([{"context":"a","parent":"","id":"x","count":2}])
    );
    let r = run_value(&json!({"command":"lint","network":"x:\n  and\n    a x\n    b x\n"}));
    assert_eq!(r["clean"], true);
    // A description is not a second definition.
    let r = run_value(&json!({"command":"lint","network":"x: a x\n  b x\nx\n  p o\n"}));
    assert_eq!(r["clean"], true);
}

#[test]
fn rendering_reports_the_foundation_of_the_rendered_text() {
    let r = run_value(
        &json!({"command":"render","network":"m: rule (and ($x: man $x) (alive $x)) ($x: mortal $x)\n","lexicon":"ru: lexicon ru\nru.rule: правило rule\nru.and: и and\n","base":"ru"}),
    );
    assert_eq!(r["lossless"], true, "{r}");
    assert_eq!(r["foundation"], "core.ru");
    assert_eq!(
        r["lino"],
        "m: правило (и ($x: man $x) (alive $x)) ($x: mortal $x)\n"
    );
    let back = run_value(
        &json!({"command":"prove","foundation":"core.ru","foundations":r["foundation_lino"],"network":{"k":r["lino"],"facts":"socrates: man socrates\n(alive socrates)\n"},"goal":"socrates: mortal socrates"}),
    );
    assert_eq!(back["verdict"], "proven", "{back}");
}
