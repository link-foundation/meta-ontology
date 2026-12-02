//! Duplet storage and indexing: the first frozen kernel capability.
//!
//! Everything the kernel stores is a [`Duplet`] tagged with the context
//! (file or network name) it came from and its ordinal within that context,
//! so provenance is never lost.
//!
//! How the text of a network is read into duplets and written back is the
//! business of [`super::notation`]; its items are re-exported here.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::Arc;

use super::foundation::Foundation;
pub use super::notation::{
    desugar, lint, nest, parse_document, parse_duplet, parse_duplet_in, parse_term, redefinitions,
    statements_of, term_of, write_definitions, Redefinition,
};
use super::term::{Duplet, Term};

/// Errors raised by the kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelError {
    /// A `.lino` document could not be parsed.
    Parse {
        /// Context (file or network name) that failed.
        context: String,
        /// Parser message.
        message: String,
    },
    /// A file or directory could not be read.
    Io {
        /// Path that failed.
        path: String,
        /// OS message.
        message: String,
    },
    /// A lexicon cannot render the network losslessly.
    Rewrite(String),
    /// A requested name, context or case does not exist.
    NotFound(String),
    /// A malformed request (for example a bad JSON command).
    Invalid(String),
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse { context, message } => write!(f, "cannot parse `{context}`: {message}"),
            Self::Io { path, message } => write!(f, "cannot read `{path}`: {message}"),
            Self::Rewrite(m) => write!(f, "rewrite is not lossless: {m}"),
            Self::NotFound(m) => write!(f, "not found: {m}"),
            Self::Invalid(m) => write!(f, "invalid request: {m}"),
        }
    }
}

impl std::error::Error for KernelError {}

/// A stored duplet together with its provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// The duplet itself.
    pub duplet: Duplet,
    /// Context (network, file or merge input) the duplet was asserted in.
    /// The facts of a context share its text.
    pub context: Arc<str>,
    /// Zero-based position of the statement within its context.
    pub ordinal: usize,
    /// Global insertion index inside the owning network (used by the
    /// semi-naive rule engine to look only at recent facts).
    pub serial: usize,
}

/// The hash a duplet is found by. It is the same in every run, and no
/// result depends on it: facts with one hash are told apart by comparing.
fn hash_of(duplet: &Duplet) -> u64 {
    let mut hasher = DefaultHasher::new();
    duplet.hash(&mut hasher);
    hasher.finish()
}

/// The first word of the property of a description: `p` in the anonymous
/// link `(x (p o))`. A named link, and an anonymous one whose target is a
/// single name, has none.
#[must_use]
pub fn property_of(duplet: &Duplet) -> Option<&Term> {
    (duplet.is_anonymous() && matches!(duplet.target, Term::Pair(..))).then(|| duplet.target.head())
}

/// An indexed set of duplets with provenance, read under a foundation.
#[derive(Clone, Debug)]
pub struct Network {
    facts: Vec<Fact>,
    by_id: BTreeMap<Term, Vec<usize>>,
    by_source: BTreeMap<Term, Vec<usize>>,
    by_target: BTreeMap<Term, Vec<usize>>,
    by_head: BTreeMap<Term, Vec<usize>>,
    /// The descriptions `(x (p o))`, found by the first word `p` of the
    /// property.
    by_property: BTreeMap<Term, Vec<usize>>,
    /// The facts of a duplet, found by its hash: the duplet itself is kept
    /// once, in its fact.
    by_duplet: BTreeMap<u64, Vec<usize>>,
    contexts: Vec<String>,
    next_ordinal: BTreeMap<Arc<str>, usize>,
    foundation: Arc<Foundation>,
}

impl Default for Network {
    fn default() -> Self {
        Self::with_foundation(Foundation::core())
    }
}

impl Network {
    /// An empty network read under the default foundation.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty network read under `foundation`.
    #[must_use]
    pub const fn with_foundation(foundation: Arc<Foundation>) -> Self {
        Self {
            facts: Vec::new(),
            by_id: BTreeMap::new(),
            by_source: BTreeMap::new(),
            by_target: BTreeMap::new(),
            by_head: BTreeMap::new(),
            by_property: BTreeMap::new(),
            by_duplet: BTreeMap::new(),
            contexts: Vec::new(),
            next_ordinal: BTreeMap::new(),
            foundation,
        }
    }

    /// The foundation the network is read and evaluated under.
    #[must_use]
    pub fn foundation(&self) -> &Foundation {
        &self.foundation
    }

    /// The shared handle of the active foundation.
    #[must_use]
    pub fn foundation_handle(&self) -> Arc<Foundation> {
        Arc::clone(&self.foundation)
    }

