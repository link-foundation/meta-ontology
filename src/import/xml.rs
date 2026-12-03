//! Just enough XML to read RDF/XML.
//!
//! That is elements, attributes, namespaces, character data, `CDATA`,
//! character references and the entities a document declares in its own
//! `DOCTYPE` (OWL files write their namespaces that way:
//! `<!ENTITY owl "http://www.w3.org/2002/07/owl#">`).
//!
//! Nothing outside the document is ever read: an external entity or an
//! external DTD subset is reported in [`Document::notes`] and skipped.
//! Nesting and entity expansion are bounded, so a hostile document cannot
//! exhaust the stack or the memory.

use std::collections::HashMap;

use super::scan::Scanner;
use super::ImportError;

/// The namespace of `xml:lang` and `xml:base`.
pub const XML: &str = "http://www.w3.org/XML/1998/namespace";

/// How deep elements may nest.
pub const MAX_DEPTH: usize = 256;
/// How many characters entity references may expand to in one document.
const MAX_EXPANSION: usize = 4 * 1024 * 1024;
/// How deep entity references may nest.
const MAX_ENTITY_DEPTH: usize = 8;

/// An attribute with its namespace resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    /// Namespace IRI; empty for an attribute without a prefix.
    pub namespace: String,
    /// Local name.
    pub local: String,
    /// Value, references expanded.
    pub value: String,
}

/// An element with its namespace resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Namespace IRI; empty when the element has none.
    pub namespace: String,
    /// Local name.
    pub local: String,
    /// Attributes other than namespace declarations.
    pub attributes: Vec<Attribute>,
    /// Child elements and text, in document order.
    pub children: Vec<Content>,
    /// Line of the start tag.
    pub line: usize,
    /// Where the source text between the start and the end tag stands in
    /// the document (see [`Element::inner`]).
    pub span: (usize, usize),
}

/// What an element holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// A child element.
    Element(Element),
    /// Character data, references expanded.
    Text(String),
}

/// A parsed document.
#[derive(Debug, Clone)]
pub struct Document {
    /// The document element.
    pub root: Element,
    /// Every `prefix -> namespace` declaration, in document order.
    pub namespaces: Vec<(String, String)>,
    /// What was skipped.
    pub notes: Vec<String>,
}

impl Element {
    /// The value of the attribute `local` in `namespace`.
    #[must_use]
    pub fn attribute(&self, namespace: &str, local: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|a| a.namespace == namespace && a.local == local)
            .map(|a| a.value.as_str())
    }

    /// The child elements.
    pub fn elements(&self) -> impl Iterator<Item = &Self> {
        self.children.iter().filter_map(|c| match c {
            Content::Element(e) => Some(e),
            Content::Text(_) => None,
        })
    }

    /// The source text between the start and the end tag, cut out of the
    /// `document` the element was parsed from.
    #[must_use]
    pub fn inner<'t>(&self, document: &'t str) -> &'t str {
        document.get(self.span.0..self.span.1).unwrap_or("")
    }

    /// The character data directly inside the element.
    #[must_use]
    pub fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|c| match c {
                Content::Text(t) => Some(t.as_str()),
                Content::Element(_) => None,
            })
            .collect()
    }
}

struct Open {
    element: Element,
    /// The name as written, to match the end tag.
    qname: String,
    /// How many namespace bindings the element added.
    bindings: usize,
    /// Offset where the content starts.
    start: usize,
}

struct Parser<'a> {
    scan: Scanner<'a>,
    entities: HashMap<String, String>,
    bindings: Vec<(String, String)>,
    namespaces: Vec<(String, String)>,
    notes: Vec<String>,
    expanded: usize,
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') || !c.is_ascii()
}

