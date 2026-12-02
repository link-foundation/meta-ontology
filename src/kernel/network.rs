//! Duplet storage and indexing: the first frozen kernel capability.
//!
//! Everything the kernel stores is a [`Duplet`] tagged with the context
//! (file or network name) it came from and its ordinal within that context,
//! so provenance is never lost.
//!
//! # One definition per name
//!
//! A name is the set of duplets carrying it, so one name may hold several
//! statements (this is how multiple inheritance works). In source text they
//! are written as **one** definition whose members are listed under the
//! conjunction keyword of the active foundation (`and` by default):
//!
//! ```lino
//! owl.DataRange:
//!   and
//!     rdfs.Class owl.DataRange
//!     rdfs.subClassOf rdfs.Datatype
//! ```
//!
//! which reads exactly like the duplet spelling
//! `owl.DataRange: and ((rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype))`
//! and the infix spelling
//! `owl.DataRange: (rdfs.Class owl.DataRange) and (rdfs.subClassOf rdfs.Datatype)`.
//! Holding several statements *is* their conjunction, so `and` leaves no
//! trace in the stored links: every spelling stores the same duplets and
//! hashes the same. The disjunction keyword (`or`) cannot be eliminated that
//! way; alternatives are stored as one link `(x: or (first (or (second ...))))`
//! that rules written as data can take apart.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;
use std::sync::Arc;

use links_notation::{parse_lino_to_links, LiNo};

use super::foundation::{role, Foundation};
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

/// An indexed set of duplets with provenance, read under a foundation.
#[derive(Clone, Debug)]
pub struct Network {
    facts: Vec<Fact>,
    by_id: BTreeMap<Term, Vec<usize>>,
    by_source: BTreeMap<Term, Vec<usize>>,
    by_target: BTreeMap<Term, Vec<usize>>,
    by_head: BTreeMap<Term, Vec<usize>>,
    by_duplet: BTreeMap<Duplet, Vec<usize>>,
    contexts: Vec<String>,
    next_ordinal: BTreeMap<String, usize>,
    foundation: Arc<Foundation>,
}

impl Default for Network {
    fn default() -> Self {
        Self::with_foundation(Foundation::core())
    }
}

/// Two definitions of one name among sibling statements: the spelling the
/// repository forbids in source files (see [`redefinitions`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redefinition {
    /// The statement the definitions are nested under (empty at top level).
    pub parent: String,
    /// The name defined more than once.
    pub id: String,
    /// How many sibling definitions carry the name.
    pub count: usize,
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

/// Which keyword groups the members of a definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Junction {
    /// Every member holds.
    And,
    /// At least one member holds.
    Or,
}

type Members<'a> = Vec<&'a LiNo<String>>;

fn is_ref(node: &LiNo<String>, word: &str) -> bool {
    matches!(node, LiNo::Ref(r) if r == word)
}

const fn is_compound(node: &LiNo<String>) -> bool {
    matches!(node, LiNo::Link { .. })
}

/// Decide whether the operands that follow a keyword are members.
///
/// Members are links: a keyword followed by plain names only is an ordinary
/// term (`premise.conjunction: (and $p $q)`), a keyword followed by links
/// only lists members, and a mixture is an explicit error. A single operand
/// that is itself a list of links is the duplet spelling
/// `x: and ((a b) (c d))`. In a block (`block`), a single link under the
/// keyword is a conjunction of one, which is never what was meant; in the
/// duplet spelling `x: and (a b)` the same words are an ordinary link whose
/// source happens to be the keyword.
fn members_of<'a>(
    id: &Term,
    word: &str,
    operands: Members<'a>,
    block: bool,
) -> Result<Option<Members<'a>>, KernelError> {
    if let [only] = operands.as_slice() {
        return match only {
            LiNo::Ref(_) => Ok(None),
            LiNo::Link { id: None, values } if !block && !values.iter().any(is_compound) => {
                Ok(None)
            }
            LiNo::Link { id: None, values }
                if values.len() >= 2 && values.iter().all(is_compound) =>
            {
                Ok(Some(values.iter().collect()))
            }
            LiNo::Link { .. } => Err(KernelError::Invalid(format!(
                "`{id}` lists a single member under `{word}`; `{word}` joins at least two \
                 links (write `{id}: a b` for one statement, or `({word})` to use the word \
                 as a plain name)"
            ))),
        };
    }
    let compound = operands.iter().filter(|o| is_compound(o)).count();
    if compound == 0 {
        Ok(None)
    } else if compound == operands.len() {
        Ok(Some(operands))
    } else {
        Err(KernelError::Invalid(format!(
            "`{id}` mixes plain names and links under `{word}`; every member of `{word}` is \
             a link such as `(a b)` (write `({word})` to use the word as a plain name)"
        )))
    }
}