    /// Switch the foundation. Facts already stored are kept as they are:
    /// the foundation governs how *later* text is read and how the network
    /// is evaluated from now on.
    pub fn set_foundation(&mut self, foundation: Arc<Foundation>) {
        self.foundation = foundation;
    }

    /// Resolve the foundation `name` from the declarations stored in this
    /// network (plus the host seed) and switch to it.
    pub fn use_foundation(&mut self, name: &str) -> Result<(), KernelError> {
        let foundation = Foundation::resolve(name, self)?;
        self.foundation = Arc::new(foundation);
        Ok(())
    }

    /// Insert a duplet into `context`. Re-asserting the same duplet in the
    /// same context is idempotent; the same duplet in another context is a
    /// second fact (both provenances are kept).
    pub fn insert(&mut self, duplet: Duplet, context: &str) -> bool {
        let duplet = duplet.normalized();
        let hash = hash_of(&duplet);
        if self.by_duplet.get(&hash).is_some_and(|at| {
            at.iter().any(|&i| {
                let known = &self.facts[i];
                &*known.context == context && known.duplet == duplet
            })
        }) {
            return false;
        }
        let (context, ordinal) =
            if let Some((shared, next)) = self.next_ordinal.get_key_value(context) {
                (Arc::clone(shared), *next)
            } else {
                self.contexts.push(context.to_owned());
                (Arc::from(context), 0)
            };
        self.next_ordinal.insert(Arc::clone(&context), ordinal + 1);
        let fact = Fact {
            duplet,
            context,
            ordinal,
            serial: self.facts.len(),
        };
        let idx = self.facts.len();
        self.by_id
            .entry(fact.duplet.id.clone())
            .or_default()
            .push(idx);
        self.by_source
            .entry(fact.duplet.source.clone())
            .or_default()
            .push(idx);
        self.by_target
            .entry(fact.duplet.target.clone())
            .or_default()
            .push(idx);
        self.by_head
            .entry(fact.duplet.id.head().clone())
            .or_default()
            .push(idx);
        if let Some(property) = property_of(&fact.duplet) {
            self.by_property
                .entry(property.clone())
                .or_default()
                .push(idx);
        }
        self.by_duplet.entry(hash).or_default().push(idx);
        self.facts.push(fact);
        true
    }

    /// Parse `text` under the active foundation and assert every statement
    /// into `context`. Returns the number of duplets read.
    pub fn absorb(&mut self, context: &str, text: &str) -> Result<usize, KernelError> {
        let nodes = parse_document(context, text)?;
        let duplets = desugar(&nodes, &self.foundation).map_err(|e| match e {
            KernelError::Invalid(message) => KernelError::Parse {
                context: context.to_owned(),
                message,
            },
            other => other,
        })?;
        let count = duplets.len();
        for d in duplets {
            self.insert(d, context);
        }
        Ok(count)
    }

    /// Build a network from a single document.
    pub fn from_lino(context: &str, text: &str) -> Result<Self, KernelError> {
        let mut net = Self::new();
        net.absorb(context, text)?;
        Ok(net)
    }

    /// Build a network from a single document read under `foundation`.
    pub fn from_lino_in(
        context: &str,
        text: &str,
        foundation: Arc<Foundation>,
    ) -> Result<Self, KernelError> {
        let mut net = Self::with_foundation(foundation);
        net.absorb(context, text)?;
        Ok(net)
    }

    /// Load one `.lino` file; the context is the file stem unless given.
    pub fn load_file(&mut self, path: &Path, context: Option<&str>) -> Result<usize, KernelError> {
        let text = std::fs::read_to_string(path).map_err(|e| KernelError::Io {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.absorb(context.unwrap_or(&stem), &text)
    }

    /// Load every `.lino` file below `dir` (sorted, recursive). Each file
    /// becomes its own context named by its path relative to `dir`, with
    /// separators replaced by `.` and the extension removed.
    pub fn load_dir(&mut self, dir: &Path) -> Result<usize, KernelError> {
        let mut files = Vec::new();
        collect_lino_files(dir, &mut files)?;
        files.sort();
        let mut total = 0;
        for file in files {
            let rel = file.strip_prefix(dir).unwrap_or(&file).with_extension("");
            let context = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(".");
            total += self.load_file(&file, Some(&context))?;
        }
        Ok(total)
    }

    /// All facts in insertion order.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    /// Number of facts.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.facts.len()
    }

    /// True when the network holds no facts.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    /// Contexts in first-seen order.
    #[must_use]
    pub fn contexts(&self) -> &[String] {
        &self.contexts
    }

    fn lookup<'a>(
        &'a self,
        index: &'a BTreeMap<Term, Vec<usize>>,
        key: &Term,
    ) -> impl Iterator<Item = &'a Fact> + 'a {
        index
            .get(key)
            .into_iter()
            .flatten()
            .map(move |&i| &self.facts[i])
    }

