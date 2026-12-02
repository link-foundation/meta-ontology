//! Names for foreign identifiers, and the sink every importer writes to.
//!
//! An IRI is long and a link is read by people, so an IRI is written as
//! `prefix.local`: `http://www.w3.org/2000/01/rdf-schema#Class` is
//! `rdfs.Class`. The prefix of a namespace is decided in this order:
//!
//! 1. what the caller asked for ([`super::Options::prefixes`]);
//! 2. the built-in table [`WELL_KNOWN`], so that the popular vocabularies
//!    have the same names whichever document mentions them and however that
//!    document abbreviates them.
//!
//! An IRI in no known namespace keeps its full text as its name. The name
//! of an IRI is therefore a function of the IRI and of what the caller
//! asked for, and of nothing else: the same resource has the same name in
//! every document and in every serialisation of a document, which is what
//! lets two imports meet on it when they are merged.
//!
//! What a document itself declares (`@prefix`, `xmlns:`, `@context`) is an
//! abbreviation private to that document: two documents are free to call
//! one namespace by two prefixes, or two namespaces by one. It does not
//! name anything by default. The declarations of the namespaces that were
//! left without a prefix are handed back
//! ([`Imported::declared`](super::Imported::declared)) so that a caller can
//! pass them on as its own, and
//! [`Options::declared_prefixes`](super::Options::declared_prefixes) asks
//! for exactly that: the document is read once to learn them and once more
//! to use them, so every name is decided before the first link is written.
//!
//! A blank node is local to its document, so its name carries the import's:
//! `_.schema.b.x` for `_:x`, `_.schema.g.3` for the third anonymous node.
//!
//! A literal is the pair of its datatype and its lexical form, type first
//! like every other typing link: `(xsd.integer 42)`, `(xsd.string Person)`,
//! and `(@en Person)` for a language-tagged string. A lexical form that
//! starts with `$` would read as a pattern variable, so it (and one that
//! starts with `\`) is written with a leading `\`.

use std::collections::hash_map::{Entry, RandomState};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;
use std::sync::Arc;

use super::{Imported, Options};
use crate::kernel::{Duplet, Term};

/// `rdf:` namespace.
pub const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
/// `rdfs:` namespace.
pub const RDFS: &str = "http://www.w3.org/2000/01/rdf-schema#";
/// `xsd:` namespace.
pub const XSD: &str = "http://www.w3.org/2001/XMLSchema#";