/// Recognise the keyword spellings of a definition body:
///
/// * the block `x:` / `  and` / `    a b` / `    c d` (also `x: (and (a b) (c d))`);
/// * the prefix and duplet forms `x: and (a b) (c d)`, `x: and ((a b) (c d))`;
/// * the infix form `x: (a b) and (c d)`.
fn group_of<'a>(
    id: &Term,
    values: &'a [LiNo<String>],
    f: &Foundation,
) -> Result<Option<(Junction, Members<'a>)>, KernelError> {
    let and = f.word(role::CONJUNCTION);
    let or = f.word(role::DISJUNCTION);
    let infix = values.len() >= 3 && values.len() % 2 == 1;
    for (junction, word) in [(Junction::And, and), (Junction::Or, or)] {
        if let [LiNo::Link {
            id: None,
            values: inner,
        }] = values
        {
            if inner.len() >= 2 && is_ref(&inner[0], word) {
                if let Some(m) = members_of(id, word, inner[1..].iter().collect(), true)? {
                    return Ok(Some((junction, m)));
                }
            }
        }
        if values.len() >= 2 && is_ref(&values[0], word) {
            if let Some(m) = members_of(id, word, values[1..].iter().collect(), false)? {
                return Ok(Some((junction, m)));
            }
        }
        if infix && values.iter().skip(1).step_by(2).all(|v| is_ref(v, word)) {
            if let Some(m) = members_of(id, word, values.iter().step_by(2).collect(), false)? {
                return Ok(Some((junction, m)));
            }
        }
    }
    if infix
        && values
            .iter()
            .skip(1)
            .step_by(2)
            .all(|v| is_ref(v, and) || is_ref(v, or))
        && values.iter().step_by(2).all(is_compound)
    {
        return Err(KernelError::Invalid(format!(
            "`{id}` mixes `{and}` and `{or}` in one list; group one of them in parentheses"
        )));
    }
    Ok(None)
}

/// Collect the alternatives of a disjunction, flattening nested ones
/// (`or` is associative).
fn alternatives(
    id: &Term,
    node: &LiNo<String>,
    f: &Foundation,
    out: &mut Vec<Term>,
) -> Result<(), KernelError> {
    if let LiNo::Link { id: None, values } = node {
        if let Some((Junction::Or, members)) = group_of(id, values, f)? {
            for m in members {
                alternatives(id, m, f, out)?;
            }
            return Ok(());
        }
    }
    out.push(term_of(node));
    Ok(())
}

/// Right-nest alternatives into binary choices:
/// `[a, b, c]` becomes `(a (or (b c)))`, so that every disjunction link has
/// the shape `(x: or (first rest))` whatever its arity.
fn choice(mut alts: Vec<Term>, or: &Term) -> Term {
    let mut acc = alts.pop().expect("a disjunction has alternatives");
    let mut innermost = true;
    while let Some(prev) = alts.pop() {
        acc = if innermost {
            Term::pair(prev, acc)
        } else {
            Term::pair(prev, Term::pair(or.clone(), acc))
        };
        innermost = false;
    }
    acc
}

