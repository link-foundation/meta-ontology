use super::super::names::is_label;
use super::*;
use std::collections::{HashMap, HashSet};

#[test]
fn the_built_in_table_gives_a_prefix_to_one_namespace() {
    let table = well_known();
    assert!(table.len() >= 70, "{}", table.len());
    assert_eq!(table[0].0, "rdf");
    let mut namespaces = HashSet::new();
    let mut labels: HashMap<&str, &str> = HashMap::new();
    for (label, namespace) in table.iter() {
        assert!(is_label(label), "{label}");
        assert!(namespaces.insert(namespace), "{namespace} is listed twice");
        let first = labels.entry(label).or_insert(namespace);
        // Schema.org is published under both spellings of one address.
        assert!(
            *first == namespace || label == "schema",
            "{label} names {first} and {namespace}"
        );
    }
    assert_eq!(labels["schema"], "https://schema.org/");
}

#[test]
fn a_table_reads_back_from_its_own_writing() {
    let table = well_known();
    assert_eq!(&read(&to_lino(table)).unwrap(), table);
}

#[test]
fn a_prefix_is_described_or_defined_and_other_links_are_not_read() {
    let table = read(
        "tables: context tables\n\
         # a comment\n\
         ex\n  namespace 'http://example.org/'\n  label 'Example'\n\
         zoo: namespace 'http://zoo.example/'\n\
         ex\n  namespace 'http://example.org/'\n",
    )
    .unwrap();
    assert_eq!(
        &*table,
        [
            ("ex".to_owned(), "http://example.org/".to_owned()),
            ("zoo".to_owned(), "http://zoo.example/".to_owned()),
        ]
    );
    assert!(read("a: b c\n").unwrap_err().contains("no prefix"));
    assert!(read("(unclosed\n").is_err());
}