/// Namespaces that always get the same prefix.
pub const WELL_KNOWN: [(&str, &str); 73] = [
    ("rdf", RDF),
    ("rdfs", RDFS),
    ("xsd", XSD),
    ("owl", "http://www.w3.org/2002/07/owl#"),
    ("xml", "http://www.w3.org/XML/1998/namespace"),
    ("schema", "https://schema.org/"),
    ("schema", "http://schema.org/"),
    ("skos", "http://www.w3.org/2004/02/skos/core#"),
    ("foaf", "http://xmlns.com/foaf/0.1/"),
    ("dc", "http://purl.org/dc/elements/1.1/"),
    ("dcterms", "http://purl.org/dc/terms/"),
    ("dcam", "http://purl.org/dc/dcam/"),
    ("dctype", "http://purl.org/dc/dcmitype/"),
    ("prov", "http://www.w3.org/ns/prov#"),
    ("vann", "http://purl.org/vocab/vann/"),
    ("void", "http://rdfs.org/ns/void#"),
    ("dcat", "http://www.w3.org/ns/dcat#"),
    ("sh", "http://www.w3.org/ns/shacl#"),
    ("time", "http://www.w3.org/2006/time#"),
    ("geo", "http://www.opengis.net/ont/geosparql#"),
    ("wgs", "http://www.w3.org/2003/01/geo/wgs84_pos#"),
    ("cc", "http://creativecommons.org/ns#"),
    ("vs", "http://www.w3.org/2003/06/sw-vocab-status/ns#"),
    ("wd", "http://www.wikidata.org/entity/"),
    ("wdt", "http://www.wikidata.org/prop/direct/"),
    ("wdp", "http://www.wikidata.org/prop/"),
    ("wikibase", "http://wikiba.se/ontology#"),
    ("dbo", "http://dbpedia.org/ontology/"),
    ("dbr", "http://dbpedia.org/resource/"),
    ("dbp", "http://dbpedia.org/property/"),
    ("cn", "http://conceptnet.io/"),
    ("framenet", "http://framenet.icsi.berkeley.edu/"),
    ("sumo", "http://www.ontologyportal.org/SUMO.owl#"),
    ("obo", "http://purl.obolibrary.org/obo/"),
    ("oboInOwl", "http://www.geneontology.org/formats/oboInOwl#"),
    ("cyc", "http://sw.opencyc.org/concept/"),
    ("cycAnnot", "http://sw.cyc.com/CycAnnotations_v1#"),
    ("ontolex", "http://www.w3.org/ns/lemon/ontolex#"),
    ("lime", "http://www.w3.org/ns/lemon/lime#"),
    ("synsem", "http://www.w3.org/ns/lemon/synsem#"),
    ("decomp", "http://www.w3.org/ns/lemon/decomp#"),
    ("vartrans", "http://www.w3.org/ns/lemon/vartrans#"),
    ("lemon", "http://lemon-model.net/lemon#"),
    ("wn", "https://globalwordnet.github.io/schemas/wn#"),
    ("ili", "http://globalwordnet.org/ili/"),
    ("wnid", "https://en-word.net/id/"),
    ("wnlemma", "https://en-word.net/lemma/"),
    ("wn20schema", "http://www.w3.org/2006/03/wn/wn20/schema/"),
    ("lexinfo", "http://www.lexinfo.net/ontology/2.0/lexinfo#"),
    ("bn", "http://babelnet.org/rdf/"),
    (
        "dul",
        "http://www.ontologydesignpatterns.org/ont/dul/DUL.owl#",
    ),
    ("skosxl", "http://www.w3.org/2008/05/skos-xl#"),
    ("vcard", "http://www.w3.org/2006/vcard/ns#"),
    ("org", "http://www.w3.org/ns/org#"),
    ("adms", "http://www.w3.org/ns/adms#"),
    ("bibo", "http://purl.org/ontology/bibo/"),
    ("pav", "http://purl.org/pav/"),
    ("wot", "http://xmlns.com/wot/0.1/"),
    ("grddl", "http://www.w3.org/2003/g/data-view#"),
    ("xhv", "http://www.w3.org/1999/xhtml/vocab#"),
    ("eli", "http://data.europa.eu/eli/ontology#"),
    ("gr", "http://purl.org/goodrelations/v1#"),
    ("sioc", "http://rdfs.org/sioc/ns#"),
    ("doap", "http://usefulinc.com/ns/doap#"),
    ("qb", "http://purl.org/linked-data/cube#"),
    ("sosa", "http://www.w3.org/ns/sosa/"),
    ("ssn", "http://www.w3.org/ns/ssn/"),
    ("odrl", "http://www.w3.org/ns/odrl/2/"),
    ("hydra", "http://www.w3.org/ns/hydra/core#"),
    ("as", "https://www.w3.org/ns/activitystreams#"),
    ("ldp", "http://www.w3.org/ns/ldp#"),
    ("oa", "http://www.w3.org/ns/oa#"),
    ("gn", "http://www.geonames.org/ontology#"),
];

/// An RDF term.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// An IRI, absolute when a base was known.
    Iri(String),
    /// A blank node with the label the document gave it.
    Blank(String),
    /// A blank node the document did not label, numbered in document order.
    Fresh(usize),
    /// A literal.
    Literal {
        /// The lexical form.
        lexical: String,
        /// The datatype IRI; `None` is `xsd:string`.
        datatype: Option<String>,
        /// The language tag, for language-tagged strings.
        language: Option<String>,
    },
}

impl Node {
    /// An IRI node.
    #[must_use]
    pub fn iri(iri: impl Into<String>) -> Self {
        Self::Iri(iri.into())
    }

    /// A plain string literal.
    #[must_use]
    pub fn string(lexical: impl Into<String>) -> Self {
        Self::Literal {
            lexical: lexical.into(),
            datatype: None,
            language: None,
        }
    }

    /// A literal of the given datatype IRI.
    #[must_use]
    pub fn typed(lexical: impl Into<String>, datatype: impl Into<String>) -> Self {
        Self::Literal {
            lexical: lexical.into(),
            datatype: Some(datatype.into()),
            language: None,
        }
    }

    /// A language-tagged string.
    #[must_use]
    pub fn tagged(lexical: impl Into<String>, language: impl Into<String>) -> Self {
        Self::Literal {
            lexical: lexical.into(),
            datatype: None,
            language: Some(language.into()),
        }
    }
}

/// True when `label` can stand before the dot of a name.
fn is_label(label: &str) -> bool {
    let mut chars = label.chars();
    chars.next().is_some_and(char::is_alphabetic)
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
}

