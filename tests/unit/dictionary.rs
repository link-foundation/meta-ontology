//! The concept dictionary under `data/` is written like every network of
//! the kernel: one definition per name, statements listed under `and`.
//! The loader reads that form, and still reads the earlier records.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use meta_ontology::loader::load_from_dir;
use meta_ontology::Ontology;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn load(files: &[(&str, &str)]) -> Ontology {
    let dir = tempfile::tempdir().expect("temp dir");
    for (name, text) in files {
        fs::write(dir.path().join(name), text).expect("write fixture");
    }
    load_from_dir(dir.path()).expect("fixture loads")
}

const STATEMENTS: &str = "\
dataset: schema_version 2
thing:
  and
    concept thing
    label Thing
    origin lino
    alias entity
    definition thing is something or someone
    mapping owl.Thing
    mapping schema.Thing <
    owner link_foundation
    tag foundational
    defines concept
dont_want:
  and
    concept dont_want
    label \"don't want\"
concept: concept concept
";

#[test]
fn a_definition_reads_as_a_concept_record() {
    let o = load(&[("a.lino", STATEMENTS)]);
    assert_eq!(o.schema_version(), 2);
    assert_eq!(o.len(), 3);
    let thing = o.find("thing").expect("thing");
    assert_eq!(thing.label, "Thing");
    assert_eq!(thing.origin, "lino");
    assert_eq!(thing.aliases, ["entity"]);
    assert_eq!(
        thing.definitions[0].words,
        ["thing", "is", "something", "or", "someone"]
    );
    let mappings: Vec<(&str, &str)> = thing
        .mappings
        .iter()
        .map(|m| (m.external.as_str(), m.kind.as_str()))
        .collect();
    assert_eq!(mappings, [("owl.Thing", "~"), ("schema.Thing", "<")]);
    assert_eq!(thing.governance.owners, ["link_foundation"]);
    assert_eq!(thing.governance.tags, ["foundational"]);
    assert_eq!(o.find("dont_want").expect("dont_want").label, "don't want");
    // The one-line form is the same definition with one member.
    assert!(o.find("concept").is_some());
}

#[test]
fn a_statement_that_is_not_a_field_is_a_relation() {
    let o = load(&[("a.lino", STATEMENTS)]);
    let relations: Vec<(&str, &str, &str)> = o
        .relationships()
        .map(|r| (r.from.as_str(), r.kind.as_str(), r.to.as_str()))
        .collect();
    assert_eq!(
        relations,
        [("meta-ontology:thing", "defines", "meta-ontology:concept")]
    );
}

#[test]
fn a_definition_records_the_line_it_starts_on() {
    let o = load(&[("a.lino", STATEMENTS)]);
    assert_eq!(o.find("thing").expect("thing").provenance.source_line, 2);
    assert_eq!(
        o.find("dont_want")
            .expect("dont_want")
            .provenance
            .source_line,
        14
    );
    assert_eq!(
        o.find("concept").expect("concept").provenance.source_line,
        18
    );
}

#[test]
fn statements_about_a_concept_may_live_in_another_file() {
    let o = load(&[
        (
            "a.lino",
            "thing:\n  and\n    concept thing\n    label Thing\n",
        ),
        (
            "b.lino",
            "thing:\n  and\n    mapping owl.Thing\n    mapping wd.Q35120\n",
        ),
        ("c.lino", "thing: mapping owl.Thing\n"),
    ]);
    let thing = o.find("thing").expect("thing");
    assert!(thing.provenance.source_uri.ends_with("a.lino"));
    assert_eq!(thing.provenance.source_line, 1);
    let external: Vec<&str> = thing.mappings.iter().map(|m| m.external.as_str()).collect();
    // A mapping stated twice is one mapping.
    assert_eq!(external, ["owl.Thing", "wd.Q35120"]);
}

