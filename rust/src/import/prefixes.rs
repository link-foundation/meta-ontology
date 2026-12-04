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
pub const WELL_KNOWN_LINO: &str = include_str!("../../../networks/prefixes/well-known.lino");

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
#[path = "../../tests/internal/import/prefixes.rs"]
mod tests;
