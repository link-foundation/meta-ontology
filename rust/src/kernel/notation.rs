//! Links Notation in and out of the kernel: reading text into duplets and
//! writing duplets back as text.
//!
//! # A definition and a description
//!
//! A link is **defined** once, by what it cannot exist without, its source
//! and its target:
//!
//! ```lino
//! owl.DataRange: rdfs.Class owl.DataRange
//! ```
//!
//! (`owl.DataRange:` followed by the indented line `rdfs.Class owl.DataRange`
//! is the same definition.) Whatever else is said of the link **describes**
//! it. A description is a link of its own, from the link it is about to the
//! property, and it is written indented under that link:
//!
//! ```lino
//! owl.DataRange: rdfs.Class owl.DataRange
//!   rdfs.subClassOf rdfs.Datatype
//!   rdfs.label data range
//! ```
//!
//! The parser returns the indented line as the pair of its parent and
//! itself, and the reader stores it as the anonymous link
//! `(owl.DataRange (rdfs.subClassOf rdfs.Datatype))`. The link described may
//! be written in full, as above, or by its name alone, so a description can
//! be added anywhere, also in another file:
//!
//! ```lino
//! owl.DataRange
//!   rdfs.comment a range of data values
//! ```
//!
//! A bare name asserts nothing; it only refers.
//!
//! # `and` and `or` in a definition
//!
//! A definition may be a conjunction or a disjunction of links, listed
//! under the keyword of the active foundation (`and`, `or` by default) in
//! any of the block, prefix, duplet and infix spellings:
//!
//! ```lino
//! shape:
//!   or
//!     circle shape
//!     square shape
//! ```
//!
//! A disjunction is how a union type is written: the link is one of the
//! alternatives. It is stored as the single link
//! `(x: or (first (or (second ...))))`, which rules written as data take
//! apart. A conjunction says that the link cannot exist without *each*
//! member, and is stored as one duplet per member under the same name. It
//! is for the rare name that is defined by several links at once; a
//! property of a link is not a member of its definition but a description.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::Arc;

use links_notation::{parse_lino_to_links, LiNo, StreamParseError, StreamParser};

use super::foundation::{role, Foundation};
use super::network::KernelError;
use super::term::{Duplet, Term};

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
        LiNo::Ref(r) => Term::name(r),
        LiNo::Link { id: None, values } => match values.len() {
            0 => Term::name(""),
            1 => term_of(&values[0]),
            _ => nest(values.iter().map(term_of).collect()),
        },
        LiNo::Link {
            id: Some(id),
            values,
        } => Term::Link(Arc::new(duplet_of(Term::name(id), values))),
    }
}