#[test]
fn an_exponent_table_is_a_lexicon() {
    let o = load(&[
        (
            "a.lino",
            "i: concept i\nthe_same:\n  and\n    concept the_same\n    label 'the same'\n",
        ),
        (
            "ru.lino",
            "ru:\n  and\n    lexicon ru\n    label Russian\n    coverage full\nru.i: я i\nru.the_same: 'то же самое' the_same\n",
        ),
    ]);
    assert_eq!(o.languages().collect::<Vec<_>>(), ["ru"]);
    assert_eq!(o.find("i").expect("i").exponents["ru"], "я");
    assert_eq!(
        o.find("the_same").expect("the_same").exponents["ru"],
        "то же самое"
    );
    // The language itself is not a concept of the dictionary.
    assert!(o.find("ru").is_none());
    assert_eq!(o.len(), 2);
}

#[test]
fn allowed_words_are_statements_too() {
    let o = load(&[(
        "a.lino",
        "github: allowlist proper noun GitHub\n\"app's\": allowlist possessive of app\n",
    )]);
    assert!(o.is_allowed("github"));
    assert!(o.is_allowed("app's"));
    assert!(!o.is_allowed("gitlab"));
    assert_eq!(o.len(), 0);
}

#[test]
fn the_earlier_records_still_load_and_mean_the_same() {
    let records = "\
(dataset (schema_version 2))
(thing
  (label Thing)
  (origin lino)
  (alias entity)
  (definition thing is something or someone))
(concept (label Concept))
(mapping thing ~ owl.Thing)
(mapping thing < schema.Thing)
(governance thing (owner link_foundation) (tag foundational))
(relation thing defines concept)
(language ru)
(exponent thing ru вещь)
(allowlist github (reason proper noun GitHub))
";
    let statements = "\
dataset: schema_version 2
thing:
  and
    concept thing
    label Thing
    origin lino
    alias entity
    definition thing is something or someone
    mapping owl.Thing
    mapping schema.Thing <
    owner link_foundation
    tag foundational
    defines concept
concept:
  and
    concept concept
    label Concept
ru: lexicon ru
ru.thing: вещь thing
github: allowlist proper noun GitHub
";
    let old = load(&[("a.lino", records)]);
    let new = load(&[("a.lino", statements)]);
    assert_eq!(old.schema_version(), new.schema_version());
    assert_eq!(
        old.names().collect::<Vec<_>>(),
        new.names().collect::<Vec<_>>()
    );
    for name in old.names() {
        let (a, b) = (old.find(name).expect("old"), new.find(name).expect("new"));
        assert_eq!(a.id, b.id, "{name}");
        assert_eq!(a.label, b.label, "{name}");
        assert_eq!(a.origin, b.origin, "{name}");
        assert_eq!(a.aliases, b.aliases, "{name}");
        assert_eq!(a.definitions, b.definitions, "{name}");
        assert_eq!(a.mappings, b.mappings, "{name}");
        assert_eq!(a.exponents, b.exponents, "{name}");
        assert_eq!(a.governance, b.governance, "{name}");
    }
    let relations = |o: &Ontology| -> Vec<(String, String, String)> {
        o.relationships()
            .map(|r| {
                (
                    r.from.as_str().to_owned(),
                    r.kind.clone(),
                    r.to.as_str().to_owned(),
                )
            })
            .collect()
    };
    assert_eq!(relations(&old).len(), 1);
    assert_eq!(relations(&old), relations(&new));
    assert_eq!(
        old.languages().collect::<Vec<_>>(),
        new.languages().collect::<Vec<_>>()
    );
    assert!(old.is_allowed("github") && new.is_allowed("github"));
}

#[test]
fn a_file_may_mix_both_spellings() {
    let o = load(&[(
        "a.lino",
        "(thing (label Thing))\nconcept:\n  and\n    concept concept\n    label Concept\n(mapping concept ~ skos.Concept)\n",
    )]);
    assert_eq!(o.len(), 2);
    assert_eq!(
        o.find("concept").expect("concept").mappings[0].external,
        "skos.Concept"
    );
}

#[test]
fn a_tab_indented_definition_is_refused() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::write(
        dir.path().join("a.lino"),
        "thing:\n\tand\n\t\tconcept thing\n\t\tlabel Thing\n",
    )
    .expect("write fixture");
    let error = load_from_dir(dir.path()).expect_err("tabs are not indentation");
    assert!(error.to_string().contains("tab"), "{error}");
}