/// Desugar the body of the definition of `id` into its duplets.
fn expand(
    id: &Term,
    values: &[LiNo<String>],
    f: &Foundation,
    out: &mut Vec<Duplet>,
) -> Result<(), KernelError> {
    match group_of(id, values, f)? {
        None => out.push(duplet_of(id.clone(), values)),
        Some((Junction::And, members)) => {
            for member in members {
                if let LiNo::Link { id: None, values } = member {
                    expand(id, values, f, out)?;
                } else {
                    let term = term_of(member);
                    out.push(Duplet::new(id.clone(), term.clone(), term));
                }
            }
        }
        Some((Junction::Or, members)) => {
            let mut alts = Vec::new();
            for member in members {
                alternatives(id, member, f, &mut alts)?;
            }
            let or = f.term(role::DISJUNCTION);
            let target = choice(alts, &or);
            out.push(Duplet::new(id.clone(), or, target));
        }
    }
    Ok(())
}

/// Desugar one parsed statement into its duplets under foundation `f`.
///
/// A definition (`x: ...`) may list several members under the conjunction
/// or disjunction keyword of `f`; everything else, including every link
/// that is only *mentioned* inside another one, is read literally.
pub fn statements_of(node: &LiNo<String>, f: &Foundation) -> Result<Vec<Duplet>, KernelError> {
    let mut out = Vec::new();
    match node {
        LiNo::Ref(_) | LiNo::Link { id: None, .. } => out.push(term_of(node).to_duplet()),
        LiNo::Link {
            id: Some(id),
            values,
        } => expand(&Term::Name(id.clone()), values, f, &mut out)?,
    }
    Ok(out)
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

/// Parse a single duplet (`x: a b`, `(x: a b)` or `(a b)`) from text,
/// under the default foundation.
pub fn parse_duplet(text: &str) -> Result<Duplet, KernelError> {
    parse_duplet_in(text, &Foundation::core())
}

/// Parse a single duplet from text under foundation `f`.
pub fn parse_duplet_in(text: &str, f: &Foundation) -> Result<Duplet, KernelError> {
    let nodes = parse_document("duplet", text)?;
    let mut duplets = desugar(&nodes, f)?;
    if duplets.len() == 1 {
        Ok(duplets.remove(0))
    } else {
        Err(KernelError::Invalid(format!(
            "expected exactly one statement, found {} in `{}`",
            duplets.len(),
            text.trim()
        )))
    }
}

/// Desugar a parsed document into duplets, in statement order.
pub fn desugar(nodes: &[LiNo<String>], f: &Foundation) -> Result<Vec<Duplet>, KernelError> {
    let mut out = Vec::new();
    for node in nodes {
        out.extend(statements_of(node, f)?);
    }
    Ok(out)
}

/// Find names defined more than once among sibling statements.
///
/// Repeating `x: ...` on a following line reads as a mistake, so source
/// files state every name once and list its members under `and`. Siblings
/// are the top-level statements, and the statements nested under one parent
/// (an indented child is parsed as the pair `(parent child)`). Definitions
/// of one name in different documents or blocks are *not* redefinitions:
/// that is how independently written contexts add to a shared name.
#[must_use]
pub fn redefinitions(nodes: &[LiNo<String>]) -> Vec<Redefinition> {
    let mut order: Vec<(String, String)> = Vec::new();
    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for node in nodes {
        let key = match node {
            LiNo::Link { id: Some(id), .. } => (String::new(), id.clone()),
            LiNo::Link { id: None, values } => match values.as_slice() {
                [parent, LiNo::Link { id: Some(id), .. }] => {
                    (term_of(parent).to_string(), id.clone())
                }
                _ => continue,
            },
            LiNo::Ref(_) => continue,
        };
        let count = counts.entry(key.clone()).or_insert(0);
        if *count == 0 {
            order.push(key);
        }
        *count += 1;
    }
    order
        .into_iter()
        .filter_map(|key| {
            let count = counts[&key];
            (count > 1).then_some(Redefinition {
                parent: key.0,
                id: key.1,
                count,
            })
        })
        .collect()
}

/// [`redefinitions`] of a document given as text.
pub fn lint(context: &str, text: &str) -> Result<Vec<Redefinition>, KernelError> {
    Ok(redefinitions(&parse_document(context, text)?))
}

/// True when the duplet mentions a notation keyword of `f`, in which case
/// its text must be checked against the reader before it is trusted.
fn mentions_keyword(d: &Duplet, f: &Foundation) -> bool {
    let and = f.word(role::CONJUNCTION);
    let or = f.word(role::DISJUNCTION);
    let mut names = Vec::new();
    d.collect_names(&mut names);
    names.iter().any(|n| *n == and || *n == or)
}

/// The body of a definition as text, and whether it is a single value
/// (a doubled compound written once, `x: (a b)` for `x: (a b) (a b)`).
///
/// The shortest spelling is preferred. A duplet that mentions a notation
/// keyword is checked against the reader and falls back to the plain
/// two-value spelling and finally to the escaped keyword `(and)`, which is
/// always read as a plain name.
fn body_of(d: &Duplet, f: &Foundation) -> (String, bool) {
    let mut candidates: Vec<(String, bool)> = Vec::new();
    if d.source == d.target && !matches!(d.source, Term::Name(_)) {
        candidates.push((d.source.to_string(), true));
    }
    candidates.push((format!("{} {}", d.source, d.target), false));
    if !mentions_keyword(d, f) {
        return candidates.swap_remove(0);
    }
    let escaped = (format!("({}) {}", d.source, d.target), false);
    candidates.push(escaped.clone());
    for candidate in candidates {
        let text = format!("{}: {}\n", d.id, candidate.0);
        let read = parse_document("check", &text).and_then(|nodes| desugar(&nodes, f));
        if read.is_ok_and(|read| read.as_slice() == std::slice::from_ref(d)) {
            return candidate;
        }
    }
    escaped
}

/// The alternatives of a disjunction link as the lines of its block, when
/// the block reads back as exactly that link.
fn alternatives_of(d: &Duplet, f: &Foundation) -> Option<Vec<String>> {
    let or = f.term(role::DISJUNCTION);
    if d.source != or || d.is_anonymous() {
        return None;
    }
    let mut lines = Vec::new();
    let mut line = |t: &Term| {
        let text = t.to_string();
        lines.push(match t {
            Term::Pair(..) => text[1..text.len() - 1].to_owned(),
            _ => text,
        });
    };
    let mut rest = &d.target;
    loop {
        let Term::Pair(first, tail) = rest else {
            return None;
        };
        line(first);
        match tail.as_ref() {
            Term::Pair(head, more) if **head == or => rest = more,
            last => {
                line(last);
                break;
            }
        }
    }
    let mut text = format!("{}:\n  {or}\n", d.id);
    for l in &lines {
        let _ = writeln!(text, "    {l}");
    }
    let read = parse_document("check", &text).and_then(|nodes| desugar(&nodes, f));
    read.is_ok_and(|read| read.as_slice() == std::slice::from_ref(d))
        .then_some(lines)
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
        if self
            .by_duplet
            .get(&duplet)
            .is_some_and(|at| at.iter().any(|&i| self.facts[i].context == context))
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
        self.by_duplet
            .entry(fact.duplet.clone())
            .or_default()
            .push(idx);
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

    /// True when the exact duplet is asserted in any context.
    #[must_use]
    pub fn contains(&self, duplet: &Duplet) -> bool {
        self.by_duplet.contains_key(duplet)
    }

    /// The facts asserting exactly `duplet` (one per context).
    pub fn occurrences<'a>(&'a self, duplet: &Duplet) -> impl Iterator<Item = &'a Fact> + 'a {
        self.by_duplet
            .get(duplet)
            .into_iter()
            .flatten()
            .map(move |&i| &self.facts[i])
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
            if contexts.contains(&f.context.as_str()) {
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

    /// Write distinct duplets, one definition per name: a name with one
    /// statement is a line `x: a b`, a name with several is one block
    /// listing them under the conjunction keyword. Anonymous links are
    /// written where they stand.
    fn write_definitions(&self, duplets: &[&Duplet]) -> String {
        let f = self.foundation();
        let mut groups: Vec<Vec<&Duplet>> = Vec::new();
        let mut index: BTreeMap<&Term, usize> = BTreeMap::new();
        for &d in duplets {
            if d.is_anonymous() {
                groups.push(vec![d]);
            } else if let Some(&at) = index.get(&d.id) {
                groups[at].push(d);
            } else {
                index.insert(&d.id, groups.len());
                groups.push(vec![d]);
            }
        }
        let mut out = String::new();
        for group in groups {
            match group.as_slice() {
                [d] if d.is_anonymous() => {
                    let _ = writeln!(out, "{d}");
                }
                [d] => {
                    if let Some(lines) = alternatives_of(d, f) {
                        let _ = writeln!(out, "{}:", d.id);
                        let _ = writeln!(out, "  {}", f.term(role::DISJUNCTION));
                        for line in lines {
                            let _ = writeln!(out, "    {line}");
                        }
                    } else {
                        let _ = writeln!(out, "{}: {}", d.id, body_of(d, f).0);
                    }
                }
                members => {
                    let _ = writeln!(out, "{}:", members[0].id);
                    let _ = writeln!(out, "  {}", f.term(role::CONJUNCTION));
                    for d in members {
                        if let Some(lines) = alternatives_of(d, f) {
                            let _ = writeln!(out, "    {}", f.term(role::DISJUNCTION));
                            for line in lines {
                                let _ = writeln!(out, "      {line}");
                            }
                            continue;
                        }
                        let (body, single) = body_of(d, f);
                        if single && !matches!(d.source, Term::Link(_)) {
                            let _ = writeln!(out, "    ({body})");
                        } else {
                            let _ = writeln!(out, "    {body}");
                        }
                    }
                }
            }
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
        self.write_definitions(&ordered)
    }

    /// Serialise sorted by duplet (deterministic regardless of input order),
    /// without duplicates, with one definition per name.
    #[must_use]
    pub fn to_sorted_lino(&self) -> String {
        let set: BTreeSet<&Duplet> = self.facts.iter().map(|f| &f.duplet).collect();
        let ordered: Vec<&Duplet> = set.into_iter().collect();
        self.write_definitions(&ordered)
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

    fn read(text: &str) -> Vec<String> {
        Network::from_lino("t", text)
            .unwrap()
            .facts()
            .iter()
            .map(|f| f.duplet.to_string())
            .collect()
    }

    fn rejected(text: &str) -> String {
        Network::from_lino("t", text).unwrap_err().to_string()
    }

    /// Every spelling of "one name, several statements" reads as the same
    /// duplets as the repeated-id form the kernel started with.
    #[test]
    fn every_spelling_of_a_conjunction_reads_alike() {
        let legacy = read("owl.DataRange: rdfs.Class owl.DataRange\nowl.DataRange: rdfs.subClassOf rdfs.Datatype\n");
        assert_eq!(
            legacy,
            [
                "owl.DataRange: rdfs.Class owl.DataRange",
                "owl.DataRange: rdfs.subClassOf rdfs.Datatype"
            ]
        );
        for spelling in [
            // The default: indented, no parentheses at all.
            "owl.DataRange:\n  and\n    rdfs.Class owl.DataRange\n    rdfs.subClassOf rdfs.Datatype\n",
            // Duplet notation.
            "owl.DataRange: and ((rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype))\n",
            // Prefix notation.
            "owl.DataRange: and (rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype)\n",
            // Triplet (infix) notation.
            "owl.DataRange: (rdfs.Class owl.DataRange) and (rdfs.subClassOf rdfs.Datatype)\n",
            // The block written on one line.
            "owl.DataRange: (and (rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype))\n",
            // A trailing space after the colon changes nothing.
            "owl.DataRange: \n  and\n    rdfs.Class owl.DataRange\n    rdfs.subClassOf rdfs.Datatype\n",
        ] {
            assert_eq!(read(spelling), legacy, "{spelling}");
        }
        let three = read("x: (a x) and (b c) and (d e)\n");
        assert_eq!(three, ["x: a x", "x: b c", "x: d e"]);
        assert_eq!(read("x:\n  and\n    a x\n    b c\n    d e\n"), three);
    }

    #[test]
    fn members_keep_their_own_shape() {
        assert_eq!(
            read("r:\n  and\n    rule r\n    (($x: $c $x) ($c: $d $c)) ($x: $d $x)\n    a b c\n    ((not $p))\n    (y: a b)\n"),
            [
                "r: rule r",
                "r: (($x: $c $x) ($c: $d $c)) ($x: $d $x)",
                "r: a (b c)",
                "r: (not $p) (not $p)",
                "r: (y: a b) (y: a b)",
            ]
        );
        // Conjunctions nest and flatten: `and` is associative.
        assert_eq!(
            read("x:\n  and\n    a x\n    and\n      b x\n      c x\n"),
            ["x: a x", "x: b x", "x: c x"]
        );
    }

    #[test]
    fn a_disjunction_stays_one_link() {
        let two = read("x:\n  or\n    a x\n    b x\n");
        // Lists nest to the left, so `((a x) (b x))` prints as `(a x (b x))`.
        assert_eq!(two, ["x: or (a x (b x))"]);
        assert_eq!(read("x: (a x) or (b x)\n"), two);
        assert_eq!(read("x: or (a x) (b x)\n"), two);
        assert_eq!(read("x: or ((a x) (b x))\n"), two);
        // More alternatives nest to the right, whatever the grouping.
        let three = read("x:\n  or\n    a x\n    b x\n    c x\n");
        assert_eq!(three, ["x: or (a x (or (b x (c x))))"]);
        assert_eq!(read("x: (a x) or (b x) or (c x)\n"), three);
        assert_eq!(
            read("x:\n  or\n    a x\n    or\n      b x\n      c x\n"),
            three
        );
        // A conjunction may hold a disjunction.
        assert_eq!(
            read("x:\n  and\n    type x\n    or\n      a x\n      b x\n"),
            ["x: type x", "x: or (a x (b x))"]
        );
    }

    #[test]
    fn keywords_are_plain_names_everywhere_else() {
        // Plain names after the keyword: an ordinary term.
        assert_eq!(read("c: and $p $q\n"), ["c: and ($p $q)"]);
        assert_eq!(read("c: (and $p $q)\n"), ["c: (and $p $q) (and $p $q)"]);
        assert_eq!(
            read("and: and and\nor: type or\n"),
            ["and: and and", "or: type or"]
        );
        // The escape: a parenthesised keyword is always a plain name.
        assert_eq!(read("c: (and) ((a b) (c d))\n"), ["c: and (a b (c d))"]);
        // The duplet spelling with one plain link is an ordinary link too.
        assert_eq!(read("c: and (a b)\n"), ["c: and (a b)"]);
        // Inside an anonymous link nothing is expanded.
        assert_eq!(read("(and (a b) (c d))\n"), ["((and (a b)) (c d))"]);
        assert_eq!(
            read("r: ((and (a b) (c d)) e)\n"),
            ["r: (and (a b) (c d) e) (and (a b) (c d) e)"]
        );
    }

    #[test]
    fn malformed_groups_are_explicit_errors() {
        assert!(rejected("x: (a x) and b\n").contains("mixes plain names and links under `and`"));
        assert!(rejected("x:\n  and\n    a x\n").contains("lists a single member under `and`"));
        assert!(rejected("x: (a x) and (b x) or (c x)\n").contains("mixes `and` and `or`"));
        assert!(rejected("x:\n  or\n    a x\n    b\n").contains("under `or`"));
    }

    #[test]
    fn the_nested_parent_spelling_is_an_anonymous_link() {
        // The maintainer's alternative: an additional parent indented under
        // the definition. It parses to the definition plus the anonymous
        // link `((x: a x) (b x))`; the `typing.nested-parent` rule gives it
        // its meaning as data.
        assert_eq!(read("x: a x\n  b x\n"), ["x: a x", "((x: a x) (b x))"]);
        // Written flat it is a separate anonymous link: `b` typed by `x`
        // reading left to right, with no tie to the definition.
        assert_eq!(read("x: a x\nb x\n"), ["x: a x", "(b x)"]);
    }

    #[test]
    fn the_foundation_names_the_keywords() {
        let registry = Network::from_lino(
            "f",
            "ru:\n  and\n    foundation ru\n    conjunction и\n    disjunction или\n",
        )
        .unwrap();
        let ru = Arc::new(Foundation::resolve("ru", &registry).unwrap());
        let net = Network::from_lino_in(
            "t",
            "x:\n  и\n    a x\n    b x\ny:\n  или\n    a y\n    b y\nz: (a z) and (b z)\n",
            Arc::clone(&ru),
        )
        .unwrap();
        let lines: Vec<String> = net.facts().iter().map(|f| f.duplet.to_string()).collect();
        assert_eq!(
            lines,
            [
                "x: a x",
                "x: b x",
                "y: или (a y (b y))",
                // `and` is not a keyword of this foundation.
                "z: (a z) (and (b z))"
            ]
        );
        assert_eq!(
            net.to_lino(),
            "x:\n  и\n    a x\n    b x\ny:\n  или\n    a y\n    b y\nz: (a z) (and (b z))\n"
        );
        let back = Network::from_lino_in("t", &net.to_lino(), ru).unwrap();
        assert_eq!(back.duplets(), net.duplets());
    }

    #[test]
    fn serialisation_states_every_name_once_and_reads_back() {
        let texts = [
            "child: parent-a child\nchild: parent-b child\nother: type other\nchild: parent-c child\n",
            "r: rule r\nr: (($x: $c $x) ($c: $d $c)) ($x: $d $x)\n(not (x: y x))\n",
            // Hazards: names spelled like the keywords, in every position.
            "c: and ((a b) (c d))\nc: (and) ((a b) (c d))\nd: (a b) (and (c d))\ne: or ((a b) (c d))\ne: type e\nand: and and\nor: or or\nf: and (a b)\ng: (a b) and\nh: ((a b) and) (c d)\n",
            "x: (a b) (a b)\nx: (y: a b) (y: a b)\nx: (not $p) (not $p)\nx: a a\nx: (and (a b) (c d)) (and (a b) (c d))\n",
            "y:\n  or\n    a y\n    b y\n    c y\ny: type y\n",
        ];
        for text in texts {
            let net = Network::from_lino("t", text).unwrap();
            for lino in [net.to_lino(), net.to_sorted_lino()] {
                assert!(lint("t", &lino).unwrap().is_empty(), "{lino}");
                let back = Network::from_lino("t", &lino).unwrap();
                assert_eq!(back.duplets(), net.duplets(), "{text}\n---\n{lino}");
            }
        }
        let net = Network::from_lino("t", texts[0]).unwrap();
        assert_eq!(
            net.to_lino(),
            "child:\n  and\n    parent-a child\n    parent-b child\n    parent-c child\nother: type other\n"
        );
        // Disjunctions are written as blocks as well, alone or as a member.
        let net = Network::from_lino("t", texts[4]).unwrap();
        assert_eq!(
            net.to_lino(),
            "y:\n  and\n    or\n      a y\n      b y\n      c y\n    type y\n"
        );
        let net = Network::from_lino("t", "y: (a y) or (b y)\n").unwrap();
        assert_eq!(net.to_lino(), "y:\n  or\n    a y\n    b y\n");
    }

    #[test]
    fn lint_finds_names_defined_twice_among_siblings() {
        assert_eq!(
            lint("t", "x:\n  and\n    a x\n    b x\ny: a y\n").unwrap(),
            []
        );
        assert_eq!(
            lint("t", "x: a x\ny: a y\nx: b x\nx: c x\n").unwrap(),
            [Redefinition {
                parent: String::new(),
                id: "x".to_owned(),
                count: 3
            }]
        );
        // Nested statements are siblings of each other, not of the top level.
        let nested = lint(
            "t",
            "case c\n  given k\n    x: a x\n    x: b x\n  given l\n    x: a x\nx: z x\n",
        )
        .unwrap();
        assert_eq!(nested.len(), 1);
        assert_eq!(nested[0].id, "x");
        assert_eq!(nested[0].count, 2);
        assert!(nested[0].parent.contains("given k"), "{}", nested[0].parent);
    }

    #[test]
    fn parse_errors_name_the_context() {
        let err = Network::from_lino("broken", "(a: b c\n").unwrap_err();
        assert!(matches!(err, KernelError::Parse { ref context, .. } if context == "broken"));
    }
}
