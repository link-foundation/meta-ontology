//! Writing a network as RDF: N-Triples, N-Quads, Turtle or JSON-LD.
//!
//! An import reads the triple `s p o` into the link `(s (p o))`; an export
//! writes that link back as the triple. So a network can leave in the
//! format it came in, or in another one (`kernel export --format turtle
//! -n schema.jsonld` converts), and every link is written:
//!
//! * a name becomes the IRI an import would give that name: `rdfs.label`
//!   is `rdfs:label` when `rdfs` is a prefix of the table (or of the
//!   caller, or one the network itself defines, `rdfs: namespace <IRI>`),
//!   and a name that is an IRI stays itself. A name that is neither
//!   (`human`, `doc.1.0`, `_.g.b.x` of another scope) is written in the
//!   namespace [`NAME_NS`], percent-encoded; an import reads such an IRI
//!   back into the bare name. A blank node of the export's own context,
//!   `_.ctx.b.x`, is the blank node `_:x`.
//! * the pair `(kind text)` that is the object of a description is a
//!   literal: `"text"@en` for the kind `@en`, `"text"` for `xsd.string`,
//!   `"text"^^<kind>` otherwise.
//! * every other link (a definition, a rule, a link whose parts are links
//!   or variables) is written whole: its Links Notation is the text of the
//!   triple `<...lino#links> <...lino#link> "x: a b"` ([`LINK`]). An import
//!   reads that triple back into the link.
//! * the links of the default context (the `context` asked for, or that of
//!   the first link) are the default graph; another context is a named
//!   graph in N-Quads and JSON-LD. N-Triples and Turtle have no named
//!   graphs: every context is written into the one graph, and the export
//!   says so.
//!
//! Importing the export, with the default context as the context of the
//! import and the `--prefix` options the export lists, gives the network
//! back: the network an import made reads back as the same links, and a
//! network written by hand gains the `p: namespace <IRI>` link of every
//! prefix its names use, as every import writes them.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use serde_json::{json, Map, Value};

use super::names::{is_absolute, Namer, XSD};
use super::{prefixes, Format, Options};
use crate::kernel::{Duplet, Network, Term};

/// The namespace of a name that is no IRI: the name, percent-encoded,
/// follows it.
pub const NAME_NS: &str = "https://link-foundation.github.io/meta-ontology/name#";
/// The predicate of a link written whole, as Links Notation.
pub const LINK: &str = "https://link-foundation.github.io/meta-ontology/lino#link";
/// The subject of a link written whole.
pub const LINKS: &str = "https://link-foundation.github.io/meta-ontology/lino#links";

/// The formats an export writes.
pub const FORMATS: [Format; 4] = [
    Format::NTriples,
    Format::NQuads,
    Format::Turtle,
    Format::JsonLd,
];

/// What an export wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exported {
    /// The document.
    pub text: String,
    /// The context written as the default graph.
    pub context: String,
    /// Number of triples (or quads) written.
    pub triples: usize,
    /// How many of them are links written whole.
    pub links: usize,
    /// The prefixes the names used: `prefix -> namespace IRI`.
    pub prefixes: BTreeMap<String, String>,
    /// What a reader of the document should know.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Resource {
    Iri(String),
    Blank(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Object {
    Resource(Resource),
    Literal {
        text: String,
        language: Option<String>,
        datatype: Option<String>,
    },
}

#[derive(Debug, Clone)]
struct Triple {
    graph: Option<Resource>,
    subject: Resource,
    predicate: String,
    object: Object,
}

/// The IRI of a name that is no IRI: [`NAME_NS`] and the name, every byte
/// but a letter, a digit and `-._~` percent-encoded.
#[must_use]
pub fn encode(name: &str) -> String {
    let mut out = String::from(NAME_NS);
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// The name an IRI of [`NAME_NS`] stands for. `None` for another IRI, and
/// for one that would name a pattern variable (`$x`) or nothing.
#[must_use]
pub fn decode(iri: &str) -> Option<String> {
    let rest = iri.strip_prefix(NAME_NS)?.as_bytes();
    let mut bytes = Vec::with_capacity(rest.len());
    let mut at = 0;
    while at < rest.len() {
        if rest[at] == b'%' {
            let hex = std::str::from_utf8(rest.get(at + 1..at + 3)?).ok()?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            bytes.push(rest[at]);
            at += 1;
        }
    }
    String::from_utf8(bytes)
        .ok()
        .filter(|name| !name.is_empty() && !name.starts_with('$'))
}

/// True when `text` can be written as an IRI in every format.
fn is_iri(text: &str) -> bool {
    is_absolute(text)
        && !text
            .chars()
            .any(|c| c <= ' ' || matches!(c, '<' | '>' | '"' | '{' | '}' | '|' | '^' | '`' | '\\'))
}

/// A language tag as an import writes it: in lower case.
fn is_language(tag: &str) -> bool {
    tag.split('-').enumerate().all(|(i, part)| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || (i > 0 && c.is_ascii_digit()))
    })
}

