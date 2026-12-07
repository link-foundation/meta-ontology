//! Importers: foreign ontology formats read into duplet links.
//!
//! The trust kernel reads Links Notation and nothing else. Everything the
//! rest of the world publishes its ontologies in (RDF as N-Triples, N-Quads,
//! Turtle, RDF/XML or JSON-LD, SUMO's SUO-KIF, Wikidata's entity JSON,
//! `ConceptNet`'s assertion tables, `FrameNet`'s frame XML, and plain text
//! for a grammar to parse) is turned into links here, *outside* the
//! kernel: an importer can only ever produce data, the kernel then reads
//! that data like any other network, and a mistake in an importer cannot
//! make the kernel prove something about links that were never written.
//!
//! One statement becomes one duplet. What a document says about a name
//! *describes* that name; it does not define it, because the name would
//! exist without the statement and a second statement about it is no
//! redefinition. A description is the anonymous link from the name to the
//! pair of property and value, the same shape the hand-written theories
//! under `networks/theories` use, and it is written indented under the name:
//!
//! | foreign statement | link | written |
//! |---|---|---|
//! | RDF triple `s p o` | `(s (p o))` | `s` / `  p o` |
//! | literal `"x"^^xsd:integer` | the pair `(xsd.integer x)` | |
//! | literal `"x"@en` | the pair `(@en x)` | |
//! | KIF `(subclass Human Hominid)` | `(sumo.Human (sumo.subclass sumo.Hominid))` | `sumo.Human` / `  sumo.subclass sumo.Hominid` |
//! | KIF `(domain part 1 Object)` | `(sumo.part (sumo.domain 1 sumo.Object))` | `sumo.part` / `  sumo.domain 1 sumo.Object` |
//! | KIF `(=> A B)` | the anonymous link `(kif.=> A B)` | `(kif.=> A B)` |
//! | Wikidata claim `Q42 P31 Q5` | `(wd.Q42 (wdt.P31 wd.Q5))` | `wd.Q42` / `  wdt.P31 wd.Q5` |
//! | `ConceptNet` edge `/r/IsA /c/en/cat /c/en/animal` | `(cn.c/en/cat (cn.r/IsA cn.c/en/animal))` | `cn.c/en/cat` / `  cn.r/IsA cn.c/en/animal` |
//! | `FrameNet` frame `Abandonment` inheriting from `Intentionally_affect` | `(framenet.frame/Abandonment (framenet.Inheritance framenet.frame/Intentionally_affect))` | under `framenet.frame/Abandonment` |
//! | plain text, line 1 `The cat`: the token `cat` between positions 1 and 2 | `(doc.1.1 (token (cat doc.1.2)))` | `doc.1.1` / `  token cat doc.1.2` |
//!
//! The only definitions an importer writes are the ones a name cannot exist
//! without: a prefix (`rdfs: namespace <IRI>`) and, when rules are asked
//! for, a rule (`name: rule premises conclusions`).
//!
//! Names are namespace-scoped ([`names::Namer`]): an IRI becomes
//! `prefix.local`, with the same prefix for the same namespace whichever
//! document it came from, so that two ontologies that talk about
//! `rdfs.subClassOf` meet on that name when they are merged. Every prefix
//! that was used is itself written down as a link (`rdfs: namespace <IRI>`),
//! so the IRIs can be recovered from the links. The table of prefixes is
//! links too, `networks/prefixes/well-known.lino`, and a caller may give
//! another one in its place ([`prefixes`]).
//!
//! A name is written the way Links Notation writes any reference: bare when
//! it can be, quoted when it holds a colon, a space, a parenthesis or a
//! quote (an IRI without a known prefix is `'http://example.org/a'`), and as
//! the versioned literal `~1{hex}` when it is empty or holds a line break or
//! another control character, which no quoting can carry. All three read
//! back to the same name.
//!
//! The way back is [`export`]: a network written as N-Triples, N-Quads,
//! Turtle or JSON-LD, each description a triple and every other link
//! written whole as Links Notation, so that importing the export gives the
//! links back and a document can be converted from one format to another.
//!
//! The module has no dependency beyond the kernel's own (`serde_json` for
//! the two JSON formats), does no input or output and fetches nothing: a
//! remote `@context` or an external XML entity is reported, never followed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use crate::kernel::network::write_definitions;
use crate::kernel::{Duplet, Foundation, Network};

pub mod api;
pub mod conceptnet;
pub mod export;
pub mod framenet;
pub mod jsonld;
pub mod kif;
pub mod names;
pub mod prefixes;
pub mod rdfxml;
pub mod scan;
pub mod spill;
mod syntax;
pub mod text;
pub mod turtle;
pub mod wikidata;
pub mod xml;

