//! RDF Turtle, N-Triples and N-Quads.
//!
//! Every N-Triples document is a Turtle document, and N-Quads is N-Triples
//! with an optional graph label, so one reader reads all three. It follows
//! the Turtle grammar of RDF 1.1: `@prefix`/`@base` and their SPARQL
//! spellings, prefixed names, `a`, `;` and `,` lists, blank node property
//! lists `[ ... ]`, collections `( ... )`, the four string forms with their
//! escapes, language tags, datatypes, and bare numbers and booleans.
//!
//! A collection is written out as the `rdf.first`/`rdf.rest` chain it stands
//! for. Quoted triples (`<< ... >>`, RDF 1.2) and `TriG` graph blocks are
//! not read; meeting one is an error that says so.

use std::collections::HashMap;

use super::names::{resolve, Node, Sink, RDF, XSD};
use super::scan::{hex_char, Scanner};
use super::{ImportError, Options};

/// Which member of the Turtle family is being read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    /// One triple per statement.
    NTriples,
    /// One triple per statement, with an optional graph label.
    NQuads,
    /// Full Turtle.
    Turtle,
}

/// How deep `[ ... ]` and `( ... )` may nest.
const MAX_DEPTH: usize = 128;

struct Reader<'a, 's> {
    scan: Scanner<'a>,
    dialect: Dialect,
    base: Option<String>,
    prefixes: HashMap<String, String>,
    sink: &'s mut Sink,
    depth: usize,
}

const fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-') || !c.is_ascii()
}

impl Reader<'_, '_> {
    /// Skip whitespace and `#` comments.
    fn skip(&mut self) {
        loop {
            self.scan.skip_whitespace();
            if self.scan.peek() == Some('#') {
                self.scan.take_while(|c| c != '\n');
            } else {
                return;
            }
        }
    }

    fn expect(&mut self, c: char, what: &str) -> Result<(), ImportError> {
        self.skip();
        if self.scan.peek() == Some(c) {
            self.scan.bump();
            Ok(())
        } else {
            Err(self.scan.error(format!(
                "expected `{c}` {what}, found {}",
                self.scan.excerpt()
            )))
        }
    }

    /// `<...>`, resolved against the base.
    fn iri_ref(&mut self) -> Result<String, ImportError> {
        self.scan.bump();
        if self.scan.peek() == Some('<') {
            return Err(self
                .scan
                .error("quoted triples (`<< ... >>`) are not supported"));
        }
        let mut iri = String::new();
        loop {
            match self.scan.bump() {
                Some('>') => break,
                Some('\\') => match self.scan.bump() {
                    Some('u') => iri.push(hex_char(&mut self.scan, 4)?),
                    Some('U') => iri.push(hex_char(&mut self.scan, 8)?),
                    _ => return Err(self.scan.error("only `\\u` escapes are allowed in an IRI")),
                },
                Some(c) if c.is_whitespace() || c == '<' => {
                    return Err(self.scan.error("an IRI is not closed with `>`"));
                }
                Some(c) => iri.push(c),
                None => return Err(self.scan.error("an IRI is not closed with `>`")),
            }
        }
        Ok(resolve(self.base.as_deref(), &iri))
    }

    /// Characters of a name in which a `.` may stand inside but not at the
    /// end (prefixes, local names, blank node labels).
    fn dotted(&mut self, local: bool) -> Result<String, ImportError> {
        let mut out = String::new();
        loop {
            match self.scan.peek() {
                Some(c) if is_name_char(c) || (local && c == ':') => {
                    out.push(c);
                    self.scan.bump();
                }
                Some('%') if local => {
                    // Percent-encoded characters are kept as they are written.
                    out.push('%');
                    self.scan.bump();
                }
                Some('\\') if local => {
                    self.scan.bump();
                    let c = self
                        .scan
                        .bump()
                        .ok_or_else(|| self.scan.error("a name ends in `\\`"))?;
                    out.push(c);
                }
                Some('.') => {
                    let after = self.scan.rest().trim_start_matches('.');
                    let dots = self.scan.rest().len() - after.len();
                    let goes_on = after.chars().next().is_some_and(|c| {
                        is_name_char(c) || (local && matches!(c, ':' | '%' | '\\'))
                    });
                    if !goes_on {
                        break;
                    }
                    for _ in 0..dots {
                        out.push('.');
                        self.scan.bump();
                    }
                }
                _ => break,
            }
        }
        Ok(out)
    }