impl Parser<'_> {
    fn note(&mut self, note: String) {
        if !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }

    fn name(&mut self) -> Result<String, ImportError> {
        let name = self.scan.take_while(is_name_char);
        if name.is_empty() {
            Err(self
                .scan
                .error(format!("expected a name, found {}", self.scan.excerpt())))
        } else {
            Ok(name.to_owned())
        }
    }

    /// Expand the references in `raw`.
    fn expand(&mut self, raw: &str, depth: usize) -> Result<String, ImportError> {
        if !raw.contains('&') {
            return Ok(raw.to_owned());
        }
        let mut out = String::with_capacity(raw.len());
        let mut rest = raw;
        while let Some(at) = rest.find('&') {
            out.push_str(&rest[..at]);
            let after = &rest[at + 1..];
            let Some(end) = after.find(';') else {
                return Err(self.scan.error("a reference is not closed with `;`"));
            };
            let name = &after[..end];
            rest = &after[end + 1..];
            let value = match name {
                "lt" => "<".to_owned(),
                "gt" => ">".to_owned(),
                "amp" => "&".to_owned(),
                "quot" => "\"".to_owned(),
                "apos" => "'".to_owned(),
                _ => {
                    if let Some(number) = name.strip_prefix('#') {
                        let code = number.strip_prefix('x').map_or_else(
                            || number.parse::<u32>().ok(),
                            |hex| u32::from_str_radix(hex, 16).ok(),
                        );
                        code.and_then(char::from_u32)
                            .ok_or_else(|| {
                                self.scan
                                    .error(format!("`&{name};` is not a character reference"))
                            })?
                            .to_string()
                    } else {
                        let Some(value) = self.entities.get(name).cloned() else {
                            return Err(self
                                .scan
                                .error(format!("the entity `&{name};` is not declared")));
                        };
                        if depth >= MAX_ENTITY_DEPTH {
                            return Err(self.scan.error(format!(
                                "entities are nested more than {MAX_ENTITY_DEPTH} deep"
                            )));
                        }
                        self.expand(&value, depth + 1)?
                    }
                }
            };
            self.expanded += value.len();
            if self.expanded > MAX_EXPANSION {
                return Err(self.scan.error(format!(
                    "entity references expand to more than {MAX_EXPANSION} characters"
                )));
            }
            out.push_str(&value);
        }
        out.push_str(rest);
        Ok(out)
    }

    fn quoted(&mut self) -> Result<&str, ImportError> {
        let Some(quote @ ('"' | '\'')) = self.scan.peek() else {
            return Err(self.scan.error(format!(
                "expected a quoted value, found {}",
                self.scan.excerpt()
            )));
        };
        self.scan.bump();
        let mut buffer = [0; 4];
        self.scan
            .take_until(quote.encode_utf8(&mut buffer))
            .ok_or_else(|| self.scan.error("a quoted value is not closed"))
    }

    /// `<!DOCTYPE ...>`: only entity declarations of the internal subset
    /// are read.
    fn doctype(&mut self) -> Result<(), ImportError> {
        self.scan.skip_whitespace();
        self.name()?;
        self.scan.skip_whitespace();
        if self.scan.eat("SYSTEM") || self.scan.eat("PUBLIC") {
            self.note("an external DTD is named and was not read".to_owned());
            loop {
                self.scan.skip_whitespace();
                if matches!(self.scan.peek(), Some('"' | '\'')) {
                    self.quoted()?;
                } else {
                    break;
                }
            }
        }
        self.scan.skip_whitespace();
        if self.scan.eat("[") {
            loop {
                self.scan.skip_whitespace();
                if self.scan.eat("]") {
                    break;
                } else if self.scan.eat("<!--") {
                    self.comment()?;
                } else if self.scan.eat("<!ENTITY") {
                    self.entity()?;
                } else if self.scan.eat("<") {
                    // Element, attribute list and notation declarations
                    // say nothing an RDF reader needs.
                    self.declaration()?;
                } else if self.scan.eat("%") {
                    self.note("a parameter entity reference was skipped".to_owned());
                    self.scan.take_until(";");
                } else {
                    return Err(self
                        .scan
                        .error(format!("unexpected {} in the DOCTYPE", self.scan.excerpt())));
                }
            }
        }
        self.scan.skip_whitespace();
        if self.scan.eat(">") {
            Ok(())
        } else {
            Err(self.scan.error("the DOCTYPE is not closed with `>`"))
        }
    }

    /// Skip a declaration up to its `>`, minding quoted values.
    fn declaration(&mut self) -> Result<(), ImportError> {
        loop {
            match self.scan.peek() {
                Some('>') => {
                    self.scan.bump();
                    return Ok(());
                }
                Some('"' | '\'') => {
                    self.quoted()?;
                }
                Some(_) => {
                    self.scan.bump();
                }
                None => return Err(self.scan.error("a declaration is not closed with `>`")),
            }
        }
    }

    fn entity(&mut self) -> Result<(), ImportError> {
        self.scan.skip_whitespace();
        if self.scan.eat("%") {
            self.note("a parameter entity declaration was skipped".to_owned());
            return self.declaration();
        }
        let name = self.name()?;
        self.scan.skip_whitespace();
        if matches!(self.scan.peek(), Some('"' | '\'')) {
            let value = self.quoted()?.to_owned();
            // The first declaration of an entity is the binding one.
            self.entities.entry(name).or_insert(value);
        } else {
            self.note(format!(
                "the external entity `{name}` was not read; references to it are errors"
            ));
        }
        self.declaration()
    }

    fn comment(&mut self) -> Result<(), ImportError> {
        self.scan
            .take_until("-->")
            .map(|_| ())
            .ok_or_else(|| self.scan.error("a comment is not closed with `-->`"))
    }

    fn resolve(&self, prefix: &str) -> Option<&str> {
        if prefix == "xml" {
            return Some(XML);
        }
        self.bindings
            .iter()
            .rev()
            .find(|(p, _)| p == prefix)
            .map(|(_, namespace)| namespace.as_str())
    }

    /// A start tag after its `<`. Returns the open element and whether the
    /// tag closed itself.
    fn start_tag(&mut self) -> Result<(Open, bool), ImportError> {
        let line = self.scan.line();
        let qname = self.name()?;
        let mut raw: Vec<(String, String)> = Vec::new();
        let empty = loop {
            self.scan.skip_whitespace();
            if self.scan.eat("/>") {
                break true;
            }
            if self.scan.eat(">") {
                break false;
            }
            let name = self.name()?;
            self.scan.skip_whitespace();
            if !self.scan.eat("=") {
                return Err(self
                    .scan
                    .error(format!("the attribute `{name}` has no value")));
            }
            self.scan.skip_whitespace();
            let value = self.quoted()?.to_owned();
            let value = self.expand(&value, 0)?;
            if raw.iter().any(|(n, _)| *n == name) {
                return Err(self
                    .scan
                    .error(format!("the attribute `{name}` is given twice")));
            }
            raw.push((name, value));
        };
        let mut bindings = 0;
        for (name, value) in &raw {
            let prefix = if name == "xmlns" {
                ""
            } else if let Some(prefix) = name.strip_prefix("xmlns:") {
                prefix
            } else {
                continue;
            };
            self.bindings.push((prefix.to_owned(), value.clone()));
            self.namespaces.push((prefix.to_owned(), value.clone()));
            bindings += 1;
        }
        let (prefix, local) = qname.split_once(':').unwrap_or(("", &qname));
        let namespace = self.resolve(prefix).map(str::to_owned).ok_or_else(|| {
            if prefix.is_empty() {
                None
            } else {
                Some(ImportError::at(
                    line,
                    format!("the namespace prefix `{prefix}:` is not declared"),
                ))
            }
        });
        let namespace = match namespace {
            Ok(namespace) => namespace,
            Err(None) => String::new(),
            Err(Some(error)) => return Err(error),
        };
        let mut attributes = Vec::new();
        for (name, value) in raw {
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            let (namespace, local) = match name.split_once(':') {
                Some((prefix, local)) => (
                    self.resolve(prefix).map(str::to_owned).ok_or_else(|| {
                        ImportError::at(
                            line,
                            format!("the namespace prefix `{prefix}:` is not declared"),
                        )
                    })?,
                    local.to_owned(),
                ),
                None => (String::new(), name),
            };
            attributes.push(Attribute {
                namespace,
                local,
                value,
            });
        }
        let element = Element {
            namespace,
            local: local.to_owned(),
            attributes,
            children: Vec::new(),
            line,
            span: (0, 0),
        };
        Ok((
            Open {
                element,
                qname,
                bindings,
                start: self.scan.offset(),
            },
            empty,
        ))
    }

    fn close(&mut self, open: Open, end: usize) -> Element {
        self.bindings.truncate(self.bindings.len() - open.bindings);
        let mut element = open.element;
        element.span = (open.start, end);
        element
    }

    /// Put a closed element where it belongs: into its parent, or, when
    /// the parent is the document element, into the hands of `each` first.
    fn place(
        stack: &mut [Open],
        root: &mut Option<Element>,
        element: Element,
        each: &mut Each<'_>,
    ) -> Result<(), ImportError> {
        match stack {
            [] => *root = Some(element),
            [parent] => {
                if let Some(kept) = each(&parent.element, element)? {
                    parent.element.children.push(Content::Element(kept));
                }
            }
            [.., parent] => parent.element.children.push(Content::Element(element)),
        }
        Ok(())
    }

    fn document(&mut self, each: &mut Each<'_>) -> Result<Element, ImportError> {
        let mut stack: Vec<Open> = Vec::new();
        let mut root: Option<Element> = None;
        loop {
            let before = self.scan.offset();
            let text = self.scan.take_while(|c| c != '<');
            if !text.is_empty() {
                if stack.is_empty() {
                    if !text.trim().is_empty() {
                        return Err(self.scan.error("text outside the document element"));
                    }
                } else {
                    let text = self.expand(text, 0)?;
                    push_text(&mut stack, text);
                }
            }
            if self.scan.at_end() {
                break;
            }
            if self.scan.eat("<!--") {
                self.comment()?;
            } else if self.scan.eat("<![CDATA[") {
                let data = self
                    .scan
                    .take_until("]]>")
                    .ok_or_else(|| self.scan.error("a CDATA section is not closed"))?;
                if stack.is_empty() {
                    return Err(self.scan.error("text outside the document element"));
                }
                push_text(&mut stack, data.to_owned());
            } else if self.scan.eat("<?") {
                self.scan
                    .take_until("?>")
                    .ok_or_else(|| self.scan.error("a processing instruction is not closed"))?;
            } else if self.scan.eat("<!DOCTYPE") {
                if root.is_some() || !stack.is_empty() {
                    return Err(self.scan.error("a DOCTYPE after the document element"));
                }
                self.doctype()?;
            } else if self.scan.eat("</") {
                let end = self.scan.offset() - 2;
                debug_assert!(end >= before);
                let name = self.name()?;
                self.scan.skip_whitespace();
                if !self.scan.eat(">") {
                    return Err(self.scan.error("an end tag is not closed with `>`"));
                }
                let Some(open) = stack.pop() else {
                    return Err(self.scan.error(format!("`</{name}>` closes nothing")));
                };
                if open.qname != name {
                    return Err(self.scan.error(format!(
                        "`</{name}>` closes `<{}>` opened on line {}",
                        open.qname, open.element.line
                    )));
                }
                let element = self.close(open, end);
                Self::place(&mut stack, &mut root, element, each)?;
            } else {
                self.scan.bump();
                if root.is_some() {
                    return Err(self.scan.error("a second document element"));
                }
                let (open, empty) = self.start_tag()?;
                if empty {
                    let end = open.start;
                    let element = self.close(open, end);
                    Self::place(&mut stack, &mut root, element, each)?;
                } else {
                    if stack.len() >= MAX_DEPTH {
                        return Err(self
                            .scan
                            .error(format!("elements are nested more than {MAX_DEPTH} deep")));
                    }
                    stack.push(open);
                }
            }
        }
        if let Some(open) = stack.last() {
            return Err(self.scan.error(format!(
                "`<{}>` opened on line {} is not closed",
                open.qname, open.element.line
            )));
        }
        root.ok_or_else(|| self.scan.error("the document has no element"))
    }
}

