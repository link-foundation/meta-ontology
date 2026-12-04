use crate::loader::load_from_dir;

fn data_dir() -> std::path::PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    std::path::PathBuf::from(manifest_dir).join("data")
}

#[test]
fn loads_seed_data() {
    let o = load_from_dir(data_dir()).expect("load");
    assert!(o.find("thing").is_some(), "thing must be in seed data");
    assert!(o.find("concept").is_some(), "concept must be in seed data");
    assert!(o.find("link").is_some(), "link must be in seed data");
    assert!(
        o.find("language").is_some(),
        "the language concept must not be treated as a language declaration"
    );
    assert!(
        o.find("relation").is_some(),
        "the relation concept must not be treated as an edge declaration"
    );
    assert!(
        o.find("exponent").is_some(),
        "the exponent concept must not be treated as an exponent declaration"
    );
    assert!(
        o.find("dataset").is_some(),
        "the dataset concept must not be treated as schema metadata"
    );
    assert!(
        o.find("governance").is_some(),
        "the governance concept must not be treated as governance metadata"
    );
}

#[test]
fn cycle_exists_thing_concept_thing() {
    let o = load_from_dir(data_dir()).expect("load");
    // Walk neighbours of `thing` — `concept` should be reachable, and
    // walking from `concept` should reach `thing` again, completing a
    // cycle. We only need to assert one step each direction.
    let from_thing: Vec<&str> = o.neighbors("thing").map(|c| c.name.as_str()).collect();
    assert!(
        from_thing.contains(&"concept"),
        "thing -> concept must exist, got {from_thing:?}"
    );
    let from_concept: Vec<&str> = o.neighbors("concept").map(|c| c.name.as_str()).collect();
    assert!(
        from_concept.contains(&"thing"),
        "concept -> thing must exist (cycle), got {from_concept:?}"
    );
}

#[test]
fn nsm_primes_present() {
    let o = load_from_dir(data_dir()).expect("load");
    for prime in [
        "i", "you", "someone", "people", "body", "kind", "part", "this", "other", "one", "two",
        "good", "bad", "big", "small", "know", "think", "want", "feel", "see", "hear", "say",
        "words", "true", "do", "happen", "move", "live", "die", "now", "here", "not", "if", "very",
        "more", "like",
    ] {
        assert!(o.find(prime).is_some(), "missing NSM prime: {prime}");
    }
}

#[test]
fn multiple_definitions_preserved() {
    let o = load_from_dir(data_dir()).expect("load");
    let thing = o.find("thing").expect("thing");
    assert!(
        thing.definitions.len() >= 2,
        "thing must have multiple definitions, got {}",
        thing.definitions.len()
    );
}

#[test]
fn english_exponents_loaded() {
    let o = load_from_dir(data_dir()).expect("load");
    let lang_codes: Vec<&str> = o.languages().collect();
    assert!(
        lang_codes.contains(&"en"),
        "english must be present, got {lang_codes:?}"
    );
}

#[test]
fn allowlist_rejects_non_listed_word() {
    let o = load_from_dir(data_dir()).expect("load");
    assert!(o.is_allowed("github"));
    assert!(!o.is_allowed("totallyimaginarywordxyz"));
}