/// A foreign format an ontology can be read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// RDF N-Triples (`.nt`).
    NTriples,
    /// RDF N-Quads (`.nq`); a graph label becomes the context of its links.
    NQuads,
    /// RDF Turtle (`.ttl`).
    Turtle,
    /// RDF/XML (`.rdf`, `.owl`, and `.xml` unless it is `FrameNet`'s).
    RdfXml,
    /// JSON-LD (`.jsonld`) with an inline `@context`.
    JsonLd,
    /// SUO-KIF, the language of SUMO (`.kif`).
    Kif,
    /// Wikidata entity JSON (`Special:EntityData`, `wbgetentities`, dumps).
    Wikidata,
    /// `ConceptNet` assertions, tab separated (`.csv`, `.tsv`).
    ConceptNet,
    /// `FrameNet` frames, frame relations and semantic types (`.xml`).
    FrameNet,
    /// Plain text (`.txt`): every line a segment of tokens, for a grammar
    /// written as rules to parse (see [`text`]).
    Text,
}

/// Every format, in the order they are documented.
pub const FORMATS: [Format; 10] = [
    Format::NTriples,
    Format::NQuads,
    Format::Turtle,
    Format::RdfXml,
    Format::JsonLd,
    Format::Kif,
    Format::Wikidata,
    Format::ConceptNet,
    Format::FrameNet,
    Format::Text,
];

impl Format {
    /// The name the format is selected by.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NTriples => "ntriples",
            Self::NQuads => "nquads",
            Self::Turtle => "turtle",
            Self::RdfXml => "rdfxml",
            Self::JsonLd => "jsonld",
            Self::Kif => "kif",
            Self::Wikidata => "wikidata",
            Self::ConceptNet => "conceptnet",
            Self::FrameNet => "framenet",
            Self::Text => "text",
        }
    }

    /// The format with this name, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        FORMATS.into_iter().find(|f| f.name() == name)
    }

    /// Guess the format from a file name, looking into `text` only to tell
    /// the two JSON formats and the two XML formats apart. `None` for
    /// `.lino` and unknown extensions.
    #[must_use]
    pub fn detect(file_name: &str, text: &str) -> Option<Self> {
        let extension = file_name.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match extension.as_str() {
            "nt" => Self::NTriples,
            "nq" => Self::NQuads,
            "ttl" => Self::Turtle,
            "rdf" | "owl" => Self::RdfXml,
            "xml" => {
                if framenet::looks_like(text) {
                    Self::FrameNet
                } else {
                    Self::RdfXml
                }
            }
            "jsonld" => Self::JsonLd,
            "kif" => Self::Kif,
            "csv" | "tsv" => Self::ConceptNet,
            "txt" => Self::Text,
            "json" => {
                if wikidata::looks_like(text) {
                    Self::Wikidata
                } else {
                    Self::JsonLd
                }
            }
            _ => return None,
        })
    }
}

/// How a document is to be read.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Name of the import: the context its links are read into and the
    /// scope of its blank nodes.
    pub context: String,
    /// Prefix of names that have no namespace of their own (KIF symbols,
    /// the empty Turtle prefix); the context when `None`. SUMO is published
    /// as many files that share one vocabulary: importing each under its
    /// own context and the namespace `sumo` keeps where a statement came
    /// from and still gives `Human` one name.
    pub namespace: Option<String>,
    /// Extra `prefix -> namespace IRI` pairs; they win over the table.
    pub prefixes: Vec<(String, String)>,
    /// The table of prefixes every name is written with; the built-in one
    /// ([`prefixes::well_known`]) when `None`. See [`prefixes`].
    pub prefix_table: Option<prefixes::Table>,
    /// Also use the prefixes the document declares for namespaces that
    /// have none (see [`names`]). Names then depend on the document's own
    /// abbreviations: right for reading one document, and to be used with
    /// care when several are merged.
    pub declared_prefixes: bool,
    /// Base IRI that relative IRIs are resolved against.
    pub base: Option<String>,
    /// Languages to keep labels in (Wikidata only); empty keeps all.
    pub languages: Vec<String>,
    /// Also read Horn implications as kernel rules (KIF only).
    pub rules: bool,
    /// The foundation whose words those rules are written with (`rule`,
    /// and the conjunction of several premises); the core when `None`.
    pub foundation: Option<Arc<Foundation>>,
    /// Keep the case of words as written (plain text only); by default a
    /// word is read in lower case and its written form kept as its
    /// `surface`.
    pub keep_case: bool,
}

impl Options {
    /// Options for an import named `context`.
    #[must_use]
    pub fn named(context: &str) -> Self {
        Self {
            context: context.to_owned(),
            ..Self::default()
        }
    }
}

/// A document that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportError {
    /// Line the reader stopped at, counted from 1; 0 when not known.
    pub line: usize,
    /// What was wrong.
    pub message: String,
}

impl ImportError {
    /// An error at `line`.
    #[must_use]
    pub fn at(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            f.write_str(&self.message)
        } else {
            write!(f, "line {}: {}", self.line, self.message)
        }
    }
}

impl std::error::Error for ImportError {}