    /// `prefix:local`, expanded with the declared prefixes.
    fn prefixed_name(&mut self) -> Result<String, ImportError> {
        let line = self.scan.line();
        let found = self.scan.excerpt();
        let prefix = self.dotted(false)?;
        if self.scan.peek() != Some(':') {
            return Err(ImportError::at(
                line,
                format!("expected an IRI, a prefixed name or a literal, found {found}"),
            ));
        }
        self.scan.bump();
        let local = self.dotted(true)?;
        let namespace = self.prefixes.get(&prefix).ok_or_else(|| {
            ImportError::at(line, format!("the prefix `{prefix}:` is not declared"))
        })?;
        Ok(format!("{namespace}{local}"))
    }

    fn iri(&mut self) -> Result<String, ImportError> {
        if self.scan.peek() == Some('<') {
            self.iri_ref()
        } else {
            self.prefixed_name()
        }
    }

    fn blank_label(&mut self) -> Result<Node, ImportError> {
        self.scan.bump();
        self.scan.bump();
        let label = self.dotted(false)?;
        if label.is_empty() {
            return Err(self.scan.error("a blank node has no label after `_:`"));
        }
        Ok(Node::Blank(label))
    }

    fn enter(&mut self) -> Result<(), ImportError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self
                .scan
                .error(format!("`[` and `(` are nested more than {MAX_DEPTH} deep")));
        }
        Ok(())
    }

    /// `[ predicate object ; ... ]`, or `[]`.
    fn blank_property_list(&mut self) -> Result<Node, ImportError> {
        self.enter()?;
        self.scan.bump();
        let node = self.sink.fresh();
        self.skip();
        if self.scan.peek() != Some(']') {
            self.predicate_object_list(&node)?;
        }
        self.expect(']', "to close `[`")?;
        self.depth -= 1;
        Ok(node)
    }

    /// `( item ... )` as an `rdf:first`/`rdf:rest` chain.
    fn collection(&mut self) -> Result<Node, ImportError> {
        self.enter()?;
        self.scan.bump();
        let mut items = Vec::new();
        loop {
            self.skip();
            match self.scan.peek() {
                Some(')') => {
                    self.scan.bump();
                    break;
                }
                None => return Err(self.scan.error("a collection is not closed with `)`")),
                _ => items.push(self.object()?),
            }
        }
        self.depth -= 1;
        Ok(list(self.sink, &items, None))
    }

    fn string(&mut self) -> Result<String, ImportError> {
        let quote = self.scan.bump().unwrap_or('"');
        let triple = format!("{quote}{quote}");
        let long = self.scan.eat(&triple);
        let mut out = String::new();
        loop {
            let Some(c) = self.scan.bump() else {
                return Err(self.scan.error("a string is not closed"));
            };
            if c == quote {
                if !long {
                    break;
                }
                if self.scan.eat(&triple) {
                    break;
                }
                out.push(c);
            } else if c == '\\' {
                out.push(match self.scan.bump() {
                    Some('t') => '\t',
                    Some('b') => '\u{8}',
                    Some('n') => '\n',
                    Some('r') => '\r',
                    Some('f') => '\u{c}',
                    Some('u') => hex_char(&mut self.scan, 4)?,
                    Some('U') => hex_char(&mut self.scan, 8)?,
                    Some(c @ ('"' | '\'' | '\\')) => c,
                    _ => return Err(self.scan.error("unknown escape in a string")),
                });
            } else if !long && matches!(c, '\n' | '\r') {
                return Err(self
                    .scan
                    .error("a string is not closed before the line ends"));
            } else {
                out.push(c);
            }
        }
        Ok(out)
    }

    fn literal(&mut self) -> Result<Node, ImportError> {
        let lexical = self.string()?;
        if self.scan.eat("@") {
            let tag = self
                .scan
                .take_while(|c| c.is_ascii_alphanumeric() || c == '-');
            if tag.is_empty() {
                return Err(self.scan.error("a language tag is empty"));
            }
            return Ok(Node::tagged(lexical, tag));
        }
        if self.scan.eat("^^") {
            let datatype = self.iri()?;
            return Ok(Node::typed(lexical, datatype));
        }
        Ok(Node::string(lexical))
    }

    /// A bare number: integer, decimal or double by its shape.
    fn number(&mut self) -> Result<Node, ImportError> {
        let start = self.scan.offset();
        if matches!(self.scan.peek(), Some('+' | '-')) {
            self.scan.bump();
        }
        let whole = self.scan.take_while(|c| c.is_ascii_digit()).len();
        let mut kind = "integer";
        let mut fraction = 0;
        if self.scan.peek() == Some('.') {
            let after = &self.scan.rest()[1..];
            let digits = after.chars().take_while(char::is_ascii_digit).count();
            let exponent = after[digits..].starts_with(['e', 'E']);
            if digits > 0 || (whole > 0 && exponent && exponent_follows(&after[digits..])) {
                self.scan.bump();
                fraction = self.scan.take_while(|c| c.is_ascii_digit()).len();
                kind = "decimal";
            }
        }
        if whole + fraction == 0 {
            return Err(self.scan.error("a number has no digits"));
        }
        if matches!(self.scan.peek(), Some('e' | 'E')) && exponent_follows(self.scan.rest()) {
            self.scan.bump();
            if matches!(self.scan.peek(), Some('+' | '-')) {
                self.scan.bump();
            }
            self.scan.take_while(|c| c.is_ascii_digit());
            kind = "double";
        }
        let lexical = self.scan.slice(start, self.scan.offset());
        Ok(Node::typed(lexical, format!("{XSD}{kind}")))
    }

    /// `true` or `false` when it is the whole word.
    fn boolean(&mut self) -> Option<Node> {
        for word in ["true", "false"] {
            if self.scan.starts_with(word)
                && !self.scan.rest()[word.len()..]
                    .chars()
                    .next()
                    .is_some_and(|c| is_name_char(c) || c == ':')
            {
                self.scan.eat(word);
                return Some(Node::typed(word, format!("{XSD}boolean")));
            }
        }
        None
    }

    fn subject(&mut self) -> Result<Node, ImportError> {
        match self.scan.peek() {
            Some('[') => self.blank_property_list(),
            Some('(') => self.collection(),
            Some('_') if self.scan.peek_second() == Some(':') => self.blank_label(),
            Some('"' | '\'') => Err(self
                .scan
                .error("a literal cannot be the subject of a triple")),
            Some('{') => Err(self
                .scan
                .error("graph blocks (`{ ... }`, TriG) are not supported; use N-Quads")),
            _ => self.iri().map(Node::Iri),
        }
    }

    fn object(&mut self) -> Result<Node, ImportError> {
        self.skip();
        match self.scan.peek() {
            Some('<') => self.iri_ref().map(Node::Iri),
            Some('[') => self.blank_property_list(),
            Some('(') => self.collection(),
            Some('_') if self.scan.peek_second() == Some(':') => self.blank_label(),
            Some('"' | '\'') => self.literal(),
            Some(c) if c.is_ascii_digit() || matches!(c, '+' | '-') => self.number(),
            Some('.') if self.scan.peek_second().is_some_and(|c| c.is_ascii_digit()) => {
                self.number()
            }
            _ => self
                .boolean()
                .map_or_else(|| self.prefixed_name().map(Node::Iri), Ok),
        }
    }

    fn verb(&mut self) -> Result<String, ImportError> {
        self.skip();
        if self.scan.peek() == Some('a')
            && !self
                .scan
                .peek_second()
                .is_some_and(|c| is_name_char(c) || matches!(c, ':' | '.'))
        {
            self.scan.bump();
            return Ok(format!("{RDF}type"));
        }
        self.iri()
    }

    fn predicate_object_list(&mut self, subject: &Node) -> Result<(), ImportError> {
        loop {
            let predicate = self.verb()?;
            loop {
                let object = self.object()?;
                self.sink.triple(subject, &predicate, &object, None);
                self.skip();
                if self.scan.peek() == Some(',') {
                    self.scan.bump();
                } else {
                    break;
                }
            }
            let mut more = false;
            while self.scan.peek() == Some(';') {
                self.scan.bump();
                self.skip();
                more = true;
            }
            if !more || matches!(self.scan.peek(), Some('.' | ']') | None) {
                return Ok(());
            }
        }
    }

    /// One N-Triples or N-Quads statement.
    fn quad(&mut self) -> Result<(), ImportError> {
        let subject = self.subject()?;
        let predicate = self.verb()?;
        let object = self.object()?;
        self.skip();
        let graph = match self.scan.peek() {
            Some('.') | None => None,
            Some(_) if self.dialect == Dialect::NTriples => None,
            Some('_') if self.scan.peek_second() == Some(':') => Some(self.blank_label()?),
            Some(_) => Some(Node::Iri(self.iri()?)),
        };
        self.sink
            .triple(&subject, &predicate, &object, graph.as_ref());
        self.expect('.', "to end the statement")
    }

    fn prefix_directive(&mut self) -> Result<(), ImportError> {
        self.skip();
        let label = self.dotted(false)?;
        if self.scan.peek() != Some(':') {
            return Err(self
                .scan
                .error("expected `prefix:` in a prefix declaration"));
        }
        self.scan.bump();
        self.skip();
        if self.scan.peek() != Some('<') {
            return Err(self.scan.error("expected `<IRI>` in a prefix declaration"));
        }
        let namespace = self.iri_ref()?;
        self.sink.namer.declare(&label, &namespace);
        self.prefixes.insert(label, namespace);
        Ok(())
    }

    fn base_directive(&mut self) -> Result<(), ImportError> {
        self.skip();
        if self.scan.peek() != Some('<') {
            return Err(self.scan.error("expected `<IRI>` in a base declaration"));
        }
        self.base = Some(self.iri_ref()?);
        Ok(())
    }

    /// The SPARQL spelling of a directive: the word, then white space.
    fn keyword(&mut self, word: &str) -> bool {
        let rest = self.scan.rest();
        let follows = rest.len() > word.len()
            && rest.is_char_boundary(word.len())
            && rest[..word.len()].eq_ignore_ascii_case(word)
            && rest[word.len()..]
                .chars()
                .next()
                .is_some_and(|c| c.is_whitespace() || c == '<');
        follows && self.scan.eat_ignoring_case(word)
    }

    fn statement(&mut self) -> Result<(), ImportError> {
        if self.scan.eat("@prefix") {
            self.prefix_directive()?;
            return self.expect('.', "to end `@prefix`");
        }
        if self.scan.eat("@base") {
            self.base_directive()?;
            return self.expect('.', "to end `@base`");
        }
        if self.keyword("PREFIX") {
            return self.prefix_directive();
        }
        if self.keyword("BASE") {
            return self.base_directive();
        }
        if self.dialect != Dialect::Turtle {
            return self.quad();
        }
        let bracket = self.scan.peek() == Some('[');
        let subject = self.subject()?;
        self.skip();
        // `[ p o ] .` is a statement on its own.
        if !(bracket && self.scan.peek() == Some('.')) {
            self.predicate_object_list(&subject)?;
        }
        self.expect('.', "to end the statement")
    }
}

