//! RDF/XML, the format OWL, SKOS, FOAF, Dublin Core, PROV-O, the `DBpedia`
//! ontology and SUMO's OWL export are published in.
//!
//! The grammar is the one of *RDF 1.1 XML Syntax*: node elements and
//! property elements in alternation, `rdf:about` / `rdf:ID` / `rdf:nodeID`
//! subjects, typed node elements, property attributes, `rdf:resource`,
//! `rdf:datatype`, `xml:lang` and `xml:base` inheritance, `rdf:li`
//! numbering, the three `rdf:parseType`s (`Resource`, `Collection`,
//! `Literal`) and reification through `rdf:ID` on a property.

use std::collections::HashSet;

use super::names::{is_absolute, resolve, Node, Sink, RDF};
use super::turtle;
use super::xml::{self, Content, Element, XML};
use super::{ImportError, Options};

/// What an element inherits from the elements around it.
#[derive(Clone)]
struct Scope {
    base: Option<String>,
    language: Option<String>,
}

fn scope_of(element: &Element, outer: &Scope) -> Scope {
    let mut scope = outer.clone();
    if let Some(base) = element.attribute(XML, "base") {
        scope.base = Some(resolve(outer.base.as_deref(), base));
    }
    if let Some(language) = element.attribute(XML, "lang") {
        scope.language = if language.is_empty() {
            None
        } else {
            Some(language.to_owned())
        };
    }
    scope
}

/// The attributes of an element, told apart.
#[derive(Default)]
struct Attributes<'e> {
    id: Option<&'e str>,
    about: Option<&'e str>,
    node_id: Option<&'e str>,
    resource: Option<&'e str>,
    datatype: Option<&'e str>,
    parse_type: Option<&'e str>,
    /// Property attributes: predicate IRI and value.
    properties: Vec<(String, &'e str)>,
}

/// Names of the `rdf:` namespace that cannot name a node or a property.
const SYNTAX: [&str; 10] = [
    "RDF",
    "ID",
    "about",
    "parseType",
    "resource",
    "nodeID",
    "datatype",
    "aboutEach",
    "aboutEachPrefix",
    "bagID",
];

struct Reader<'a> {
    sink: &'a mut Sink,
    ids: HashSet<String>,
    /// The document, for the source text of an XML literal.
    document: &'a str,
}

fn name_of(element: &Element) -> String {
    format!("{}{}", element.namespace, element.local)
}

