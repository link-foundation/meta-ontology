//! Tests of the loader: how the two spellings of the dictionary are read.

use super::*;

#[test]
fn embedded_catalog_matches_the_on_disk_default() {
    let embedded = load_embedded().expect("embedded dataset");
    let disk = load_from_dir("data").expect("data directory");
    assert_eq!(
        embedded.to_json_pretty().expect("embedded document"),
        disk.to_json_pretty().expect("on-disk document")
    );
    assert_eq!(
        embedded.languages().collect::<Vec<_>>(),
        disk.languages().collect::<Vec<_>>()
    );
}

fn parse(text: &str) -> Vec<LiNo<String>> {
    parse_lino_to_links(text)
        .expect("fixture parses")
        .into_iter()
        .map(flatten_group)
        .collect()
}

fn loaded(text: &str) -> Ontology {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "meta-ontology-loader-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("statements.lino");
    std::fs::write(&path, text).unwrap();
    let mut ontology = Ontology::default();
    load_file(&path, &mut ontology).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    ontology
}

#[test]
fn a_definition_and_its_descriptions_are_one_concept() {
    let ontology = loaded(concat!(
        "thing: concept thing\n",
        "  label Thing\n",
        "  definition thing is something or someone\n",
        "  mapping schema.Thing\n",
        "  defines concept\n",
        "concept: concept concept\n",
        "thing\n",
        "  owner link_foundation\n",
        "  tag foundational\n",
        "ru: lexicon ru\n",
        "  label Russian\n",
        "ru.thing: вещь thing\n",
        "github: allowlist proper noun GitHub\n",
    ));
    let names: Vec<&String> = ontology.concepts.keys().collect();
    assert_eq!(names, ["concept", "thing"], "a language is not a concept");
    let thing = &ontology.concepts["thing"];
    assert_eq!(thing.label, "Thing");
    assert_eq!(thing.definitions.len(), 1);
    assert_eq!(thing.mappings[0].external, "schema.Thing");
    assert_eq!(thing.governance.owners, ["link_foundation"]);
    assert_eq!(thing.governance.tags, ["foundational"]);
    assert_eq!(thing.exponents["ru"], "вещь");
    // The concept is where its definition is, not where it is described.
    assert_eq!(thing.provenance.source_line, 1);
    let [relationship] = ontology.relationships.as_slice() else {
        panic!("{:?}", ontology.relationships);
    };
    assert_eq!(relationship.kind, "defines");
    assert_eq!(relationship.provenance.source_line, 1);
    assert!(ontology.allowlist.contains("github"));
    assert!(ontology.languages.contains("ru"));
}

#[test]
fn an_and_block_written_before_the_distinction_reads_the_same() {
    let block = loaded("thing:\n  and\n    concept thing\n    label Thing\n    tag old\n");
    let lines = loaded("thing: concept thing\n  label Thing\n  tag old\n");
    assert_eq!(block.concepts["thing"].label, lines.concepts["thing"].label);
    assert_eq!(
        block.concepts["thing"].governance.tags,
        lines.concepts["thing"].governance.tags
    );
    // A record in parentheses is still a record, not a description.
    let record = loaded("(thing (label Thing))\n");
    assert_eq!(record.concepts["thing"].label, "Thing");
}

#[test]
fn multi_line_records_read_like_single_line_records() {
    let single = parse("(link (label Link) (definition link is a connection))\n");
    let multi = parse("(link\n  (label Link)\n  (definition link is a connection))\n");
    assert_eq!(single, multi);
    let single = parse("(governance thing (owner link_foundation) (tag foundational))\n");
    let multi = parse("(governance thing\n  (owner link_foundation)\n  (tag foundational))\n");
    assert_eq!(single, multi);
}

#[test]
fn single_line_shapes_are_left_alone() {
    for text in [
        "(mapping thing ~ owl_Thing)\n",
        "(allowlist a (reason english article))\n",
        "(dataset (schema_version 1))\n",
    ] {
        let raw = parse_lino_to_links(text).expect("fixture parses");
        assert_eq!(parse(text), raw);
    }
}

#[test]
fn a_one_line_description_does_not_move_the_definition() {
    // `thing (tag one-line)` is a record by its shape, and a record alone
    // declares its concept where it stands. Here the name has a definition,
    // so the record describes it and the concept stays where it is defined.
    let later = "thing: concept thing\n  label Thing\nfiller: concept filler\nthing (alias item)\n";
    let thing = &loaded(later).concepts["thing"];
    assert_eq!(thing.provenance.source_line, 1);
    assert_eq!(thing.aliases, ["item"]);

    let earlier = "(thing (alias item))\nfiller: concept filler\nthing: concept thing\n";
    let thing = &loaded(earlier).concepts["thing"];
    assert_eq!(thing.provenance.source_line, 3);
    assert_eq!(thing.aliases, ["item"]);

    // Without a definition the record is the declaration, as it always was.
    let record = "filler: concept filler\n(thing (alias item))\n";
    assert_eq!(loaded(record).concepts["thing"].provenance.source_line, 2);
}

#[test]
fn a_language_is_one_wherever_it_is_declared() {
    // What describes a language is no concept and its words are exponents,
    // whether `ru: lexicon ru` stands above those lines or below them.
    let above = "thing: concept thing\nru: lexicon ru\n  label Russian\nru.thing: вещь thing\n";
    let below = "thing: concept thing\nru.thing: вещь thing\nru\n  label Russian\nru: lexicon ru\n";
    for text in [above, below] {
        let ontology = loaded(text);
        assert_eq!(ontology.concepts.keys().collect::<Vec<_>>(), ["thing"]);
        assert_eq!(ontology.languages().collect::<Vec<_>>(), ["ru"]);
        assert_eq!(ontology.concepts["thing"].exponents["ru"], "вещь");
        assert_eq!(ontology.relationships.len(), 0);
    }
}
