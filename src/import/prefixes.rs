//! The table of prefixes every import knows, as links.
//!
//! A namespace IRI in the table is written `prefix.local` by every import,
//! whichever document it came from, so that ontologies meet on the names
//! they share. The built-in table is `networks/prefixes/well-known.lino`,
//! compiled in; another table, written the same way, replaces it
//! ([`super::Options::prefix_table`], `--prefix-table` on the command line,
//! `prefix_table` in the API), and the caller's own prefixes
//! ([`super::Options::prefixes`]) win over either.
//!
//! A table is Links Notation: each prefix is described by the namespace it
//! stands for, as an import writes the prefixes it used,
//!
//! ```text
//! rdfs
//!   namespace 'http://www.w3.org/2000/01/rdf-schema#'
//! ```
//!
//! or defined by it (`rdfs: namespace 'http://...'`). Its other links are
//! not read. The table is read in order: when a prefix is given two
//! namespaces (Schema.org, published under both spellings of one address),
//! both are written with it, and the first one is the one it stands for.

use std::sync::{Arc, OnceLock};

use crate::kernel::{Network, Term};

/// The built-in table, as Links Notation.
pub const WELL_KNOWN_LINO: &str = include_str!("../../networks/prefixes/well-known.lino");

/// A table of `(prefix, namespace IRI)` pairs, in the order they were given.
pub type Table = Arc<[(String, String)]>;

/// The built-in table: [`WELL_KNOWN_LINO`], read once.
///
/// # Panics
///
/// Never: the built-in table is tested to read.
#[must_use]
pub fn well_known() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| read(WELL_KNOWN_LINO).expect("the built-in prefix table reads"))
}

/// The `(prefix, namespace)` a link of a table gives, if it gives one.
fn entry(source: &Term, word: &Term, target: &Term) -> Option<(String, String)> {
    match (source.as_name(), word.as_name(), target.as_name()) {
        (Some(prefix), Some("namespace"), Some(namespace)) => {
            Some((prefix.to_owned(), namespace.to_owned()))
        }
        _ => None,
    }
}

/// The prefixes the links of `net` give, in order, each pair once.
#[must_use]
pub fn of_network(net: &Network) -> Vec<(String, String)> {
    let mut table = Vec::new();
    for fact in net.facts() {
        let d = &fact.duplet;
        let found = if d.is_anonymous() {
            match &d.target {
                Term::Pair(word, namespace) => entry(&d.source, word, namespace),
                _ => None,
            }
        } else {
            entry(&d.id, &d.source, &d.target)
        };
        if let Some(pair) = found {
            if !table.contains(&pair) {
                table.push(pair);
            }
        }
    }
    table
}

/// Read a table written as Links Notation.
///
/// # Errors
///
/// When `text` is not Links Notation, or gives no prefix at all (a file
/// that was meant to be a table and is not one).
pub fn read(text: &str) -> Result<Table, String> {
    let net = Network::from_lino("prefixes", text).map_err(|e| e.to_string())?;
    let table = of_network(&net);
    if table.is_empty() {
        return Err("a prefix table gives no prefix (`p` described by `namespace <IRI>`)".into());
    }
    Ok(table.into())
}

/// The table as Links Notation that [`read`] reads back.
#[must_use]
pub fn to_lino(table: &[(String, String)]) -> String {
    let mut out = String::new();
    for (prefix, namespace) in table {
        out.push_str(&Term::name(prefix).to_string());
        out.push_str("\n  namespace ");
        out.push_str(&Term::name(namespace).to_string());
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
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
}