/// Write a lexical form as a name that is never a pattern variable.
#[must_use]
pub fn lexical_name(lexical: &str) -> Term {
    if lexical.starts_with('$') || lexical.starts_with('\\') {
        Term::name(format!("\\{lexical}"))
    } else {
        Term::name(lexical)
    }
}

/// Decides the name of every IRI and blank node of one import.
#[derive(Debug, Clone)]
pub struct Namer {
    scope: String,
    namespace: String,
    /// `namespace IRI -> prefix`.
    by_namespace: HashMap<String, String>,
    /// `prefix -> namespace IRI` it was first given to.
    by_label: HashMap<String, String>,
    /// Namespaces fixed by the caller or the built-in table.
    fixed: HashSet<String>,
    /// Namespace IRIs, longest first, for the longest-match lookup.
    ordered: Vec<String>,
    used: BTreeMap<String, String>,
    /// What the document declares, in the order it does: `(prefix,
    /// namespace IRI)`.
    declared: Vec<(String, String)>,
    /// The term of every IRI named so far: a document repeats its
    /// predicates and subjects, and the links that hold one share it.
    terms: HashMap<Box<str>, Term>,
}

impl Namer {
    /// A namer for an import called `scope`, with the built-in table and
    /// the caller's prefixes.
    #[must_use]
    pub fn new(options: &Options) -> Self {
        let mut namer = Self {
            scope: options.context.clone(),
            namespace: options
                .namespace
                .clone()
                .unwrap_or_else(|| options.context.clone()),
            by_namespace: HashMap::new(),
            by_label: HashMap::new(),
            fixed: HashSet::new(),
            ordered: Vec::new(),
            used: BTreeMap::new(),
            declared: Vec::new(),
            terms: HashMap::new(),
        };
        for (label, namespace) in &options.prefixes {
            namer.bind(label, namespace, true);
        }
        // A prefix the caller took names the caller's namespace only.
        for (label, namespace) in WELL_KNOWN {
            if !options.prefixes.iter().any(|(taken, _)| taken == label) {
                namer.bind(label, namespace, true);
            }
        }
        namer
    }

    /// A namer that also uses `declared`, the prefixes a first reading of
    /// the document found it to declare for namespaces that have none. A
    /// prefix that already names another namespace is not reused.
    #[must_use]
    pub fn adopting(options: &Options, declared: &BTreeMap<String, String>) -> Self {
        let mut namer = Self::new(options);
        for (label, namespace) in declared {
            namer.bind(label, namespace, false);
        }
        namer
    }

    /// The name of the import.
    #[must_use]
    pub fn scope(&self) -> &str {
        &self.scope
    }

    fn bind(&mut self, label: &str, namespace: &str, fixed: bool) {
        if namespace.is_empty() || !is_label(label) || self.by_namespace.contains_key(namespace) {
            return;
        }
        // A prefix names one namespace; `schema` for both the `http` and
        // the `https` spelling is the one exception the table makes.
        if !fixed && self.by_label.contains_key(label) {
            return;
        }
        self.by_label
            .entry(label.to_owned())
            .or_insert_with(|| namespace.to_owned());
        self.by_namespace
            .insert(namespace.to_owned(), label.to_owned());
        if fixed {
            self.fixed.insert(namespace.to_owned());
        }
        let at = self
            .ordered
            .partition_point(|known| known.len() > namespace.len());
        self.ordered.insert(at, namespace.to_owned());
    }

    /// The prefix of names that have no namespace of their own.
    #[must_use]
    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    /// Record a prefix the document declares; the empty prefix stands for
    /// the import's namespace. A declaration names nothing (see the module
    /// documentation): it is kept for [`Self::declared`].
    pub fn declare(&mut self, label: &str, namespace: &str) {
        let label = if label.is_empty() {
            self.namespace.clone()
        } else {
            label.to_owned()
        };
        if !namespace.is_empty() && is_label(&label) {
            self.declared.push((label, namespace.to_owned()));
        }
    }