/// The bootstrap words of issue #11 are concepts of the dictionary, with
/// definitions, and not merely words that are let through.
#[test]
fn the_seed_words_of_the_core_are_dictionary_concepts() {
    let o = load_from_dir(data_dir()).expect("load");
    for word in [
        "link", "type", "concept", "term", "object", "class", "merge",
    ] {
        let concept = o
            .find(word)
            .unwrap_or_else(|| panic!("`{word}` is not a concept"));
        assert!(!concept.definitions.is_empty(), "{word}");
        assert!(!o.is_allowed(word), "`{word}` is also on the allow-list");
    }
}

/// The concepts that are circular in the published ontologies each name at
/// least one of their counterparts there, under the name an import of that
/// ontology gives it: a mapping points at a node, not at a spelling.
#[test]
fn the_circular_concepts_are_mapped_to_names_the_importers_write() {
    let o = load_from_dir(data_dir()).expect("load");
    for word in [
        "thing",
        "class",
        "property",
        "relation",
        "concept",
        "set",
        "entity",
        "link",
        "reference",
        "name",
    ] {
        let concept = o.find(word).expect(word);
        assert!(!concept.mappings.is_empty(), "`{word}` has no mapping");
    }
    let prefixes: BTreeSet<&str> = meta_ontology::import::names::WELL_KNOWN
        .iter()
        .map(|(prefix, _)| *prefix)
        .collect();
    let mut mappings = 0;
    for name in o.names() {
        for mapping in &o.find(name).expect("concept").mappings {
            mappings += 1;
            let (prefix, local) = mapping
                .external
                .split_once('.')
                .unwrap_or_else(|| panic!("`{}` has no prefix", mapping.external));
            assert!(prefixes.contains(prefix), "{}", mapping.external);
            assert!(!local.is_empty(), "{}", mapping.external);
        }
    }
    assert!(mappings >= 20, "{mappings} mappings");
}

/// Every language of the dictionary names every prime, in its own script.
/// The tables are read before the file that declares the primes, and the
/// words still reach their concepts.
#[test]
fn exponents_are_written_in_the_script_of_their_language() {
    let o = load_from_dir(data_dir()).expect("load");
    assert_eq!(o.languages().collect::<Vec<_>>(), ["en", "es", "ru"]);
    let mut primes = 0;
    for name in o.names() {
        let concept = o.find(name).expect("concept");
        if concept.exponents.is_empty() {
            continue;
        }
        primes += 1;
        assert_eq!(concept.origin, "nsm", "{name}");
        for language in ["en", "es", "ru"] {
            assert!(
                concept.exponents.contains_key(language),
                "{name} has no {language} exponent"
            );
        }
        let ru = &concept.exponents["ru"];
        assert!(
            ru.chars().all(|c| matches!(c, 'а'..='я' | 'ё' | ' ' | '-')),
            "{name}: {ru}"
        );
    }
    assert_eq!(primes, 65);
    assert_eq!(o.find("you").expect("you").exponents["es"], "tú");
    assert_eq!(o.find("i").expect("i").exponents["en"], "I");
}

/// A word that is a concept needs no place on the allow-list.
#[test]
fn no_concept_is_also_an_allowed_word() {
    let o = load_from_dir(data_dir()).expect("load");
    let both: Vec<&str> = o.names().filter(|name| o.is_allowed(name)).collect();
    assert!(both.is_empty(), "{both:?}");
}

/// The dictionary describes itself: every word of every definition is a
/// concept or an allowed word, as it is, lower-cased, or as one of the
/// trivial English lemmas the scanner of `check-words` tries.
#[test]
fn every_word_of_a_definition_is_a_concept_or_an_allowed_word() {
    let o = load_from_dir(data_dir()).expect("load");
    let mut unknown = Vec::new();
    for name in o.names() {
        for definition in &o.find(name).expect("concept").definitions {
            for word in &definition.words {
                let lower = word.to_lowercase();
                let lemmas = ["ies", "es", "s", "ed", "ing", "ly"]
                    .iter()
                    .filter_map(|suffix| lower.strip_suffix(suffix))
                    .flat_map(|stem| [stem.to_string(), format!("{stem}y")]);
                if !o.covers(&lower) && !lemmas.into_iter().any(|lemma| o.covers(&lemma)) {
                    unknown.push(format!("{name}: {word}"));
                }
            }
        }
    }
    assert!(unknown.is_empty(), "{unknown:#?}");
}
