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
mod tests {
    use super::super::{import, Format, Options};

    #[test]
    fn an_edge_is_a_link_that_describes_its_start() {
        let text = "/a/[/r/IsA/,/c/en/cat/,/c/en/animal/]\t/r/IsA\t/c/en/cat\t/c/en/animal\t{\"weight\": 2.0}\n\
                    \n\
                    /r/RelatedTo\t/c/en/cat\t/c/fr/chat\r\n\
                    /a/[/r/ExternalURL/,/c/en/cat/,http://dbpedia.org/resource/Cat/]\t/r/ExternalURL\t/c/en/cat\thttp://dbpedia.org/resource/Cat\t{}\n\
                    /r/IsA\t/c/en/cat\t/c/en/animal\n";
        let imported = import(Format::ConceptNet, text, &Options::named("cn")).unwrap();
        let links: Vec<String> = imported.links.iter().map(|(_, d)| d.to_string()).collect();
        assert_eq!(
            links,
            [
                "(cn.c/en/cat (cn.r/IsA cn.c/en/animal))",
                "(cn.c/en/cat (cn.r/RelatedTo cn.c/fr/chat))",
                "(cn.c/en/cat (cn.r/ExternalURL dbr.Cat))",
                "cn: namespace 'http://conceptnet.io/'",
                "dbr: namespace 'http://dbpedia.org/resource/'",
            ]
        );
        assert_eq!(imported.statements, 4);
        assert_eq!(
            imported.notes,
            ["edges whose weight, sources and surface text were not read: 2"]
        );
    }

    #[test]
    fn a_line_that_is_not_an_edge_is_an_error_with_its_line() {
        let error = |text: &str| {
            import(Format::ConceptNet, text, &Options::named("cn"))
                .unwrap_err()
                .to_string()
        };
        assert_eq!(
            error("/r/IsA\t/c/en/cat\t/c/en/animal\n/r/IsA\t/c/en/cat\n"),
            "line 2: an edge is `relation`, `start` and `end` separated by tabs, with the assertion's URI before them or not"
        );
        assert_eq!(
            error("/r/IsA\tcat\t/c/en/animal\n"),
            "line 1: `cat` is neither a ConceptNet path (`/c/en/cat`) nor an absolute URL"
        );
    }
}