    /// Facts whose id is `id`.
    pub fn with_id<'a>(&'a self, id: &'a Term) -> impl Iterator<Item = &'a Fact> + 'a {
        self.lookup(&self.by_id, id)
    }

    /// Facts whose source is `source`.
    pub fn with_source<'a>(&'a self, source: &'a Term) -> impl Iterator<Item = &'a Fact> + 'a {
        self.lookup(&self.by_source, source)
    }

    /// Facts whose target is `target`.
    pub fn with_target<'a>(&'a self, target: &'a Term) -> impl Iterator<Item = &'a Fact> + 'a {
        self.lookup(&self.by_target, target)
    }

    /// Facts whose id starts with `head` (its leftmost leaf): all anonymous
    /// lists `(head ...)`, plus the named facts of `head` itself.
    pub fn with_head<'a>(&'a self, head: &'a Term) -> impl Iterator<Item = &'a Fact> + 'a {
        self.lookup(&self.by_head, head)
    }

    /// The descriptions whose property starts with `property`: the
    /// anonymous links `(x (property ...))`, whatever they describe.
    pub fn with_property<'a>(&'a self, property: &'a Term) -> impl Iterator<Item = &'a Fact> + 'a {
        self.lookup(&self.by_property, property)
    }

    /// True when the exact duplet is asserted in any context.
    #[must_use]
    pub fn contains(&self, duplet: &Duplet) -> bool {
        self.occurrences(duplet).next().is_some()
    }

    /// The facts asserting exactly `duplet` (one per context).
    pub fn occurrences<'a>(&'a self, duplet: &'a Duplet) -> impl Iterator<Item = &'a Fact> + 'a {
        self.by_duplet
            .get(&hash_of(duplet))
            .into_iter()
            .flatten()
            .map(move |&i| &self.facts[i])
            .filter(move |fact| fact.duplet == *duplet)
    }

    /// Every term used as an id (the defined names of the network).
    pub fn ids(&self) -> impl Iterator<Item = &Term> {
        self.by_id.keys()
    }

    /// Every distinct term occurring in any position, including nested ones.
    #[must_use]
    pub fn terms(&self) -> BTreeSet<Term> {
        fn visit(t: &Term, out: &mut BTreeSet<Term>) {
            if out.insert(t.clone()) {
                match t {
                    Term::Name(_) => {}
                    Term::Pair(a, b) => {
                        visit(a, out);
                        visit(b, out);
                    }
                    Term::Link(d) => {
                        visit(&d.id, out);
                        visit(&d.source, out);
                        visit(&d.target, out);
                    }
                }
            }
        }
        let mut out = BTreeSet::new();
        for f in &self.facts {
            visit(&f.duplet.id, &mut out);
            visit(&f.duplet.source, &mut out);
            visit(&f.duplet.target, &mut out);
        }
        out
    }

    /// Every distinct symbolic name occurring anywhere.
    #[must_use]
    pub fn names(&self) -> BTreeSet<String> {
        let mut raw = Vec::new();
        for f in &self.facts {
            f.duplet.collect_names(&mut raw);
        }
        raw.into_iter().map(str::to_owned).collect()
    }

    /// Facts whose context is one of `contexts` (context-relative view).
    #[must_use]
    pub fn restrict(&self, contexts: &[&str]) -> Self {
        let mut out = Self::with_foundation(self.foundation_handle());
        for f in &self.facts {
            if contexts.contains(&&*f.context) {
                out.insert(f.duplet.clone(), &f.context);
            }
        }
        out
    }

    /// Rename every symbolic name with `f`, preserving contexts and order.
    /// The vocabulary of the foundation is renamed with it, so rules,
    /// negations and policies keep working in the renamed network.
    #[must_use]
    pub fn map_names(&self, f: &dyn Fn(&str) -> String) -> Self {
        let renamed = self.foundation.map_names(f);
        let foundation = if renamed.same_words(&self.foundation) {
            self.foundation_handle()
        } else {
            Arc::new(renamed)
        };
        let mut out = Self::with_foundation(foundation);
        for fact in &self.facts {
            out.insert(fact.duplet.map_names(f), &fact.context);
        }
        out
    }

    /// Serialise as low-parentheses Links Notation with one definition per
    /// name, names in order of first appearance. A duplet asserted in
    /// several contexts is written once. Reading the text back under the
    /// same foundation yields the same duplets.
    #[must_use]
    pub fn to_lino(&self) -> String {
        let mut seen: BTreeSet<&Duplet> = BTreeSet::new();
        let ordered: Vec<&Duplet> = self
            .facts
            .iter()
            .map(|f| &f.duplet)
            .filter(|d| seen.insert(d))
            .collect();
        write_definitions(self.foundation(), &ordered)
    }

    /// Serialise sorted by duplet (deterministic regardless of input order),
    /// without duplicates, with one definition per name.
    #[must_use]
    pub fn to_sorted_lino(&self) -> String {
        let set: BTreeSet<&Duplet> = self.facts.iter().map(|f| &f.duplet).collect();
        let ordered: Vec<&Duplet> = set.into_iter().collect();
        write_definitions(self.foundation(), &ordered)
    }

    /// The distinct duplets, sorted.
    #[must_use]
    pub fn duplets(&self) -> BTreeSet<Duplet> {
        self.facts.iter().map(|f| f.duplet.clone()).collect()
    }
}

