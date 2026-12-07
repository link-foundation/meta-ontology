//! Round-trip a finite statement through equivalent natural and formal forms.

use meta_ontology::import::{api, import, Format, Options};
use meta_ontology::kernel::{parse_duplet, Derivation, Network, Term, Verdict};
use serde_json::json;

const GRAMMARS: [(&str, &str); 4] = [
    ("parser", include_str!("../networks/grammar/parser.lino")),
    ("english", include_str!("../networks/grammar/en.lino")),
    ("spanish", include_str!("../networks/grammar/es.lino")),
    ("profile", include_str!("ontology-roundtrip/profile.lino")),
];

fn derive(text: &str) -> Derivation {
    let mut network = Network::new();
    for (name, data) in GRAMMARS {
        network.absorb(name, data).unwrap();
    }
    let input = import(Format::Text, text, &Options::named("source")).unwrap();
    for (context, fact) in input.links {
        network.insert(fact, &context);
    }
    let result = network.saturate(network.bounds());
    assert_eq!(result.stop, meta_ontology::kernel::Stop::FixedPoint);
    assert_eq!(result.truncated, 0);
    result
}

fn only_value(derivation: &Derivation, property: &str) -> Term {
    let source = Term::name("source.1");
    let mut values = derivation.network.with_source(&source).filter_map(|fact| {
        let Term::Pair(key, value) = &fact.duplet.target else {
            return None;
        };
        (key.as_name() == Some(property)).then_some(value.as_ref())
    });
    let value = values.next().expect("a value in the admitted profile");
    assert!(values.next().is_none());
    value.clone()
}

fn translate(text: &str, target: &str) -> String {
    let derivation = derive(text);
    let tree = only_value(&derivation, target);
    let result = api::run_value(&json!({"command": "emit", "tree": tree.to_string()}));
    let emitted = result["text"].as_str().expect("an emittable tree");
    let reparsed = derive(emitted);
    assert_eq!(
        only_value(&derivation, "meaning"),
        only_value(&reparsed, "meaning")
    );
    let goal = parse_duplet(&format!("(source.1 (parse {tree}))")).unwrap();
    assert_eq!(reparsed.prove(&goal).verdict, Verdict::Proven);
    emitted.to_owned()
}

fn main() {
    let source = "The cat sleeps.";
    let spanish = translate(source, "written.es");
    let formal = translate(&spanish, "written.predicate");
    let english = translate(&formal, "written.en");
    println!("{source} → {spanish} → {formal} → {english}");
}

#[test]
fn finite_interpretation_round_trips_source_target_pairs() {
    let columns = ["written.en", "written.es", "written.predicate"];
    for forms in [
        ["the cat sleeps .", "el gato duerme .", "sleep ( cat )"],
        ["the dog runs .", "el perro corre .", "run ( dog )"],
    ] {
        for source in forms {
            for (target, emitted) in columns.into_iter().zip(forms) {
                assert_eq!(translate(source, target), emitted);
            }
        }
    }
    let sleep = derive("the cat sleeps.");
    let run = derive("run(dog)");
    assert_ne!(only_value(&sleep, "meaning"), only_value(&run, "meaning"));
}