    /// The declarations of the document that would have shortened a name
    /// of `links`: `prefix -> namespace IRI` for every declared namespace
    /// in which some IRI kept its full text. A prefix the document gives to
    /// several namespaces stands for the first of them.
    #[must_use]
    pub fn declared(&self, links: &[(Arc<str>, Duplet)]) -> BTreeMap<String, String> {
        let mut taken = HashSet::new();
        // The declarations that name a namespace nothing else names, and
        // whether an IRI was found in it.
        let mut open: Vec<(&str, &str, bool)> = self
            .declared
            .iter()
            .filter(|(_, namespace)| {
                !self.by_namespace.contains_key(namespace) && taken.insert(namespace.as_str())
            })
            .map(|(label, namespace)| (label.as_str(), namespace.as_str(), false))
            .collect();
        let mut left = open.len();
        for (context, duplet) in links {
            if left == 0 {
                break;
            }
            // An IRI without a known namespace is its own name.
            let mut check = |name: &str| {
                for (_, namespace, found) in &mut open {
                    if !*found && name.len() > namespace.len() && name.starts_with(*namespace) {
                        *found = true;
                        left -= 1;
                    }
                }
            };
            check(context);
            if duplet.is_anonymous() {
                // A description `(s (p o))`: the object of a property is a
                // resource, where the second name of a literal is its text.
                iris_of(&duplet.source, &mut check);
                for term in duplet.target.flatten_list() {
                    iris_of(term, &mut check);
                }
            } else {
                for term in [&duplet.id, &duplet.source, &duplet.target] {
                    iris_of(term, &mut check);
                }
            }
        }
        let mut out = BTreeMap::new();
        for (label, namespace, found) in open {
            if found && !out.contains_key(label) {
                out.insert(label.to_owned(), namespace.to_owned());
            }
        }
        out
    }

    /// The name of an IRI: `prefix.local` in the longest known namespace
    /// that leaves a local part, the IRI itself otherwise.
    pub fn iri(&mut self, iri: &str) -> String {
        let found = self
            .ordered
            .iter()
            .find(|namespace| iri.len() > namespace.len() && iri.starts_with(namespace.as_str()));
        if let Some(namespace) = found {
            let label = &self.by_namespace[namespace];
            if !self.used.contains_key(label) {
                self.used
                    .insert(label.clone(), self.by_label[label].clone());
            }
            format!("{label}.{}", &iri[namespace.len()..])
        } else if iri.starts_with('$') {
            format!("\\{iri}")
        } else {
            iri.to_owned()
        }
    }

    /// The name of a symbol that belongs to the import itself. When the
    /// import's namespace is a known prefix (`sumo`), the symbol is in that
    /// namespace and the prefix is recorded as used.
    pub fn local(&mut self, symbol: &str) -> String {
        if let Some(namespace) = self.by_label.get(&self.namespace) {
            self.used
                .entry(self.namespace.clone())
                .or_insert_with(|| namespace.clone());
        }
        format!("{}.{symbol}", self.namespace)
    }

    /// The name of a labelled blank node.
    #[must_use]
    pub fn blank(&self, label: &str) -> String {
        format!("_.{}.b.{label}", self.scope)
    }

    /// The name of the `n`-th unlabelled blank node.
    #[must_use]
    pub fn fresh(&self, n: usize) -> String {
        format!("_.{}.g.{n}", self.scope)
    }

    /// The term of an IRI: its name ([`Self::iri`]), found once and shared.
    pub fn iri_term(&mut self, iri: &str) -> Term {
        if !self.terms.contains_key(iri) {
            let term = Term::name(self.iri(iri));
            self.terms.insert(iri.into(), term);
        }
        self.terms[iri].clone()
    }

    /// The term of a node.
    pub fn term(&mut self, node: &Node) -> Term {
        match node {
            Node::Iri(iri) => self.iri_term(iri),
            Node::Blank(label) => Term::name(self.blank(label)),
            Node::Fresh(n) => Term::name(self.fresh(*n)),
            Node::Literal {
                lexical,
                datatype,
                language,
            } => {
                let kind = match (language, datatype.as_deref().unwrap_or("")) {
                    // `@en` is no IRI and names itself.
                    (Some(tag), _) => self.iri_term(&format!("@{}", tag.to_ascii_lowercase())),
                    (None, "") => self.iri_term(&format!("{XSD}string")),
                    (None, iri) => self.iri_term(iri),
                };
                Term::pair(kind, lexical_name(lexical))
            }
        }
    }
}

/// Call `each` with the names in `term` that stand for an IRI or a blank
/// node. The lexical form of a literal, the second member of the pair
/// [`Namer::term`] writes, is a name too, but of no resource.
fn iris_of(term: &Term, each: &mut impl FnMut(&str)) {
    match term {
        Term::Name(name) => each(name),
        Term::Pair(kind, value) => {
            iris_of(kind, each);
            if !matches!((&**kind, &**value), (Term::Name(_), Term::Name(_))) {
                iris_of(value, each);
            }
        }
        Term::Link(duplet) => {
            for term in [&duplet.id, &duplet.source, &duplet.target] {
                iris_of(term, each);
            }
        }
    }
}

