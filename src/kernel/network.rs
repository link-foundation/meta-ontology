//! Duplet storage and indexing: the first frozen kernel capability.
//!
//! Everything the kernel stores is a [`Duplet`] tagged with the context
//! (file or network name) it came from and its ordinal within that context,
//! so provenance is never lost.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;

use links_notation::{parse_lino_to_links, LiNo};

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
    pub context: String,
    /// Zero-based position of the statement within its context.
    pub ordinal: usize,
    /// Global insertion index inside the owning network (used by the
    /// semi-naive rule engine to look only at recent facts).
    pub serial: usize,
}

/// An indexed set of duplets with provenance.
#[derive(Clone, Debug, Default)]
pub struct Network {
    facts: Vec<Fact>,
    by_id: BTreeMap<Term, Vec<usize>>,
    by_source: BTreeMap<Term, Vec<usize>>,
    by_target: BTreeMap<Term, Vec<usize>>,
    by_head: BTreeMap<Term, Vec<usize>>,
    contexts: Vec<String>,
    next_ordinal: BTreeMap<String, usize>,
}

/// Left-nest a list of terms: `[a, b, c]` becomes `((a b) c)`, written `(a b c)`.
///
/// The head of a list is therefore always its leftmost leaf, and a list in
/// a non-head position is never confused with the list around it.
///
/// # Panics
///
/// Panics when `terms` is empty.
#[must_use]
pub fn nest(terms: Vec<Term>) -> Term {
    let mut it = terms.into_iter();
    let first = it.next().expect("nest requires at least one term");
    it.fold(first, Term::pair)
}

/// Convert a parsed Links Notation value into a term.
#[must_use]
pub fn term_of(node: &LiNo<String>) -> Term {
    match node {
        LiNo::Ref(r) => Term::Name(r.clone()),
        LiNo::Link { id: None, values } => match values.len() {
            0 => Term::name(""),
            1 => term_of(&values[0]),
            _ => nest(values.iter().map(term_of).collect()),
        },
        LiNo::Link {
            id: Some(id),
            values,
        } => Term::Link(Box::new(duplet_of(Term::Name(id.clone()), values))),
    }
}

/// Desugar an identified link with `values` into one duplet:
/// zero values make a point, one value is doubled, two values are the duplet
/// and more values are left-nested into links of links.
fn duplet_of(id: Term, values: &[LiNo<String>]) -> Duplet {
    match values.len() {
        0 => Duplet::new(id.clone(), id.clone(), id),
        1 => {
            let v = term_of(&values[0]);
            Duplet::new(id, v.clone(), v)
        }
        _ => {
            let source = term_of(&values[0]);
            let target = nest(values[1..].iter().map(term_of).collect());
            Duplet::new(id, source, target)
        }
    }
}

/// Desugar a top-level statement into a duplet.
fn statement_of(node: &LiNo<String>) -> Duplet {
    match node {
        LiNo::Ref(_) | LiNo::Link { id: None, .. } => term_of(node).to_duplet(),
        LiNo::Link {
            id: Some(id),
            values,
        } => duplet_of(Term::Name(id.clone()), values),
    }
}

/// Parse a Links Notation document. Blank lines are ignored (the upstream
/// parser rejects them between statements) and `\r\n` is normalised.
pub fn parse_document(context: &str, text: &str) -> Result<Vec<LiNo<String>>, KernelError> {
    let mut cleaned = String::new();
    for line in text.replace("\r\n", "\n").lines() {
        if !line.trim().is_empty() {
            cleaned.push_str(line);
            cleaned.push('\n');
        }
    }
    if cleaned.trim().is_empty() {
        return Ok(Vec::new());
    }
    parse_lino_to_links(&cleaned).map_err(|e| KernelError::Parse {
        context: context.to_owned(),
        message: e.to_string(),
    })
}

/// Parse a single term (`a`, `(a b)` or `(x: a b)`) from text.
pub fn parse_term(text: &str) -> Result<Term, KernelError> {
    let nodes = parse_document("term", text)?;
    match nodes.as_slice() {
        [node] => Ok(term_of(node)),
        _ => Err(KernelError::Invalid(format!(
            "expected exactly one term, found {} in `{}`",
            nodes.len(),
            text.trim()
        ))),
    }
}

/// Parse a single duplet (`x: a b`, `(x: a b)` or `(a b)`) from text.
pub fn parse_duplet(text: &str) -> Result<Duplet, KernelError> {
    let nodes = parse_document("duplet", text)?;
    match nodes.as_slice() {
        [node] => Ok(statement_of(node)),
        _ => Err(KernelError::Invalid(format!(
            "expected exactly one statement, found {} in `{}`",
            nodes.len(),
            text.trim()
        ))),
    }
}