/// A blank node label, or a local name, every format reads as written.
fn is_plain(label: &str) -> bool {
    let mut chars = label.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

/// How the names of one export become IRIs.
struct Naming {
    /// The names an import with the same prefixes gives: an IRI is written
    /// for a name only when the import reads it back into that name.
    namer: Namer,
    /// `prefix -> namespace IRI`, the first given for each prefix.
    labels: HashMap<String, String>,
    /// `_.ctx.b.`: the blank nodes of the default context.
    blanks: String,
    used: BTreeMap<String, String>,
    wrote_blank: bool,
}

impl Naming {
    fn new(net: &Network, options: &Options, context: &str) -> (Self, Vec<(String, String)>) {
        let table = options
            .prefix_table
            .clone()
            .unwrap_or_else(|| prefixes::well_known().clone());
        // The network's own prefixes, as the caller's: they name the
        // network's namespaces, whatever the table says.
        let mut given = options.prefixes.clone();
        let mut own = Vec::new();
        for pair in prefixes::of_network(net) {
            let taken = given.iter().any(|(label, _)| *label == pair.0);
            if !taken && !table.contains(&pair) {
                own.push(pair.clone());
                given.push(pair);
            }
        }
        let mut labels = HashMap::new();
        for (label, namespace) in given.iter().chain(table.iter()) {
            labels
                .entry(label.clone())
                .or_insert_with(|| namespace.clone());
        }
        let namer = Namer::new(&Options {
            prefixes: given,
            prefix_table: Some(table),
            ..Options::named(context)
        });
        let naming = Self {
            namer,
            labels,
            blanks: format!("_.{context}.b."),
            used: BTreeMap::new(),
            wrote_blank: false,
        };
        (naming, own)
    }

    /// The IRI of a name; `None` for a pattern variable.
    fn iri(&mut self, name: &str) -> Option<String> {
        if name.starts_with('$') {
            return None;
        }
        if let Some((label, local)) = name.split_once('.') {
            if let Some(namespace) = self.labels.get(label) {
                let candidate = format!("{namespace}{local}");
                if is_iri(&candidate) && self.namer.iri(&candidate) == name {
                    self.used
                        .entry(label.to_owned())
                        .or_insert_with(|| namespace.clone());
                    return Some(candidate);
                }
            }
        }
        if is_iri(name) && self.namer.iri(name) == name {
            return Some(name.to_owned());
        }
        Some(encode(name))
    }

    fn resource(&mut self, name: &str) -> Option<Resource> {
        if let Some(label) = name.strip_prefix(self.blanks.as_str()) {
            if is_plain(label) {
                self.wrote_blank = true;
                return Some(Resource::Blank(label.to_owned()));
            }
        }
        self.iri(name).map(Resource::Iri)
    }

    /// The literal of the pair `(kind text)`, when an import reads it back.
    fn literal(&mut self, kind: &str, text: &str) -> Option<Object> {
        // The inverse of `lexical_name`.
        let text = match text.strip_prefix('\\') {
            Some(rest) if rest.starts_with(['$', '\\']) => rest,
            Some(_) => return None,
            None if text.starts_with('$') => return None,
            None => text,
        };
        let (language, datatype) = if let Some(tag) = kind.strip_prefix('@') {
            if !is_language(tag) {
                return None;
            }
            (Some(tag.to_owned()), None)
        } else {
            let datatype = self.iri(kind)?;
            let plain = datatype.strip_prefix(XSD) == Some("string");
            (None, (!plain).then_some(datatype))
        };
        Some(Object::Literal {
            text: text.to_owned(),
            language,
            datatype,
        })
    }

    /// The triple of a description `(s (p o))`, when it is one.
    fn triple(&mut self, duplet: &Duplet) -> Option<(Resource, String, Object)> {
        if !duplet.is_anonymous() {
            return None;
        }
        let Term::Pair(predicate, object) = &duplet.target else {
            return None;
        };
        let subject = self.resource(duplet.source.as_name()?)?;
        let predicate = self.iri(predicate.as_name()?)?;
        if predicate == LINK {
            return None;
        }
        let object = match &**object {
            Term::Name(name) => Object::Resource(self.resource(name)?),
            Term::Pair(kind, text) => self.literal(kind.as_name()?, text.as_name()?)?,
            Term::Link(_) => return None,
        };
        Some((subject, predicate, object))
    }

    /// The graph of a context: its name, written as any other.
    fn graph(&mut self, context: &str) -> Resource {
        self.resource(context)
            .unwrap_or_else(|| Resource::Iri(encode(context)))
    }
}

/// Write `net` in `format`. The `context` of `options` is the default
/// graph (the context of the first link when it is empty); its `prefixes`
/// and `prefix_table` name the namespaces, as in an import.
///
/// # Errors
///
/// When `format` is not one an export writes ([`FORMATS`]).
pub fn export(format: Format, net: &Network, options: &Options) -> Result<Exported, String> {
    if !FORMATS.contains(&format) {
        let known: Vec<&str> = FORMATS.iter().map(|f| f.name()).collect();
        return Err(format!(
            "an export cannot write `{}`; it writes {}",
            format.name(),
            known.join(", ")
        ));
    }
    let context = if options.context.is_empty() {
        net.facts()
            .first()
            .map_or_else(|| "export".to_owned(), |fact| fact.context.to_string())
    } else {
        options.context.clone()
    };
    let (mut naming, own) = Naming::new(net, options, &context);
    let graphs = matches!(format, Format::NQuads | Format::JsonLd);
    let mut triples = Vec::with_capacity(net.facts().len());
    let mut links = 0;
    let mut others = Vec::new();
    for fact in net.facts() {
        let elsewhere = *fact.context != *context;
        if elsewhere && !others.contains(&fact.context) {
            others.push(fact.context.clone());
        }
        let graph = (graphs && elsewhere).then(|| naming.graph(&fact.context));
        let (subject, predicate, object) = naming.triple(&fact.duplet).unwrap_or_else(|| {
            links += 1;
            let text = fact.duplet.to_string();
            let whole = Object::Literal {
                text,
                language: None,
                datatype: None,
            };
            (Resource::Iri(LINKS.to_owned()), LINK.to_owned(), whole)
        });
        triples.push(Triple {
            graph,
            subject,
            predicate,
            object,
        });
    }
    let used: Vec<(String, String)> = naming.used.clone().into_iter().collect();
    let text = match format {
        Format::Turtle => turtle(&triples, &used),
        Format::JsonLd => jsonld(&triples),
        _ => ntriples(&triples),
    };
    let mut notes = Vec::new();
    if !graphs && !others.is_empty() {
        notes.push(format!(
            "{} other contexts are written into the one graph of {}; nquads and jsonld keep them apart",
            others.len(),
            format.name()
        ));
    }
    let wanted: Vec<String> = own
        .iter()
        .filter(|(label, _)| naming.used.contains_key(label))
        .map(|(label, namespace)| format!("--prefix {label}={namespace}"))
        .collect();
    if !wanted.is_empty() {
        notes.push(format!(
            "prefixes of this network that are not in the table; to read the names back: {}",
            wanted.join(" ")
        ));
    }
    if naming.wrote_blank {
        notes.push(format!(
            "blank nodes `_.{context}.b.x` are written `_:x`; to read them back: --context {context}"
        ));
    }
    Ok(Exported {
        text,
        context,
        triples: triples.len(),
        links,
        prefixes: naming.used,
        notes,
    })
}

/// A string as N-Triples and Turtle write it.
fn quoted(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' || c == '\u{7f}' => {
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// An IRI, as `prefix:local` when one of `prefixes` gives a local name
/// every reader reads as written.
fn iri(out: &mut String, iri: &str, prefixes: &[(String, String)]) {
    let short = prefixes
        .iter()
        .filter_map(|(label, namespace)| Some((label, iri.strip_prefix(namespace.as_str())?)))
        .filter(|(_, local)| is_plain(local))
        .min_by_key(|(_, local)| local.len());
    if let Some((label, local)) = short {
        let _ = write!(out, "{label}:{local}");
    } else {
        let _ = write!(out, "<{iri}>");
    }
}

fn resource(out: &mut String, node: &Resource, prefixes: &[(String, String)]) {
    match node {
        Resource::Iri(text) => iri(out, text, prefixes),
        Resource::Blank(label) => {
            let _ = write!(out, "_:{label}");
        }
    }
}

fn object(out: &mut String, node: &Object, prefixes: &[(String, String)]) {
    match node {
        Object::Resource(node) => resource(out, node, prefixes),
        Object::Literal {
            text,
            language,
            datatype,
        } => {
            quoted(out, text);
            if let Some(tag) = language {
                let _ = write!(out, "@{tag}");
            } else if let Some(datatype) = datatype {
                out.push_str("^^");
                iri(out, datatype, prefixes);
            }
        }
    }
}

/// N-Triples, or N-Quads when a triple has a graph.
fn ntriples(triples: &[Triple]) -> String {
    let mut out = String::new();
    for triple in triples {
        resource(&mut out, &triple.subject, &[]);
        out.push(' ');
        iri(&mut out, &triple.predicate, &[]);
        out.push(' ');
        object(&mut out, &triple.object, &[]);
        if let Some(graph) = &triple.graph {
            out.push(' ');
            resource(&mut out, graph, &[]);
        }
        out.push_str(" .\n");
    }
    out
}

/// Turtle: the prefixes the names used, then the triples, those of one
/// subject that follow each other written together.
fn turtle(triples: &[Triple], used: &[(String, String)]) -> String {
    // A prefix that reads as a keyword of Turtle is not declared.
    let prefixes: Vec<(String, String)> = used
        .iter()
        .filter(|(label, _)| {
            label.is_ascii()
                && !["a", "true", "false", "prefix", "base"]
                    .iter()
                    .any(|word| label.eq_ignore_ascii_case(word))
        })
        .cloned()
        .collect();
    let mut out = String::new();
    for (label, namespace) in &prefixes {
        let _ = writeln!(out, "@prefix {label}: <{namespace}> .");
    }
    if !prefixes.is_empty() {
        out.push('\n');
    }
    let mut last: Option<&Resource> = None;
    for triple in triples {
        if last == Some(&triple.subject) {
            out.push_str(" ;\n    ");
        } else {
            if last.is_some() {
                out.push_str(" .\n");
            }
            resource(&mut out, &triple.subject, &prefixes);
            out.push(' ');
        }
        iri(&mut out, &triple.predicate, &prefixes);
        out.push(' ');
        object(&mut out, &triple.object, &prefixes);
        last = Some(&triple.subject);
    }
    if last.is_some() {
        out.push_str(" .\n");
    }
    out
}

fn id(node: &Resource) -> String {
    match node {
        Resource::Iri(iri) => iri.clone(),
        Resource::Blank(label) => format!("_:{label}"),
    }
}

/// Expanded JSON-LD: one node object for each subject of a graph, and one
/// object with `@graph` for each named graph.
fn jsonld(triples: &[Triple]) -> String {
    type Nodes = Vec<(String, Map<String, Value>)>;
    let mut graphs: Vec<(Option<&Resource>, Nodes)> = Vec::new();
    let mut graph_at: HashMap<Option<&Resource>, usize> = HashMap::new();
    let mut node_at: HashMap<(usize, &Resource), usize> = HashMap::new();
    for triple in triples {
        let g = *graph_at.entry(triple.graph.as_ref()).or_insert_with(|| {
            graphs.push((triple.graph.as_ref(), Vec::new()));
            graphs.len() - 1
        });
        let nodes = &mut graphs[g].1;
        let n = *node_at.entry((g, &triple.subject)).or_insert_with(|| {
            nodes.push((id(&triple.subject), Map::new()));
            nodes.len() - 1
        });
        let value = match &triple.object {
            Object::Resource(node) => json!({ "@id": id(node) }),
            Object::Literal {
                text,
                language,
                datatype,
            } => {
                let mut value = json!({ "@value": text });
                if let Some(tag) = language {
                    value["@language"] = Value::String(tag.clone());
                } else if let Some(datatype) = datatype {
                    value["@type"] = Value::String(datatype.clone());
                }
                value
            }
        };
        let values = nodes[n]
            .1
            .entry(triple.predicate.clone())
            .or_insert_with(|| json!([]));
        if let Value::Array(values) = values {
            values.push(value);
        }
    }
    let node = |(id, properties): (String, Map<String, Value>)| {
        let mut object = Map::new();
        object.insert("@id".to_owned(), Value::String(id));
        object.extend(properties);
        Value::Object(object)
    };
    let mut top = Vec::new();
    for (graph, nodes) in graphs {
        match graph {
            None => top.extend(nodes.into_iter().map(node)),
            Some(graph) => top.push(json!({
                "@id": id(graph),
                "@graph": nodes.into_iter().map(node).collect::<Vec<_>>(),
            })),
        }
    }
    let mut document = Value::Array(top);
    document.sort_all_objects();
    let mut text = serde_json::to_string_pretty(&document).unwrap_or_default();
    text.push('\n');
    text
}

#[cfg(test)]
#[path = "../../tests/internal/import/export/tests.rs"]
mod tests;