/// Where importers put what they read.
#[derive(Debug)]
pub struct Sink {
    /// The namer of this import.
    pub namer: Namer,
    context: Arc<str>,
    /// One shared text for every context.
    contexts: HashMap<String, Arc<str>>,
    links: Vec<(Arc<str>, Duplet)>,
    /// Where a link stands in `links`, by the hash of its context and
    /// duplet: a link is kept once, and so is its text.
    seen: HashMap<u64, usize>,
    /// The links whose hash an earlier, different link has too.
    clashes: Vec<usize>,
    hasher: RandomState,
    statements: usize,
    fresh: usize,
    notes: Vec<String>,
    counted: BTreeMap<String, usize>,
}

impl Sink {
    /// An empty sink for an import with these options.
    #[must_use]
    pub fn new(options: &Options) -> Self {
        Self::with(Namer::new(options), options)
    }

    /// An empty sink whose names are decided by `namer`.
    #[must_use]
    pub fn with(namer: Namer, options: &Options) -> Self {
        Self {
            namer,
            context: Arc::from(options.context.as_str()),
            contexts: HashMap::new(),
            links: Vec::new(),
            seen: HashMap::new(),
            clashes: Vec::new(),
            hasher: RandomState::new(),
            statements: 0,
            fresh: 0,
            notes: Vec::new(),
            counted: BTreeMap::new(),
        }
    }

    /// A blank node nobody else has.
    pub const fn fresh(&mut self) -> Node {
        self.fresh += 1;
        Node::Fresh(self.fresh)
    }

    /// Write one link into the import's own context.
    pub fn link(&mut self, duplet: Duplet) {
        self.statements += 1;
        self.keep(Arc::clone(&self.context), duplet);
    }

    /// Keep a link, in the form a network holds it, unless `context`
    /// already has it.
    fn keep(&mut self, context: Arc<str>, duplet: Duplet) {
        let duplet = duplet.normalized();
        let hash = self.hasher.hash_one((&*context, &duplet));
        let links = &self.links;
        let same = |at: usize| *links[at].0 == *context && links[at].1 == duplet;
        match self.seen.entry(hash) {
            Entry::Occupied(first) => {
                if same(*first.get()) || self.clashes.iter().any(|&at| same(at)) {
                    return;
                }
                self.clashes.push(links.len());
            }
            Entry::Vacant(free) => {
                free.insert(links.len());
            }
        }
        self.links.push((context, duplet));
    }

    /// Write a link that is not a statement of the document: something the
    /// importer adds about what it read (a rule read from an implication).
    pub fn extra(&mut self, duplet: Duplet) {
        self.keep(Arc::clone(&self.context), duplet);
    }

    /// Write the triple `subject predicate object`, in the named graph
    /// `graph` when there is one. The subject of a triple is an IRI or a
    /// blank node; anything else is reported by the caller.
    ///
    /// A triple *describes* its subject: it is the anonymous link from the
    /// subject to the pair of predicate and object, `(s (p o))`. It is not
    /// a definition of the subject: a document may state any number of
    /// triples about one resource, and the resource exists without each.
    pub fn triple(&mut self, subject: &Node, predicate: &str, object: &Node, graph: Option<&Node>) {
        let duplet = Term::pair(
            self.namer.term(subject),
            Term::pair(self.namer.iri_term(predicate), self.namer.term(object)),
        )
        .to_duplet();
        match graph {
            Some(node) => {
                // A context is a name, not notation: it is not quoted.
                let term = self.namer.term(node);
                let context = term
                    .as_name()
                    .map_or_else(|| term.to_string(), str::to_owned);
                let context = if let Some(known) = self.contexts.get(&context) {
                    Arc::clone(known)
                } else {
                    let shared: Arc<str> = Arc::from(context.as_str());
                    self.contexts.insert(context, Arc::clone(&shared));
                    shared
                };
                self.statements += 1;
                self.keep(context, duplet);
            }
            None => self.link(duplet),
        }
    }

    /// Say once what was left out.
    pub fn note(&mut self, note: impl Into<String>) {
        let note = note.into();
        if !self.notes.contains(&note) {
            self.notes.push(note);
        }
    }

    /// Count something that was left out; reported as one note with the
    /// total when the import is finished.
    pub fn count(&mut self, what: &str) {
        *self.counted.entry(what.to_owned()).or_insert(0) += 1;
    }