/// Desugar a parsed document into duplets, in statement order.
#[must_use]
pub fn desugar(nodes: &[LiNo<String>]) -> Vec<Duplet> {
    nodes.iter().map(statement_of).collect()
}

impl Network {
    /// An empty network.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a duplet into `context`. Re-asserting the same duplet in the
    /// same context is idempotent; the same duplet in another context is a
    /// second fact (both provenances are kept).
    pub fn insert(&mut self, duplet: Duplet, context: &str) -> bool {
        let duplet = duplet.normalized();
        if self
            .with_id(&duplet.id)
            .any(|f| f.duplet == duplet && f.context == context)
        {
            return false;
        }
        let ordinal = self.next_ordinal.entry(context.to_owned()).or_insert(0);
        let fact = Fact {
            duplet,
            context: context.to_owned(),
            ordinal: *ordinal,
            serial: self.facts.len(),
        };
        *ordinal += 1;
        if !self.contexts.iter().any(|c| c == context) {
            self.contexts.push(context.to_owned());
        }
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
        self.facts.push(fact);
        true
    }

    /// Parse `text` and assert every statement into `context`.
    /// Returns the number of statements absorbed.
    pub fn absorb(&mut self, context: &str, text: &str) -> Result<usize, KernelError> {
        let nodes = parse_document(context, text)?;
        let duplets = desugar(&nodes);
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

    /// True when the exact duplet is asserted in any context.
    #[must_use]
    pub fn contains(&self, duplet: &Duplet) -> bool {
        self.with_id(&duplet.id).any(|f| &f.duplet == duplet)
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
        let mut out = Self::new();
        for f in &self.facts {
            if contexts.contains(&f.context.as_str()) {
                out.insert(f.duplet.clone(), &f.context);
            }
        }
        out
    }

    /// Rename every symbolic name with `f`, preserving contexts and order.
    #[must_use]
    pub fn map_names(&self, f: &dyn Fn(&str) -> String) -> Self {
        let mut out = Self::new();
        for fact in &self.facts {
            out.insert(fact.duplet.map_names(f), &fact.context);
        }
        out
    }

    /// Serialise in insertion order as low-parentheses Links Notation.
    #[must_use]
    pub fn to_lino(&self) -> String {
        let mut out = String::new();
        for f in &self.facts {
            let _ = writeln!(out, "{}", f.duplet);
        }
        out
    }

    /// Serialise sorted by duplet (deterministic regardless of input order),
    /// without duplicates.
    #[must_use]
    pub fn to_sorted_lino(&self) -> String {
        let set: BTreeSet<&Duplet> = self.facts.iter().map(|f| &f.duplet).collect();
        let mut out = String::new();
        for d in set {
            let _ = writeln!(out, "{d}");
        }
        out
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
    fn desugars_every_shape_into_duplets() {
        let net = Network::from_lino(
            "t",
            "type: type type\nx: a b c\n(a b)\nsolo\nu: v\nr: (($x: $c $x) ($c: $d $c)) ($x: $d $x)\n",
        )
        .unwrap();
        let lines: Vec<String> = net.facts().iter().map(|f| f.duplet.to_string()).collect();
        assert_eq!(
            lines,
            [
                "type: type type",
                "x: a (b c)",
                "(a b)",
                "solo: solo solo",
                "u: v v",
                "r: (($x: $c $x) ($c: $d $c)) ($x: $d $x)",
            ]
        );
        assert_eq!(net.len(), 6);
        assert!(net.facts().iter().all(|f| f.context == "t"));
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
        let net =
            Network::from_lino("t", "child: parent-a child\nchild: parent-b child\n").unwrap();
        let child = Term::name("child");
        assert_eq!(net.with_id(&child).count(), 2);
        assert_eq!(net.with_target(&child).count(), 2);
        assert_eq!(net.with_source(&Term::name("parent-a")).count(), 1);
        assert_eq!(net.names().len(), 3);
    }

    #[test]
    fn sorted_lino_is_order_independent() {
        let a = Network::from_lino("t", "b: b b\na: a a\n").unwrap();
        let b = Network::from_lino("t", "a: a a\nb: b b\n").unwrap();
        assert_eq!(a.to_sorted_lino(), b.to_sorted_lino());
        assert_ne!(a.to_lino(), b.to_lino());
    }

    #[test]
    fn parse_errors_name_the_context() {
        let err = Network::from_lino("broken", "(a: b c\n").unwrap_err();
        assert!(matches!(err, KernelError::Parse { ref context, .. } if context == "broken"));
    }
}