/// True when `text` starts with an exponent: `e`, an optional sign, a digit.
fn exponent_follows(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(chars.next(), Some('e' | 'E'))
        && match chars.next() {
            Some('+' | '-') => chars.next().is_some_and(|c| c.is_ascii_digit()),
            Some(c) => c.is_ascii_digit(),
            None => false,
        }
}

/// Write `items` as an `rdf:first`/`rdf:rest` chain and return its head.
/// The triples go into `graph` when there is one.
pub fn list(sink: &mut Sink, items: &[Node], graph: Option<&Node>) -> Node {
    let nil = Node::Iri(format!("{RDF}nil"));
    if items.is_empty() {
        return nil;
    }
    let cells: Vec<Node> = items.iter().map(|_| sink.fresh()).collect();
    for (i, item) in items.iter().enumerate() {
        sink.triple(&cells[i], &format!("{RDF}first"), item, graph);
        let rest = cells.get(i + 1).unwrap_or(&nil);
        sink.triple(&cells[i], &format!("{RDF}rest"), rest, graph);
    }
    cells[0].clone()
}

/// Read a Turtle, N-Triples or N-Quads document into `sink`.
pub fn read(
    text: &str,
    dialect: Dialect,
    options: &Options,
    sink: &mut Sink,
) -> Result<(), ImportError> {
    let mut reader = Reader {
        scan: Scanner::new(text),
        dialect,
        base: options.base.clone(),
        prefixes: HashMap::new(),
        sink,
        depth: 0,
    };
    loop {
        reader.skip();
        if reader.scan.at_end() {
            return Ok(());
        }
        reader.statement()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::{import, Format};

    fn links(format: Format, text: &str) -> Vec<String> {
        let mut options = Options::named("doc");
        options.base = Some("http://example.org/base/".to_owned());
        options.declared_prefixes = true;
        import(format, text, &options)
            .unwrap()
            .links
            .iter()
            .filter(|(_, d)| d.source.as_name() != Some("namespace"))
            .map(|(c, d)| {
                if &**c == "doc" {
                    d.to_string()
                } else {
                    format!("{d} @ {c}")
                }
            })
            .collect()
    }

    fn error(format: Format, text: &str) -> String {
        import(format, text, &Options::named("doc"))
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn turtle_statements_become_links() {
        let text = r#"
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
PREFIX ex: <http://example.org/>
@prefix : <http://example.org/default#> .
# A class with two parents and three labels.
ex:Dog a rdfs:Class ;
    rdfs:subClassOf ex:Animal , ex:Pet ;
    rdfs:label "dog"@en , "Hund"@DE, 'plain' ;
    ex:legs 4 ; ex:weight 12.5 ; ex:speed 1.2e1 ; ex:tame true ;
    ex:born "2020-01-02"^^xsd:date ;
    ex:note """two
lines with a "quote" and a tab\t""" ;
    .
:local ex:sees <relative> , <#fragment> , ex:a.b , ex:with\,comma .
"#;
        assert_eq!(
            links(Format::Turtle, text),
            [
                "(ex.Dog (rdf.type rdfs.Class))",
                "(ex.Dog (rdfs.subClassOf ex.Animal))",
                "(ex.Dog (rdfs.subClassOf ex.Pet))",
                "(ex.Dog (rdfs.label (@en dog)))",
                "(ex.Dog (rdfs.label (@de Hund)))",
                "(ex.Dog (rdfs.label (xsd.string plain)))",
                "(ex.Dog (ex.legs (xsd.integer 4)))",
                "(ex.Dog (ex.weight (xsd.decimal 12.5)))",
                "(ex.Dog (ex.speed (xsd.double 1.2e1)))",
                "(ex.Dog (ex.tame (xsd.boolean true)))",
                "(ex.Dog (ex.born (xsd.date 2020-01-02)))",
                format!(
                    "(ex.Dog (ex.note (xsd.string {})))",
                    links_notation::quote_reference("two\nlines with a \"quote\" and a tab\t")
                )
                .as_str(),
                "(doc.local (ex.sees ex.base/relative))",
                "(doc.local (ex.sees ex.base/#fragment))",
                "(doc.local (ex.sees ex.a.b))",
                "(doc.local (ex.sees ex.with,comma))",
            ]
        );
    }

    #[test]
    fn blank_nodes_and_collections_are_written_out() {
        let text = r"
@prefix ex: <http://example.org/> .
ex:a ex:knows [ ex:name 'Bob' ; ex:knows _:c ] , [] .
_:c ex:items ( ex:x 2 ( ) ) .
[ ex:p ex:o ] .
";
        assert_eq!(
            links(Format::Turtle, text),
            [
                "(_.doc.g.1 (ex.name (xsd.string Bob)))",
                "(_.doc.g.1 (ex.knows _.doc.b.c))",
                "(ex.a (ex.knows _.doc.g.1))",
                "(ex.a (ex.knows _.doc.g.2))",
                "(_.doc.g.3 (rdf.first ex.x))",
                "(_.doc.g.3 (rdf.rest _.doc.g.4))",
                "(_.doc.g.4 (rdf.first (xsd.integer 2)))",
                "(_.doc.g.4 (rdf.rest _.doc.g.5))",
                "(_.doc.g.5 (rdf.first rdf.nil))",
                "(_.doc.g.5 (rdf.rest rdf.nil))",
                "(_.doc.b.c (ex.items _.doc.g.3))",
                "(_.doc.g.6 (ex.p ex.o))",
            ]
        );
    }

    #[test]
    fn ntriples_and_nquads_are_read_by_the_same_reader() {
        let nt = "<http://example.org/a> <http://example.org/p> \"caf\\u00e9\"@fr . # note\n\
                  _:b1 <http://example.org/p> \"1\"^^<http://www.w3.org/2001/XMLSchema#integer> .\n";
        assert_eq!(
            links(Format::NTriples, nt),
            [
                "('http://example.org/a' ('http://example.org/p' (@fr café)))",
                "(_.doc.b.b1 ('http://example.org/p' (xsd.integer 1)))"
            ]
        );
        let nq = "<http://example.org/a> <http://example.org/p> <http://example.org/o> <http://example.org/g> .\n\
                  <http://example.org/a> <http://example.org/p> <http://example.org/o> _:g .\n\
                  <http://example.org/a> <http://example.org/p> <http://example.org/o> .\n";
        assert_eq!(
            links(Format::NQuads, nq),
            [
                "('http://example.org/a' ('http://example.org/p' 'http://example.org/o')) @ http://example.org/g",
                "('http://example.org/a' ('http://example.org/p' 'http://example.org/o')) @ _.doc.b.g",
                "('http://example.org/a' ('http://example.org/p' 'http://example.org/o'))",
            ]
        );
    }

    #[test]
    fn mistakes_are_reported_with_their_line() {
        assert_eq!(
            error(Format::Turtle, "ex:a ex:b ex:c ."),
            "line 1: the prefix `ex:` is not declared"
        );
        assert_eq!(
            error(Format::Turtle, "\n<a> <b> \"open\n"),
            "line 3: a string is not closed before the line ends"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> <c>"),
            "line 1: expected `.` to end the statement, found the end of the text"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> << <c> <d> <e> >> ."),
            "line 1: quoted triples (`<< ... >>`) are not supported"
        );
        assert_eq!(
            error(Format::Turtle, "{ <a> <b> <c> . }"),
            "line 1: graph blocks (`{ ... }`, TriG) are not supported; use N-Quads"
        );
        assert_eq!(
            error(Format::Turtle, "\"x\" <b> <c> ."),
            "line 1: a literal cannot be the subject of a triple"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> ?x ."),
            "line 1: expected an IRI, a prefixed name or a literal, found `?x .`"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> <c d> ."),
            "line 1: an IRI is not closed with `>`"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> \"x\"@ ."),
            "line 1: a language tag is empty"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> \"\\q\" ."),
            "line 1: unknown escape in a string"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> _: ."),
            "line 1: a blank node has no label after `_:`"
        );
        assert_eq!(
            error(Format::Turtle, "@prefix ex <http://e/> ."),
            "line 1: expected `prefix:` in a prefix declaration"
        );
        assert_eq!(
            error(Format::Turtle, "<a> <b> (<c> ."),
            "line 1: expected an IRI, a prefixed name or a literal, found `.`"
        );
        let deep = format!("<a> <b> {} .", "[ <p> ".repeat(200));
        assert_eq!(
            error(Format::Turtle, &deep),
            "line 1: `[` and `(` are nested more than 128 deep"
        );
    }

    #[test]
    fn numbers_end_where_the_statement_does() {
        let text = "@prefix e: <http://e/> .\n\
                    e:a e:p 1, -2.50, +3E-2, .5, 7.e1 .\ne:b e:p 8.\ne:c e:p false, e:trueish .";
        assert_eq!(
            links(Format::Turtle, text),
            [
                "(e.a (e.p (xsd.integer 1)))",
                "(e.a (e.p (xsd.decimal -2.50)))",
                "(e.a (e.p (xsd.double +3E-2)))",
                "(e.a (e.p (xsd.decimal .5)))",
                "(e.a (e.p (xsd.double 7.e1)))",
                "(e.b (e.p (xsd.integer 8)))",
                "(e.c (e.p (xsd.boolean false)))",
                "(e.c (e.p e.trueish))",
            ]
        );
    }
}