/// The links a document was read into.
#[derive(Debug, Clone, Default)]
pub struct Imported {
    /// The links in document order, each with the context it belongs to
    /// (the import's own, or a named graph's), without repetitions.
    pub links: Vec<(Arc<str>, Duplet)>,
    /// Statements read from the document, repetitions included.
    pub statements: usize,
    /// The prefixes that were used: `prefix -> namespace IRI`.
    pub prefixes: BTreeMap<String, String>,
    /// The prefixes the document declares for namespaces in which a name
    /// kept its full IRI; pass them as [`Options::prefixes`] to use them.
    pub declared: BTreeMap<String, String>,
    /// What was left out and why (never silently).
    pub notes: Vec<String>,
}

impl Imported {
    /// The links as one network, each in its context.
    #[must_use]
    pub fn to_network(&self) -> Network {
        self.to_network_in(Foundation::core())
    }

    /// The links as one network that is read under `foundation`.
    #[must_use]
    pub fn to_network_in(&self, foundation: Arc<Foundation>) -> Network {
        let mut net = Network::with_foundation(foundation);
        for (context, duplet) in &self.links {
            net.insert(duplet.clone(), context);
        }
        net
    }

    /// The links as Links Notation: every name once, with what the
    /// document says about it indented under it.
    #[must_use]
    pub fn to_lino(&self) -> String {
        self.to_lino_in(&Foundation::core())
    }

    /// The links as Links Notation written with the words of `foundation`,
    /// so that a kernel reading under it reads them back. It is the text
    /// [`Self::to_network_in`] serialises to, written without building the
    /// network: a link that several contexts hold is written once.
    #[must_use]
    pub fn to_lino_in(&self, foundation: &Foundation) -> String {
        // Within one context the links are distinct already.
        let one_context = self.links.windows(2).all(|pair| pair[0].0 == pair[1].0);
        let mut seen = BTreeSet::new();
        let distinct: Vec<&Duplet> = self
            .links
            .iter()
            .map(|(_, duplet)| duplet)
            .filter(|duplet| one_context || seen.insert(*duplet))
            .collect();
        write_definitions(foundation, &distinct)
    }

    /// The links grouped by context, each as Links Notation, in the order
    /// the contexts first occur.
    #[must_use]
    pub fn documents(&self) -> Vec<(String, String)> {
        self.documents_in(&Foundation::core())
    }

    /// [`Self::documents`], written with the words of `foundation`.
    #[must_use]
    pub fn documents_in(&self, foundation: &Foundation) -> Vec<(String, String)> {
        let mut contexts: Vec<(&str, Vec<&Duplet>)> = Vec::new();
        let mut index: BTreeMap<&str, usize> = BTreeMap::new();
        for (context, duplet) in &self.links {
            let at = *index.entry(context).or_insert_with(|| {
                contexts.push((context, Vec::new()));
                contexts.len() - 1
            });
            contexts[at].1.push(duplet);
        }
        contexts
            .into_iter()
            .map(|(context, duplets)| (context.to_owned(), write_definitions(foundation, &duplets)))
            .collect()
    }
}

/// Read `text`, written in `format`, into links.
///
/// A line end is one line feed however the document was saved: a carriage
/// return, alone or before a line feed, is read as the line feed (as XML
/// prescribes for its own documents), so a file gives the same links on
/// every system. A carriage return a string spells as an escape is kept.
pub fn import(format: Format, text: &str, options: &Options) -> Result<Imported, ImportError> {
    let unix;
    let text = if text.contains('\r') {
        unix = text.replace("\r\n", "\n").replace('\r', "\n");
        unix.as_str()
    } else {
        text
    };
    let first = read(format, text, options, names::Sink::new(options))?;
    if !options.declared_prefixes || first.declared.is_empty() {
        return Ok(first);
    }
    let namer = names::Namer::adopting(options, &first.declared);
    read(format, text, options, names::Sink::with(namer, options))
}

fn read(
    format: Format,
    text: &str,
    options: &Options,
    mut sink: names::Sink,
) -> Result<Imported, ImportError> {
    match format {
        Format::NTriples => turtle::read(text, turtle::Dialect::NTriples, options, &mut sink)?,
        Format::NQuads => turtle::read(text, turtle::Dialect::NQuads, options, &mut sink)?,
        Format::Turtle => turtle::read(text, turtle::Dialect::Turtle, options, &mut sink)?,
        Format::RdfXml => rdfxml::read(text, options, &mut sink)?,
        Format::JsonLd => jsonld::read(text, options, &mut sink)?,
        Format::Kif => kif::read(text, options, &mut sink)?,
        Format::Wikidata => wikidata::read(text, options, &mut sink)?,
        Format::ConceptNet => conceptnet::read(text, &mut sink)?,
        Format::FrameNet => framenet::read(text, &mut sink)?,
        Format::Text => text::read(text, options, &mut sink),
    }
    Ok(sink.finish())
}

#[cfg(test)]
#[path = "../../tests/internal/import/mod.rs"]
mod tests;