    /// Close the import: the links, then one `prefix: namespace IRI` link
    /// for every prefix that was used.
    #[must_use]
    pub fn finish(mut self) -> Imported {
        let prefixes = std::mem::take(&mut self.namer.used);
        let declared = self.namer.declared(&self.links);
        for (label, namespace) in &prefixes {
            let duplet = Duplet::new(
                Term::name(label.clone()),
                Term::name("namespace"),
                Term::name(namespace.clone()),
            );
            self.extra(duplet);
        }
        for (what, n) in &self.counted {
            self.notes.push(format!("{what}: {n}"));
        }
        Imported {
            links: self.links,
            statements: self.statements,
            prefixes,
            declared,
            notes: self.notes,
        }
    }
}

/// True when `iri` starts with a scheme (`http:`, `urn:`, ...).
#[must_use]
pub fn is_absolute(iri: &str) -> bool {
    let Some((scheme, _)) = iri.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Remove `.` and `..` segments from a path (RFC 3986, 5.2.4).
fn remove_dot_segments(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let segments: Vec<&str> = path.split('/').collect();
    let last = segments.len() - 1;
    for (i, segment) in segments.iter().enumerate() {
        match *segment {
            "." => {
                if i == last {
                    out.push("");
                }
            }
            ".." => {
                if out.len() > 1 {
                    out.pop();
                }
                if i == last {
                    out.push("");
                }
            }
            other => out.push(other),
        }
    }
    out.join("/")
}

/// Resolve `reference` against `base` (RFC 3986, 5.2). Without a base, or
/// when the reference is already absolute, the reference is returned as it
/// is written.
#[must_use]
pub fn resolve(base: Option<&str>, reference: &str) -> String {
    let Some(base) = base else {
        return reference.to_owned();
    };
    if is_absolute(reference) {
        return reference.to_owned();
    }
    let (base_no_fragment, _) = base.split_once('#').unwrap_or((base, ""));
    if reference.is_empty() {
        return base_no_fragment.to_owned();
    }
    if reference.starts_with('#') {
        return format!("{base_no_fragment}{reference}");
    }
    let (base_no_query, _) = base_no_fragment
        .split_once('?')
        .unwrap_or((base_no_fragment, ""));
    if reference.starts_with('?') {
        return format!("{base_no_query}{reference}");
    }
    let Some((scheme, rest)) = base_no_query.split_once(':') else {
        return reference.to_owned();
    };
    if reference.starts_with("//") {
        return format!("{scheme}:{reference}");
    }
    let (authority, path) = rest.strip_prefix("//").map_or(("", rest), |after| {
        let end = after.find('/').unwrap_or(after.len());
        (&rest[..end + 2], &after[end..])
    });
    let (reference_path, suffix) = reference
        .find(['?', '#'])
        .map_or((reference, ""), |at| reference.split_at(at));
    let merged = if reference_path.starts_with('/') {
        reference_path.to_owned()
    } else {
        let directory = path.rfind('/').map_or("/", |at| &path[..=at]);
        format!("{directory}{reference_path}")
    };
    format!(
        "{scheme}:{authority}{}{suffix}",
        remove_dot_segments(&merged)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn namer() -> Namer {
        Namer::new(&Options::named("doc"))
    }

    #[test]
    fn well_known_namespaces_have_one_prefix() {
        let mut n = namer();
        assert_eq!(
            n.iri("http://www.w3.org/2000/01/rdf-schema#Class"),
            "rdfs.Class"
        );
        assert_eq!(n.iri("http://schema.org/Person"), "schema.Person");
        assert_eq!(n.iri("https://schema.org/Person"), "schema.Person");
        assert_eq!(n.iri("http://www.wikidata.org/prop/direct/P31"), "wdt.P31");
        assert_eq!(n.iri("http://www.wikidata.org/prop/P31"), "wdp.P31");
        assert_eq!(n.iri("http://www.wikidata.org/entity/Q5"), "wd.Q5");
        // The namespace itself has no local part and keeps its IRI.
        assert_eq!(
            n.iri("http://www.w3.org/2002/07/owl#"),
            "http://www.w3.org/2002/07/owl#"
        );
        assert_eq!(n.iri("http://example.org/x"), "http://example.org/x");
        assert_eq!(n.used["schema"], "https://schema.org/");
        assert!(!n.used.contains_key("owl"));
    }

    #[test]
    fn the_table_gives_a_prefix_to_one_namespace() {
        let mut namespaces = HashSet::new();
        let mut labels: HashMap<&str, &str> = HashMap::new();
        for (label, namespace) in WELL_KNOWN {
            assert!(is_label(label), "{label}");
            assert!(namespaces.insert(namespace), "{namespace} is listed twice");
            let first = labels.entry(label).or_insert(namespace);
            // Schema.org is published under both spellings of one address.
            assert!(
                *first == namespace || label == "schema",
                "{label} names {first} and {namespace}"
            );
        }
    }

    fn declare_all(n: &mut Namer) {
        n.declare("s", "http://schema.org/");
        n.declare("owl", "http://example.org/not-owl#");
        n.declare("ex", "http://example.org/");
        n.declare("ex", "http://example.org/again/");
        n.declare("", "http://example.org/default#");
        n.declare("bad label", "http://example.org/bad/");
        n.declare("unused", "http://example.org/unused/");
    }

    const IRIS: [&str; 6] = [
        "http://schema.org/Thing",
        "http://example.org/not-owl#Thing",
        "http://example.org/default#a",
        "http://example.org/bad/a",
        "http://example.org/again/a",
        "http://example.net/a",
    ];

    /// One link for every IRI of `IRIS`, named by `n`.
    fn named(n: &mut Namer) -> Vec<(Arc<str>, Duplet)> {
        IRIS.iter()
            .map(|iri| {
                let duplet = Duplet::new(
                    Term::name(n.iri(iri)),
                    Term::name(n.iri(&format!("{RDF}type"))),
                    Term::name(n.iri(&format!("{RDFS}Class"))),
                );
                (Arc::from("doc"), duplet)
            })
            .collect()
    }

    #[test]
    fn a_declaration_is_wanted_by_an_iri_and_not_by_the_text_of_a_literal() {
        let options = Options::named("doc");
        let read = |object: &Node, graph: Option<&Node>| {
            let mut sink = Sink::new(&options);
            sink.namer.declare("ex", "http://example.org/");
            sink.namer.declare("kind", "http://example.net/kind#");
            let subject = Node::iri("https://schema.org/Thing");
            sink.triple(&subject, &format!("{RDFS}seeAlso"), object, graph);
            sink.finish().declared
        };
        let ex = BTreeMap::from([("ex".to_owned(), "http://example.org/".to_owned())]);
        assert_eq!(read(&Node::iri("http://example.org/a"), None), ex);
        // The text of a literal names nothing, its datatype does.
        assert!(read(&Node::string("http://example.org/a"), None).is_empty());
        assert!(read(&Node::tagged("http://example.org/a", "en"), None).is_empty());
        let typed = Node::typed("http://example.org/a", "http://example.net/kind#url");
        assert_eq!(read(&typed, None).into_keys().collect::<Vec<_>>(), ["kind"]);
        // A named graph is a name of the document too.
        let graph = Node::iri("http://example.org/graph");
        assert_eq!(read(&Node::string("x"), Some(&graph)), ex);
    }

    #[test]
    fn what_a_document_declares_names_nothing() {
        let mut n = namer();
        declare_all(&mut n);
        let names: Vec<String> = IRIS.iter().map(|iri| n.iri(iri)).collect();
        assert_eq!(
            names,
            [
                "schema.Thing",
                "http://example.org/not-owl#Thing",
                "http://example.org/default#a",
                "http://example.org/bad/a",
                "http://example.org/again/a",
                "http://example.net/a",
            ]
        );
        // Declared after or before its use: an IRI has one name.
        n.declare("net", "http://example.net/");
        assert_eq!(n.iri("http://example.net/a"), "http://example.net/a");
        // The declarations that would have shortened a name are handed
        // back: not the unused one, not the well-known namespace's, and a
        // prefix stands for the first namespace it was given.
        let links = named(&mut n);
        let declared: Vec<(String, String)> = n.declared(&links).into_iter().collect();
        assert_eq!(
            declared,
            [
                ("doc", "http://example.org/default#"),
                ("ex", "http://example.org/"),
                ("net", "http://example.net/"),
                ("owl", "http://example.org/not-owl#"),
            ]
            .map(|(label, namespace)| (label.to_owned(), namespace.to_owned()))
        );
    }

    #[test]
    fn declared_prefixes_can_be_adopted_but_never_rename_a_known_namespace() {
        let mut first = namer();
        declare_all(&mut first);
        let links = named(&mut first);
        let mut n = Namer::adopting(&Options::named("doc"), &first.declared(&links));
        let names: Vec<String> = IRIS.iter().map(|iri| n.iri(iri)).collect();
        assert_eq!(
            names,
            [
                "schema.Thing",
                // `owl` is the prefix of OWL and of nothing else.
                "ex.not-owl#Thing",
                "doc.a",
                "ex.bad/a",
                "ex.again/a",
                "http://example.net/a",
            ]
        );
        assert_eq!(n.used["ex"], "http://example.org/");
    }

    #[test]
    fn the_caller_decides_first() {
        let mut options = Options::named("doc");
        options
            .prefixes
            .push(("s".to_owned(), "https://schema.org/".to_owned()));
        let mut n = Namer::new(&options);
        assert_eq!(n.iri("https://schema.org/Person"), "s.Person");
        assert_eq!(n.iri("http://schema.org/Person"), "schema.Person");
        // English WordNet calls the Dublin Core terms `dc`; a caller who
        // goes along does not run them together with the Dublin Core
        // elements, which the table calls `dc`.
        let mut options = Options::named("doc");
        options
            .prefixes
            .push(("dc".to_owned(), "http://purl.org/dc/terms/".to_owned()));
        let mut n = Namer::new(&options);
        assert_eq!(n.iri("http://purl.org/dc/terms/title"), "dc.title");
        assert_eq!(
            n.iri("http://purl.org/dc/elements/1.1/title"),
            "http://purl.org/dc/elements/1.1/title"
        );
    }

    #[test]
    fn literals_are_typed_pairs_and_never_variables() {
        let mut n = namer();
        assert_eq!(
            n.term(&Node::string("Person")).to_string(),
            "(xsd.string Person)"
        );
        assert_eq!(
            n.term(&Node::typed("42", format!("{XSD}integer")))
                .to_string(),
            "(xsd.integer 42)"
        );
        assert_eq!(
            n.term(&Node::tagged("A person", "en-GB")).to_string(),
            "(@en-gb 'A person')"
        );
        let price = n.term(&Node::string("$5"));
        assert!(price.is_ground());
        assert_eq!(price.to_string(), "(xsd.string \\$5)");
        assert_eq!(lexical_name("\\x"), Term::name("\\\\x"));
        assert_eq!(n.term(&Node::Blank("x".into())).to_string(), "_.doc.b.x");
        assert_eq!(n.term(&Node::Fresh(3)).to_string(), "_.doc.g.3");
        assert_eq!(n.local("Human"), "doc.Human");
    }

    #[test]
    fn the_sink_drops_repetitions_and_records_prefixes() {
        let mut sink = Sink::new(&Options::named("doc"));
        let s = Node::iri("http://schema.org/Person");
        let o = Node::iri(format!("{RDFS}Class"));
        sink.triple(&s, &format!("{RDF}type"), &o, None);
        sink.triple(&s, &format!("{RDF}type"), &o, None);
        sink.triple(
            &s,
            &format!("{RDF}type"),
            &o,
            Some(&Node::iri("http://example.org/g")),
        );
        sink.note("left out");
        sink.note("left out");
        sink.count("statements without a value");
        sink.count("statements without a value");
        let imported = sink.finish();
        assert_eq!(imported.statements, 3);
        let written: Vec<String> = imported
            .links
            .iter()
            .map(|(c, d)| format!("{c} | {d}"))
            .collect();
        assert_eq!(
            written,
            [
                "doc | (schema.Person (rdf.type rdfs.Class))",
                "http://example.org/g | (schema.Person (rdf.type rdfs.Class))",
                "doc | rdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'",
                "doc | rdfs: namespace 'http://www.w3.org/2000/01/rdf-schema#'",
                "doc | schema: namespace 'https://schema.org/'",
            ]
        );
        assert_eq!(
            imported.notes,
            ["left out", "statements without a value: 2"]
        );
    }

    #[test]
    fn references_resolve_against_a_base() {
        let base = Some("http://a/b/c/d;p?q");
        for (reference, expected) in [
            ("g:h", "g:h"),
            ("g", "http://a/b/c/g"),
            ("./g", "http://a/b/c/g"),
            ("g/", "http://a/b/c/g/"),
            ("/g", "http://a/g"),
            ("//g", "http://g"),
            ("?y", "http://a/b/c/d;p?y"),
            ("g?y", "http://a/b/c/g?y"),
            ("#s", "http://a/b/c/d;p?q#s"),
            ("g#s", "http://a/b/c/g#s"),
            ("", "http://a/b/c/d;p?q"),
            (".", "http://a/b/c/"),
            ("..", "http://a/b/"),
            ("../g", "http://a/b/g"),
            ("../..", "http://a/"),
            ("../../g", "http://a/g"),
            ("../../../g", "http://a/g"),
            ("g/../h", "http://a/b/c/h"),
        ] {
            assert_eq!(resolve(base, reference), expected, "{reference}");
        }
        assert_eq!(resolve(None, "g"), "g");
        assert_eq!(resolve(Some("http://a"), "g"), "http://a/g");
        assert!(is_absolute("urn:isbn:1"));
        assert!(!is_absolute("a/b:c"));
        assert!(!is_absolute("#x"));
    }
}