fn collect_lino_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), KernelError> {
    let entries = std::fs::read_dir(dir).map_err(|e| KernelError::Io {
        path: dir.display().to_string(),
        message: e.to_string(),
    })?;
    for entry in entries {
        let entry = entry.map_err(|e| KernelError::Io {
            path: dir.display().to_string(),
            message: e.to_string(),
        })?;
        let path = entry.path();
        if path.is_dir() {
            collect_lino_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "lino") {
            out.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_name_reads_back_from_what_is_written() {
        let names = [
            "plain",
            "has space",
            "12:30",
            "http://www.w3.org/2000/01/rdf-schema#Class",
            "#release",
            "it's",
            "say \"hi\"",
            "both ' and \"",
            "(parenthesised)",
            "two\nlines",
            "tab\there",
            "",
            "ünïcödé — 日本語",
            "back\\slash",
            "`tick`",
        ];
        for name in names {
            let d = Duplet::new(
                Term::name("id"),
                Term::name(name),
                Term::pair(Term::name("type"), Term::name(name)),
            );
            let net = Network::from_lino("t", &format!("{d}\n")).unwrap();
            assert!(net.contains(&d), "{name:?} written as {d}");
            let again = Network::from_lino("t", &net.to_lino()).unwrap();
            assert!(
                again.contains(&d),
                "{name:?} serialised as {}",
                net.to_lino()
            );
        }
    }

    #[test]
    fn desugars_every_shape_into_duplets() {
        let net = Network::from_lino(
            "t",
            "type: type type\nx: a b c\n(a b)\nsolo\nu: v\nr: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\nu\n  p o\n",
        )
        .unwrap();
        let lines: Vec<String> = net.facts().iter().map(|f| f.duplet.to_string()).collect();
        assert_eq!(
            lines,
            [
                "type: type type",
                "x: a (b c)",
                "(a b)",
                // A name alone only refers; it is not a link.
                "u: v v",
                "r: rule (and ($x: $c $x) ($c: $d $c) ($x: $d $x))",
                "(u (p o))",
            ]
        );
        assert_eq!(net.len(), 6);
        assert!(net.facts().iter().all(|f| &*f.context == "t"));
    }

    #[test]
    fn blank_lines_and_crlf_are_tolerated() {
        let net = Network::from_lino("t", "a: b c\r\n\r\nd: e f\n\n").unwrap();
        assert_eq!(net.len(), 2);
    }

    #[test]
    fn duplicates_are_idempotent_per_context() {
        let mut net = Network::new();
        assert!(net.insert(Duplet::point("a"), "x"));
        assert!(!net.insert(Duplet::point("a"), "x"));
        assert!(net.insert(Duplet::point("a"), "y"));
        assert_eq!(net.len(), 2);
        assert_eq!(net.contexts(), ["x", "y"]);
        assert_eq!(net.restrict(&["y"]).len(), 1);
    }

    #[test]
    fn indexes_answer_by_position() {
        let net = Network::from_lino(
            "t",
            "child: parent-a child\n  parent-b child\n  label a child\n",
        )
        .unwrap();
        let child = Term::name("child");
        assert_eq!(net.with_id(&child).count(), 1);
        assert_eq!(net.with_target(&child).count(), 1);
        assert_eq!(net.with_source(&Term::name("parent-a")).count(), 1);
        // The descriptions of a link are found from it and by property.
        assert_eq!(net.with_source(&child).count(), 2);
        assert_eq!(net.with_property(&Term::name("parent-b")).count(), 1);
        assert_eq!(net.with_property(&Term::name("label")).count(), 1);
        assert_eq!(net.names().len(), 5);
    }

    #[test]
    fn sorted_lino_is_order_independent() {
        let a = Network::from_lino("t", "b: b b\na: a a\n").unwrap();
        let b = Network::from_lino("t", "a: a a\nb: b b\n").unwrap();
        assert_eq!(a.to_sorted_lino(), b.to_sorted_lino());
        assert_ne!(a.to_lino(), b.to_lino());
    }
}
