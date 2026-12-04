//! `ConceptNet` assertions: the tab-separated table the project publishes.
//!
//! A line of the table is
//! `assertion-uri <tab> relation <tab> start <tab> end <tab> json`, and an
//! edge is one link that describes its start:
//!
//! ```text
//! /a/[/r/IsA/,/c/en/cat/,/c/en/animal/]  /r/IsA  /c/en/cat  /c/en/animal  {"weight": 2.0}
//! cn.c/en/cat
//!   cn.r/IsA cn.c/en/animal
//! ```
//!
//! A table of only `relation`, `start` and `end` is read the same way. A
//! node that is an absolute URL (the targets of `/r/ExternalURL`) is that
//! IRI, so `http://dbpedia.org/resource/Cat` is `dbr.Cat` here as in every
//! other import. The weight of an edge, its sources and its surface text
//! say something about the assertion and not about the concepts; they are
//! not read, and how many edges had them is reported.

use super::names::{is_absolute, Node, Sink};
use super::ImportError;

const CONCEPTNET: &str = "http://conceptnet.io";

fn node(path: &str, line: usize) -> Result<Node, ImportError> {
    if path.starts_with('/') {
        Ok(Node::iri(format!("{CONCEPTNET}{path}")))
    } else if is_absolute(path) {
        Ok(Node::iri(path))
    } else {
        Err(ImportError::at(
            line,
            format!("`{path}` is neither a ConceptNet path (`/c/en/cat`) nor an absolute URL"),
        ))
    }
}

/// Read a `ConceptNet` assertion table into `sink`.
pub fn read(text: &str, sink: &mut Sink) -> Result<(), ImportError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (at, row) in text.lines().enumerate() {
        let line = at + 1;
        let row = row.trim_end_matches('\r');
        if row.trim().is_empty() {
            continue;
        }
        let columns: Vec<&str> = row.split('\t').map(str::trim).collect();
        let edge = if columns[0].starts_with("/a/") {
            &columns[1..]
        } else {
            &columns[..]
        };
        let [relation, start, end, more @ ..] = edge else {
            return Err(ImportError::at(
                line,
                "an edge is `relation`, `start` and `end` separated by tabs, with the assertion's URI before them or not",
            ));
        };
        let Node::Iri(relation) = node(relation, line)? else {
            unreachable!("`node` only makes IRIs")
        };
        sink.triple(&node(start, line)?, &relation, &node(end, line)?, None);
        if more.iter().any(|column| !column.is_empty()) {
            sink.count("edges whose weight, sources and surface text were not read");
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/internal/import/conceptnet.rs"]
mod tests;