/// Desugar an identified link with `values` into one duplet:
/// zero values make a point, a single name is doubled, two values are the
/// duplet and more values are left-nested into links of links.
///
/// A single anonymous compound value is the body itself: `x: (a b)` and
/// `x:` followed by the indented line `a b` are the definition `x: a b`.
fn duplet_of(id: Term, values: &[LiNo<String>]) -> Duplet {
    match values {
        [] => Duplet::new(id.clone(), id.clone(), id),
        [LiNo::Link {
            id: None,
            values: inner,
        }] if !inner.is_empty() => duplet_of(id, inner),
        [only] => {
            let v = term_of(only);
            Duplet::new(id, v.clone(), v)
        }
        [first, rest @ ..] => {
            let source = term_of(first);
            let target = nest(rest.iter().map(term_of).collect());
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
            // `x: a or b` looks like a union of two names and would be read
            // as the link from `a` to `(or b)`: nobody means that.
            return Err(KernelError::Invalid(format!(
                "`{id}` puts `{word}` between plain names; every member of `{word}` is a link \
                 (write `{id}: (a {id}) {word} (b {id})`, or `({word} b)` to use the word as a \
                 plain name)"
            )));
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

/// Refuse a keyword group that is followed by more values of the same body:
///
/// ```lino
/// x:
///   and
///     a x
///     b x
///   label X
/// ```
///
/// The last line is a value of the definition, not a description of `x`,
/// so the body would silently read as the single link from the group to
/// `(label X)`.
fn trailing_values(id: &Term, values: &[LiNo<String>], f: &Foundation) -> Result<(), KernelError> {
    let [LiNo::Link {
        id: None,
        values: inner,
    }, _, ..] = values
    else {
        return Ok(());
    };
    for word in [f.word(role::CONJUNCTION), f.word(role::DISJUNCTION)] {
        if inner.len() >= 2
            && is_ref(&inner[0], word)
            && members_of(id, word, inner[1..].iter().collect(), true)
                .ok()
                .flatten()
                .is_some()
        {
            return Err(KernelError::Invalid(format!(
                "`{id}` has more values after its `{word}` group; they would be read as part of \
                 the definition (a description of `{id}` stands under its bare name: `{id}` and \
                 the indented lines; write `({word})` to use the word as a plain name)"
            )));
        }
    }
    Ok(())
}

/// Desugar the body of the definition of `id` into its duplets.
fn expand(
    id: &Term,
    values: &[LiNo<String>],
    f: &Foundation,
    out: &mut Vec<Duplet>,
) -> Result<(), KernelError> {
    match group_of(id, values, f)? {
        None => {
            // `x: (a b)` and `x:` over the indented line `a b` are `x: a b`.
            if let [LiNo::Link {
                id: None,
                values: inner,
            }] = values
            {
                if !inner.is_empty() {
                    return expand(id, inner, f, out);
                }
            }
            trailing_values(id, values, f)?;
            out.push(duplet_of(id.clone(), values));
        }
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

/// The link a description is about, as it is referred to.
///
/// An indented line arrives from the parser as the pair of its parent and
/// itself, so under `x: a b` the parent is the whole link `(x: a b)`. The
/// description is about that link, and a link is referred to by its name:
/// the parent is read as `x`. The same holds one level down, where the
/// parent is a description of its own. A link in parentheses of its own,
/// `((x: a b))`, is left as it is written: that is how a link is
/// *mentioned* in the first place of an anonymous link.
fn subject_of(node: &LiNo<String>) -> Term {
    match node {
        LiNo::Link { id: Some(id), .. } => Term::name(id),
        LiNo::Link { id: None, values } if values.len() >= 2 => described(values),
        other => term_of(other),
    }
}

/// The anonymous link `(subject property ...)` with its subject referred to
/// by name (see [`subject_of`]).
fn described(values: &[LiNo<String>]) -> Term {
    let mut terms = vec![subject_of(&values[0])];
    terms.extend(values[1..].iter().map(term_of));
    nest(terms)
}

/// Refuse lines indented under a notation keyword that stands alone on its
/// line under a bare name: under `x`, the line `and` and the lines under it
/// are not a group of links, they describe `x` by the word `and` and then
/// describe that. It is a definition whose colon was forgotten.
///
/// Only that layout is refused. The parser returns a line of one word as a
/// link of one value and the line above it as a link too, so the link
/// written out, `((x and) (p o))`, and `(x and)` with lines under it, which
/// is what the writer prints for a described link to a keyword, are told
/// apart from it and read as they stand.
fn keyword_alone(values: &[LiNo<String>], f: &Foundation) -> Result<(), KernelError> {
    let [LiNo::Link {
        id: None,
        values: parent,
    }, _] = values
    else {
        return Ok(());
    };
    let [subject, property] = parent.as_slice() else {
        return Ok(());
    };
    let LiNo::Link {
        id: None,
        values: line,
    } = property
    else {
        return Ok(());
    };
    for word in [f.word(role::CONJUNCTION), f.word(role::DISJUNCTION)] {
        if is_compound(subject) && line.len() == 1 && is_ref(&line[0], word) {
            let subject = subject_of(subject);
            return Err(KernelError::Invalid(format!(
                "lines are indented under the word `{word}`, which stands alone under \
                 `{subject}`: that describes `{subject}` by the word `{word}`; a group of links \
                 is a definition and stands under `{subject}:`, with the colon"
            )));
        }
    }
    Ok(())
}

/// Desugar one parsed statement into its duplets under foundation `f`.
///
/// A definition (`x: ...`) may list several members under the conjunction
/// or disjunction keyword of `f`. An anonymous link is stored as it stands;
/// when it is a line indented under another link, it is the description of
/// that link (see [`subject_of`]). A bare name asserts nothing. Every link
/// that is only *mentioned* inside another one is read literally.
pub fn statements_of(node: &LiNo<String>, f: &Foundation) -> Result<Vec<Duplet>, KernelError> {
    let mut out = Vec::new();
    match node {
        LiNo::Ref(_) => {}
        LiNo::Link { id: None, values } => match values.as_slice() {
            [] | [LiNo::Ref(_)] => {}
            [only] => return statements_of(only, f),
            _ => {
                keyword_alone(values, f)?;
                out.push(described(values).to_duplet());
            }
        },
        LiNo::Link {
            id: Some(id),
            values,
        } => expand(&Term::name(id), values, f, &mut out)?,
    }
    Ok(out)
}

/// The name of the first definition of `text` that has no body: `x:` with
/// no line indented under it, or `(x:)`, together with its line number.
///
/// The parser returns such a line as the bare name `x`, which asserts
/// nothing, so a definition whose body was forgotten would be dropped
/// without a word. Quoted text is skipped, across lines as well, and so is
/// a comment: a line that starts with `#`, and what follows a `#` that
/// stands between spaces. A comment is neither a body nor the end of one.
fn empty_definition(text: &str) -> Option<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let indent = |line: &str| line.len() - line.trim_start().len();
    let comment = |line: &str| line.trim_start().starts_with('#');
    let mut quote: Option<char> = None;
    for (number, line) in lines.iter().enumerate() {
        if quote.is_none() && comment(line) {
            continue;
        }
        let mut spaced = true;
        // The id of a link is the first word of a line or of a parenthesis.
        let mut first = quote.is_none();
        let mut word = String::new();
        let mut pending: Option<String> = None;
        for c in line.chars().chain(std::iter::once(' ')) {
            if let Some(q) = quote {
                if c == q {
                    quote = None;
                }
                continue;
            }
            // A quote opens a text only where a word starts: `don't` is a word.
            if word.is_empty() && matches!(c, '\'' | '"' | '`') {
                quote = Some(c);
                (first, pending) = (false, None);
                word.clear();
                continue;
            }
            if !c.is_whitespace() && c != '(' && c != ')' {
                word.push(c);
                continue;
            }
            if word == "#" && spaced && c.is_whitespace() {
                break;
            }
            spaced = c.is_whitespace();
            if !word.is_empty() {
                let id = word.strip_suffix(':').filter(|id| first && !id.is_empty());
                pending = id.map(str::to_owned);
                first = false;
                word.clear();
            }
            if c == '(' {
                (first, pending) = (true, None);
            } else if c == ')' {
                if let Some(id) = pending.take() {
                    return Some((number + 1, id));
                }
            }
        }
        if let Some(id) = pending {
            let mut rest = lines[number + 1..].iter();
            let body = rest.find(|l| !l.trim().is_empty() && !comment(l));
            if quote.is_none() && body.is_none_or(|next| indent(next) <= indent(line)) {
                return Some((number + 1, id));
            }
        }
    }
    None
}

/// Parse a Links Notation document.
///
/// The text goes to the parser as it is, but for three things the parser
/// would answer differently on different systems or not at all: `\r\n` is
/// read as one line end; a line indented with a tab is an error, because
/// the parser does not read a tab as nesting and would return the members
/// of a definition as statements of their own; and a definition with no
/// body (`x:` alone) is an error, because the parser returns it as the bare
/// name `x`, which says nothing.
pub fn parse_document(context: &str, text: &str) -> Result<Vec<LiNo<String>>, KernelError> {
    let unix;
    let text = if text.contains('\r') {
        unix = text.replace("\r\n", "\n");
        unix.as_str()
    } else {
        text
    };
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    check_layout(context, text)?;
    parse_lino_to_links(text).map_err(|e| KernelError::Parse {
        context: context.to_owned(),
        message: e.to_string(),
    })
}

/// The two refusals of [`parse_document`] that the parser would not make:
/// a line indented with a tab and a definition with no body.
fn check_layout(context: &str, text: &str) -> Result<(), KernelError> {
    let parse = |message: String| KernelError::Parse {
        context: context.to_owned(),
        message,
    };
    for (number, line) in text.lines().enumerate() {
        let indent = &line[..line.len() - line.trim_start().len()];
        if indent.contains('\t') && !line.trim().is_empty() {
            return Err(parse(format!(
                "line {} is indented with a tab; Links Notation reads nesting from spaces only",
                number + 1
            )));
        }
    }
    if let Some((number, id)) = empty_definition(text) {
        return Err(parse(format!(
            "line {number} defines `{id}` as nothing: after `{id}:` comes the link the name \
             stands for, on the same line or indented under it (a name that is only described \
             is written without the colon)"
        )));
    }
    Ok(())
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
/// files define every name once and indent what describes it under that
/// definition. Siblings are the top-level statements, and the statements
/// nested under one parent (an indented child is parsed as the pair
/// `(parent child)`). Definitions of one name in different documents are
/// not found here: independently written contexts may define one name,
/// and what happens then is for the merge policy to say.
#[must_use]
pub fn redefinitions(nodes: &[LiNo<String>]) -> Vec<Redefinition> {
    let mut siblings = Siblings::default();
    for node in nodes {
        siblings.add(node);
    }
    siblings.redefinitions()
}

/// For each parent and name: where it was first defined, and how often.
#[derive(Default)]
struct Siblings {
    seen: BTreeMap<(String, String), (usize, usize)>,
}

impl Siblings {
    fn add(&mut self, node: &LiNo<String>) {
        let key = match node {
            LiNo::Link { id: Some(id), .. } => (String::new(), id.clone()),
            LiNo::Link { id: None, values } => match values.as_slice() {
                [parent, LiNo::Link { id: Some(id), .. }] => {
                    (term_of(parent).to_string(), id.clone())
                }
                _ => return,
            },
            LiNo::Ref(_) => return,
        };
        let next = self.seen.len();
        self.seen.entry(key).or_insert((next, 0)).1 += 1;
    }

    /// The names defined more than once, in the order they were first defined.
    fn redefinitions(self) -> Vec<Redefinition> {
        let mut found: Vec<_> = self.seen.into_iter().filter(|(_, (_, n))| *n > 1).collect();
        found.sort_by_key(|(_, (first, _))| *first);
        found
            .into_iter()
            .map(|((parent, id), (_, count))| Redefinition { parent, id, count })
            .collect()
    }
}

/// [`redefinitions`] of a document given as text, read one top-level
/// statement at a time.
///
/// The stream reader of Links Notation ends a statement only where the
/// whole-document reader would, so ten million lines are linted in the
/// memory of their text and names, not of their tree. Where the stream
/// reader stops, the document is read whole, so that the error is the one
/// [`parse_document`] gives.
pub fn lint(context: &str, text: &str) -> Result<Vec<Redefinition>, KernelError> {
    let unix;
    let text = if text.contains('\r') {
        unix = text.replace("\r\n", "\n");
        unix.as_str()
    } else {
        text
    };
    check_layout(context, text)?;
    let mut siblings = Siblings::default();
    if stream_siblings(text, &mut siblings).is_err() {
        return Ok(redefinitions(&parse_document(context, text)?));
    }
    Ok(siblings.redefinitions())
}

/// Count the definitions of every statement the stream reader completes.
fn stream_siblings(text: &str, siblings: &mut Siblings) -> Result<(), StreamParseError> {
    let mut stream = StreamParser::new();
    stream.set_collect(false);
    stream.set_max_buffer_size(text.len().max(1))?;
    for line in text.split_inclusive('\n') {
        for node in stream.write(line)? {
            siblings.add(&node);
        }
    }
    for node in stream.finish()? {
        siblings.add(&node);
    }
    Ok(())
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

/// The body of a definition as text: `source target`, and
/// `source first second` when the target is the pair `(first second)`, so
/// that a rule reads `rule premises conclusions` with no parentheses
/// around the two.
///
/// A duplet that mentions a notation keyword is checked against the reader
/// and falls back to the escaped keyword `(and)`, which is always read as a
/// plain name.
fn body_of(d: &Duplet, f: &Foundation) -> String {
    let nested = format!("{} {}", d.source, d.target);
    let plain = match &d.target {
        Term::Pair(first, second) => format!("{} {first} {second}", d.source),
        _ => nested.clone(),
    };
    if !mentions_keyword(d, f) {
        return plain;
    }
    let escaped = format!("({}) {}", d.source, d.target);
    for candidate in [plain, nested, escaped.clone()] {
        let text = format!("{}: {}\n", d.id, candidate);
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
    let mut line = |t: &Term| lines.push(line_of(t));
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

/// What is written about one subject: its definitions and its descriptions.
#[derive(Default)]
struct Entry<'a> {
    definitions: Vec<&'a Duplet>,
    descriptions: Vec<&'a Duplet>,
}

/// The name an anonymous duplet describes, when the writer lists it under
/// that name: the source is a plain name and the target a property with a
/// value, `(x (p o))`. Any other anonymous link is written on a line of its
/// own.
fn described_name(d: &Duplet) -> Option<&Term> {
    (d.is_anonymous()
        && matches!(d.source, Term::Name(_))
        && !d.source.is_variable()
        && matches!(d.target, Term::Pair(..)))
    .then_some(&d.source)
}

/// An anonymous link on a line of its own. A link *mentioned* in its first
/// place is written in parentheses of its own, because without them the
/// reader takes it for the link being described (see [`subject_of`]); the
/// line then needs no parentheses around the whole:
/// `((x: a b)) (provenance zoo)`.
fn anonymous_line(d: &Duplet) -> String {
    fn mentions_first(t: &Term) -> bool {
        match t {
            Term::Pair(a, _) => mentions_first(a),
            Term::Link(_) => true,
            Term::Name(_) => false,
        }
    }
    fn spine(t: &Term) -> String {
        match t {
            Term::Pair(a, b) => format!("({} {b})", spine(a)),
            Term::Link(_) => format!("({t})"),
            Term::Name(_) => t.to_string(),
        }
    }
    if mentions_first(&d.source) {
        format!("{} {}", spine(&d.source), d.target)
    } else {
        d.to_string()
    }
}

/// A term as an indented line: a list loses its outer parentheses.
fn line_of(t: &Term) -> String {
    let text = t.to_string();
    match t {
        Term::Pair(..) => text[1..text.len() - 1].to_owned(),
        _ => text,
    }
}

/// The descriptions of anonymous links: for the id of an anonymous link,
/// the anonymous links that describe it in turn, `((x (p o)) (q r))`, in
/// the order they stand.
type Nested<'a> = BTreeMap<&'a Term, Vec<&'a Duplet>>;

/// Find the links of `duplets` that describe an anonymous link of
/// `duplets`. They are written one level deeper under the line they
/// describe, so that the provenance of a fact reads `x` / `  p o` /
/// `    provenance zoo`, and that of a longer fact `(f a b)` /
/// `  provenance zoo`.
fn nested_of<'a>(duplets: &[&'a Duplet]) -> Nested<'a> {
    let lines: BTreeSet<&Term> = duplets
        .iter()
        .filter(|d| d.is_anonymous())
        .map(|d| &d.id)
        .collect();
    let mut nested = Nested::new();
    for &d in duplets {
        if d.is_anonymous() && matches!(d.target, Term::Pair(..)) && lines.contains(&d.source) {
            nested.entry(&d.source).or_default().push(d);
        }
    }
    nested
}

/// Write distinct duplets as text: every name once, its definition first
/// and its descriptions indented under it.
///
/// The words are those of the foundation `f`. A name with one definition is
/// the line `x: a b`; a name defined by several links is one block listing
/// them under the conjunction keyword, and a disjunction is a block under
/// the disjunction keyword. The descriptions of a name follow its
/// definition, indented; under a block, and for a name that is only
/// described, they stand under the bare name. What describes a description
/// is indented under that description. Other anonymous links are written
/// where they stand, each followed by what describes it. This is the text a network of these duplets
/// serialises to; a caller that only wants the text (an importer) does not
/// have to build the network first.
#[must_use]
pub fn write_definitions(f: &Foundation, duplets: &[&Duplet]) -> String {
    enum Item<'a> {
        Subject(usize),
        Line(&'a Duplet),
    }
    let nested = nested_of(duplets);
    let is_nested = |d: &Duplet| nested.get(&d.source).is_some_and(|ds| ds.contains(&d));
    let mut entries: Vec<(&Term, Entry)> = Vec::new();
    let mut index: BTreeMap<&Term, usize> = BTreeMap::new();
    let mut order: Vec<Item> = Vec::new();
    for &d in duplets {
        let (subject, description) = if d.is_anonymous() {
            let Some(name) = described_name(d) else {
                if !is_nested(d) {
                    order.push(Item::Line(d));
                }
                continue;
            };
            (name, true)
        } else {
            (&d.id, false)
        };
        let at = *index.entry(subject).or_insert_with(|| {
            entries.push((subject, Entry::default()));
            order.push(Item::Subject(entries.len() - 1));
            entries.len() - 1
        });
        if description {
            entries[at].1.descriptions.push(d);
        } else {
            entries[at].1.definitions.push(d);
        }
    }
    let mut out = String::new();
    for item in order {
        match item {
            Item::Line(d) => {
                let _ = writeln!(out, "{}", anonymous_line(d));
                if let Some(inner) = nested.get(&d.id) {
                    write_descriptions(&mut out, inner, &nested, 2);
                }
            }
            Item::Subject(at) => {
                let (subject, entry) = &entries[at];
                write_entry(&mut out, f, subject, entry, &nested);
            }
        }
    }
    out
}

/// Write the descriptions `ds` at `indent`, each followed by what
/// describes it in turn.
fn write_descriptions(out: &mut String, ds: &[&Duplet], nested: &Nested, indent: usize) {
    for d in ds {
        let _ = writeln!(out, "{:indent$}{}", "", line_of(&d.target));
        if let Some(inner) = nested.get(&d.id) {
            write_descriptions(out, inner, nested, indent + 2);
        }
    }
}

/// Write one subject: its definition, then its descriptions.
fn write_entry(out: &mut String, f: &Foundation, subject: &Term, entry: &Entry, nested: &Nested) {
    let mut inline = false;
    match entry.definitions.as_slice() {
        [] => {}
        [d] => {
            if let Some(lines) = alternatives_of(d, f) {
                let _ = writeln!(out, "{}:", d.id);
                let _ = writeln!(out, "  {}", f.term(role::DISJUNCTION));
                for line in lines {
                    let _ = writeln!(out, "    {line}");
                }
            } else {
                let _ = writeln!(out, "{}: {}", d.id, body_of(d, f));
                inline = true;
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
                } else {
                    let _ = writeln!(out, "    {}", body_of(d, f));
                }
            }
        }
    }
    if entry.descriptions.is_empty() {
        return;
    }
    if !inline {
        let _ = writeln!(out, "{subject}");
    }
    write_descriptions(out, &entry.descriptions, nested, 2);
}

#[cfg(test)]
#[path = "../../tests/internal/kernel/notation_tests.rs"]
mod tests;