fn push_text(stack: &mut [Open], text: String) {
    let Some(open) = stack.last_mut() else {
        return;
    };
    if let Some(Content::Text(last)) = open.element.children.last_mut() {
        last.push_str(&text);
    } else {
        open.element.children.push(Content::Text(text));
    }
}

/// What [`parse_each`] calls with the document element as read so far (its
/// name and attributes) and one of its child elements, complete. It gives
/// the child back to have it kept in the tree.
pub type Each<'f> = dyn FnMut(&Element, Element) -> Result<Option<Element>, ImportError> + 'f;

/// Parse an XML document.
pub fn parse(text: &str) -> Result<Document, ImportError> {
    parse_each(text, &mut |_, child| Ok(Some(child)))
}

/// Parse an XML document one child of the document element at a time.
///
/// Every child element of the document element is handed to `each` as soon
/// as it is closed. A child `each` does not give back is not kept, so a
/// document that is one long list of small elements (an ontology in RDF/XML)
/// is read without holding it all as a tree.
pub fn parse_each(text: &str, each: &mut Each<'_>) -> Result<Document, ImportError> {
    let mut parser = Parser {
        scan: Scanner::new(text),
        entities: HashMap::new(),
        bindings: Vec::new(),
        namespaces: Vec::new(),
        notes: Vec::new(),
        expanded: 0,
    };
    let root = parser.document(each)?;
    Ok(Document {
        root,
        namespaces: parser.namespaces,
        notes: parser.notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_attributes_namespaces_and_entities() {
        let text = r#"<?xml version="1.0"?>
<!DOCTYPE rdf:RDF [
  <!-- namespaces as entities, the OWL way -->
  <!ENTITY owl "http://www.w3.org/2002/07/owl#" >
  <!ENTITY base 'http://example.org/' >
  <!ENTITY thing "&base;thing" >
  <!ELEMENT ignored (#PCDATA)>
]>
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
         xmlns:owl="&owl;" xmlns="&base;">
  <owl:Class rdf:about="&thing;" plain='a &lt; b &#65;&#x42;'>
    <label xml:lang="en">Tom &amp; Jerry <![CDATA[<raw> & more]]></label>
    <empty/>
  </owl:Class>
</rdf:RDF>
"#;
        let doc = parse(text).unwrap();
        assert_eq!(
            doc.namespaces,
            [
                (
                    "rdf".to_owned(),
                    "http://www.w3.org/1999/02/22-rdf-syntax-ns#".to_owned()
                ),
                (
                    "owl".to_owned(),
                    "http://www.w3.org/2002/07/owl#".to_owned()
                ),
                (String::new(), "http://example.org/".to_owned()),
            ]
        );
        assert_eq!(doc.notes, [""; 0]);
        assert_eq!(doc.root.local, "RDF");
        let class = doc.root.elements().next().unwrap();
        assert_eq!(class.namespace, "http://www.w3.org/2002/07/owl#");
        assert_eq!(class.line, 11);
        assert_eq!(
            class.attribute("http://www.w3.org/1999/02/22-rdf-syntax-ns#", "about"),
            Some("http://example.org/thing")
        );
        assert_eq!(class.attribute("", "plain"), Some("a < b AB"));
        let label = class.elements().next().unwrap();
        assert_eq!(label.namespace, "http://example.org/");
        assert_eq!(label.attribute(XML, "lang"), Some("en"));
        assert_eq!(label.text(), "Tom & Jerry <raw> & more");
        assert_eq!(
            label.inner(text),
            "Tom &amp; Jerry <![CDATA[<raw> & more]]>"
        );
        let empty = class.elements().nth(1).unwrap();
        assert_eq!(empty.local, "empty");
        assert_eq!(empty.children.len(), 0);
    }

    #[test]
    fn external_entities_are_reported_and_never_read() {
        let text = r#"<!DOCTYPE a SYSTEM "http://example.org/a.dtd" [
  <!ENTITY secret SYSTEM "file:///etc/passwd">
  <!ENTITY % param "x">
]>
<a/>"#;
        let doc = parse(text).unwrap();
        assert_eq!(
            doc.notes,
            [
                "an external DTD is named and was not read",
                "the external entity `secret` was not read; references to it are errors",
                "a parameter entity declaration was skipped",
            ]
        );
        let text = "<!DOCTYPE a [<!ENTITY secret SYSTEM \"file:///etc/passwd\">]>\n<a>&secret;</a>";
        assert_eq!(
            parse(text).unwrap_err().to_string(),
            "line 2: the entity `&secret;` is not declared"
        );
    }

    #[test]
    fn expansion_and_nesting_are_bounded() {
        let mut text = String::from("<!DOCTYPE a [\n<!ENTITY e0 \"0123456789\">\n");
        for i in 1..8 {
            let previous = format!("&e{};", i - 1).repeat(10);
            text += &["<!ENTITY e", &i.to_string(), " \"", &previous, "\">\n"].concat();
        }
        text.push_str("]>\n<a>&e7;</a>");
        assert!(parse(&text)
            .unwrap_err()
            .message
            .starts_with("entity references expand to more than"));
        let cyclic = "<!DOCTYPE a [<!ENTITY x \"&y;\"><!ENTITY y \"&x;\">]><a>&x;</a>";
        assert_eq!(
            parse(cyclic).unwrap_err().message,
            "entities are nested more than 8 deep"
        );
        let deep = "<a>".repeat(MAX_DEPTH + 1);
        assert_eq!(
            parse(&deep).unwrap_err().message,
            "elements are nested more than 256 deep"
        );
    }

    #[test]
    fn malformed_documents_are_errors() {
        for (text, message) in [
            ("", "line 1: the document has no element"),
            ("<a>", "line 1: `<a>` opened on line 1 is not closed"),
            ("<a>\n</b>", "line 2: `</b>` closes `<a>` opened on line 1"),
            ("</a>", "line 1: `</a>` closes nothing"),
            ("<a/><b/>", "line 1: a second document element"),
            ("text<a/>", "line 1: text outside the document element"),
            ("<a b></a>", "line 1: the attribute `b` has no value"),
            (
                "<a b='1' b='2'/>",
                "line 1: the attribute `b` is given twice",
            ),
            (
                "<x:a/>",
                "line 1: the namespace prefix `x:` is not declared",
            ),
            (
                "<a x:b='1'/>",
                "line 1: the namespace prefix `x:` is not declared",
            ),
            (
                "<a>&nope;</a>",
                "line 1: the entity `&nope;` is not declared",
            ),
            (
                "<a>&#xD800;</a>",
                "line 1: `&#xD800;` is not a character reference",
            ),
            ("<a>&amp</a>", "line 1: a reference is not closed with `;`"),
            (
                "<a><!-- open</a>",
                "line 1: a comment is not closed with `-->`",
            ),
            ("<a b=c/>", "line 1: expected a quoted value, found `c/>`"),
        ] {
            assert_eq!(parse(text).unwrap_err().to_string(), message, "{text}");
        }
    }
}