impl Reader<'_> {
    fn iri(&mut self, scope: &Scope, reference: &str) -> String {
        let iri = resolve(scope.base.as_deref(), reference);
        if !is_absolute(&iri) {
            self.sink
                .note("relative IRIs were kept as written: no base IRI is known");
        }
        iri
    }

    /// The IRI `rdf:ID` names: the base with the identifier as fragment.
    fn identified(&mut self, scope: &Scope, id: &str) -> String {
        let iri = self.iri(scope, &format!("#{id}"));
        if !self.ids.insert(iri.clone()) {
            self.sink
                .count("rdf:ID values that were used more than once");
        }
        iri
    }

    fn attributes<'e>(&mut self, element: &'e Element) -> Result<Attributes<'e>, ImportError> {
        let mut out = Attributes::default();
        for attribute in &element.attributes {
            let value = attribute.value.as_str();
            let local = attribute.local.as_str();
            if attribute.namespace == XML {
                continue;
            }
            if attribute.namespace.is_empty() {
                // RDF/XML of 1999 allowed these without the prefix.
                if matches!(local, "ID" | "about" | "resource" | "parseType" | "type") {
                    self.sink
                        .note("attributes written without the `rdf:` prefix were read as RDF's");
                } else {
                    self.sink
                        .count("attributes without a namespace that were skipped");
                    continue;
                }
            } else if attribute.namespace != RDF {
                out.properties
                    .push((format!("{}{local}", attribute.namespace), value));
                continue;
            }
            match local {
                "ID" => out.id = Some(value),
                "about" => out.about = Some(value),
                "nodeID" => out.node_id = Some(value),
                "resource" => out.resource = Some(value),
                "datatype" => out.datatype = Some(value),
                "parseType" => out.parse_type = Some(value),
                "aboutEach" | "aboutEachPrefix" | "bagID" => {
                    return Err(ImportError::at(
                        element.line,
                        format!("`rdf:{local}` was removed from RDF"),
                    ))
                }
                "RDF" | "Description" | "li" => {
                    return Err(ImportError::at(
                        element.line,
                        format!("`rdf:{local}` cannot be an attribute"),
                    ))
                }
                _ => out.properties.push((format!("{RDF}{local}"), value)),
            }
        }
        Ok(out)
    }

    /// The triples property attributes stand for.
    fn property_attributes(&mut self, subject: &Node, attributes: &Attributes<'_>, scope: &Scope) {
        for (predicate, value) in &attributes.properties {
            let object = if *predicate == format!("{RDF}type") {
                Node::iri(self.iri(scope, value))
            } else {
                scope.language.as_ref().map_or_else(
                    || Node::string(*value),
                    |language| Node::tagged(*value, language.clone()),
                )
            };
            self.sink.triple(subject, predicate, &object, None);
        }
    }

    /// A node element; the node it describes is returned.
    fn node(&mut self, element: &Element, outer: &Scope) -> Result<Node, ImportError> {
        let scope = scope_of(element, outer);
        let fail = |message: String| Err(ImportError::at(element.line, message));
        if element.namespace.is_empty() {
            return fail(format!(
                "the element `<{}>` has no namespace and cannot name a class",
                element.local
            ));
        }
        if element.namespace == RDF
            && (SYNTAX.contains(&element.local.as_str()) || element.local == "li")
        {
            return fail(format!("`rdf:{}` cannot be a node", element.local));
        }
        let attributes = self.attributes(element)?;
        if attributes.resource.is_some()
            || attributes.datatype.is_some()
            || attributes.parse_type.is_some()
        {
            return fail(
                "`rdf:resource`, `rdf:datatype` and `rdf:parseType` belong to properties, not to nodes"
                    .to_owned(),
            );
        }
        let subject = match (attributes.id, attributes.node_id, attributes.about) {
            (Some(id), None, None) => Node::iri(self.identified(&scope, id)),
            (None, Some(label), None) => Node::Blank(label.to_owned()),
            (None, None, Some(about)) => Node::iri(self.iri(&scope, about)),
            (None, None, None) => self.sink.fresh(),
            _ => {
                return fail(
                    "a node has more than one of `rdf:about`, `rdf:ID` and `rdf:nodeID`".to_owned(),
                )
            }
        };
        if !(element.namespace == RDF && element.local == "Description") {
            self.sink.triple(
                &subject,
                &format!("{RDF}type"),
                &Node::iri(name_of(element)),
                None,
            );
        }
        self.property_attributes(&subject, &attributes, &scope);
        self.properties(element, &subject, &scope)?;
        Ok(subject)
    }

    /// The property elements inside a node element.
    fn properties(
        &mut self,
        element: &Element,
        subject: &Node,
        scope: &Scope,
    ) -> Result<(), ImportError> {
        let mut items = 0;
        for child in &element.children {
            match child {
                Content::Element(property) => {
                    self.property(property, subject, scope, &mut items)?;
                }
                Content::Text(text) => {
                    if !text.trim().is_empty() {
                        return Err(ImportError::at(
                            element.line,
                            format!(
                                "text between the properties of `<{}>`: `{}`",
                                element.local,
                                text.trim().chars().take(24).collect::<String>()
                            ),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    fn property(
        &mut self,
        element: &Element,
        subject: &Node,
        outer: &Scope,
        items: &mut usize,
    ) -> Result<(), ImportError> {
        let scope = scope_of(element, outer);
        let fail = |message: String| Err(ImportError::at(element.line, message));
        if element.namespace.is_empty() {
            return fail(format!(
                "the element `<{}>` has no namespace and cannot name a property",
                element.local
            ));
        }
        let predicate = if element.namespace == RDF && element.local == "li" {
            *items += 1;
            format!("{RDF}_{items}")
        } else if element.namespace == RDF
            && (SYNTAX.contains(&element.local.as_str()) || element.local == "Description")
        {
            return fail(format!("`rdf:{}` cannot be a property", element.local));
        } else {
            name_of(element)
        };
        let attributes = self.attributes(element)?;
        if attributes.about.is_some() {
            return fail("`rdf:about` belongs to nodes, not to properties".to_owned());
        }
        let children: Vec<&Element> = element.elements().collect();
        let text = element.text();
        let refers = attributes.resource.is_some()
            || attributes.node_id.is_some()
            || !attributes.properties.is_empty();
        let object = match attributes.parse_type {
            Some("Resource") => {
                let node = self.sink.fresh();
                self.properties(element, &node, &scope)?;
                node
            }
            Some("Collection") => {
                if !text.trim().is_empty() {
                    return fail("text between the members of a collection".to_owned());
                }
                let mut members = Vec::with_capacity(children.len());
                for child in children {
                    members.push(self.node(child, &scope)?);
                }
                turtle::list(self.sink, &members, None)
            }
            // `Literal`, and by the specification any other value too.
            Some(_) => Node::typed(element.inner(self.document), format!("{RDF}XMLLiteral")),
            None => match children.as_slice() {
                [] if refers => {
                    if !text.trim().is_empty() {
                        return fail(
                            "a property that refers to a node cannot also hold text".to_owned(),
                        );
                    }
                    if attributes.resource.is_some() && attributes.node_id.is_some() {
                        return fail(
                            "a property has both `rdf:resource` and `rdf:nodeID`".to_owned(),
                        );
                    }
                    let object = match (attributes.resource, attributes.node_id) {
                        (Some(resource), _) => Node::iri(self.iri(&scope, resource)),
                        (None, Some(label)) => Node::Blank(label.to_owned()),
                        (None, None) => self.sink.fresh(),
                    };
                    self.property_attributes(&object, &attributes, &scope);
                    object
                }
                [] => match (attributes.datatype, &scope.language) {
                    (Some(datatype), _) => Node::typed(text, self.iri(&scope, datatype)),
                    (None, Some(language)) => Node::tagged(text, language.clone()),
                    (None, None) => Node::string(text),
                },
                [child] => {
                    if !text.trim().is_empty() {
                        return fail("a property holds both text and a node".to_owned());
                    }
                    if refers || attributes.datatype.is_some() {
                        return fail(
                            "a property that holds a node cannot also refer to one".to_owned(),
                        );
                    }
                    self.node(child, &scope)?
                }
                _ => {
                    return fail(format!(
                        "the property `<{}>` holds more than one node; \
                         `rdf:parseType=\"Collection\"` would make them a list",
                        element.local
                    ))
                }
            },
        };
        self.sink.triple(subject, &predicate, &object, None);
        if let Some(id) = attributes.id {
            let statement = Node::iri(self.identified(&scope, id));
            let rdf = |local: &str| format!("{RDF}{local}");
            self.sink
                .triple(&statement, &rdf("type"), &Node::iri(rdf("Statement")), None);
            self.sink.triple(&statement, &rdf("subject"), subject, None);
            self.sink
                .triple(&statement, &rdf("predicate"), &Node::iri(predicate), None);
            self.sink.triple(&statement, &rdf("object"), &object, None);
        }
        Ok(())
    }
}

/// Read an RDF/XML document into `sink`. The nodes of `rdf:RDF` are read
/// one at a time, as they close, and are not kept.
pub fn read(text: &str, options: &Options, sink: &mut Sink) -> Result<(), ImportError> {
    let outer = Scope {
        base: options.base.clone(),
        language: None,
    };
    let mut reader = Reader {
        sink,
        ids: HashSet::new(),
        document: text,
    };
    let is_rdf = |element: &Element| element.namespace == RDF && element.local == "RDF";
    let mut scope = None;
    let document = xml::parse_each(text, &mut |root, child| {
        if !is_rdf(root) {
            return Ok(Some(child));
        }
        let scope = scope.get_or_insert_with(|| scope_of(root, &outer));
        reader.node(&child, scope)?;
        Ok(None)
    })?;
    let root = &document.root;
    if !is_rdf(root) {
        reader.node(root, &outer)?;
    } else if root
        .children
        .iter()
        .any(|child| matches!(child, Content::Text(text) if !text.trim().is_empty()))
    {
        return Err(ImportError::at(
            root.line,
            "text between the nodes of `rdf:RDF`",
        ));
    }
    for note in &document.notes {
        reader.sink.note(note.clone());
    }
    for (prefix, namespace) in &document.namespaces {
        reader.sink.namer.declare(prefix, namespace);
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/internal/import/rdfxml.rs"]
mod tests;
