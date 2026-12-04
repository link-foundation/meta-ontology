//! SUO-KIF, the language SUMO and its domain ontologies are written in.
//!
//! A KIF file is a sequence of sentences, each a parenthesised list. A
//! sentence that states a relation of a named thing *describes* that
//! thing: it is read as the anonymous link from the thing to the relation
//! and its other arguments, so that everything a file says about `Human`
//! is written under the one name `Human`, and nothing a file says is
//! taken for the definition of `Human`:
//!
//! | sentence | link | written |
//! |---|---|---|
//! | `(subclass Human Hominid)` | `(sumo.Human (sumo.subclass sumo.Hominid))` | `sumo.Human` / `  sumo.subclass sumo.Hominid` |
//! | `(domain parent 1 Organism)` | `(sumo.parent (sumo.domain (xsd.integer 1) sumo.Organism))` | `sumo.parent` / `  sumo.domain (xsd.integer 1) sumo.Organism` |
//! | `(instance (YearFn 2000) Year)` | `(sumo.instance (sumo.YearFn (xsd.integer 2000)) sumo.Year)` | the same list |
//! | `(=> (instance ?X Human) (instance ?X Animal))` | `(kif.=> (sumo.instance ?X sumo.Human) (sumo.instance ?X sumo.Animal))` | the same list |
//!
//! The property of a description is the relation followed by the
//! arguments after the first, so no two sentences are read into the same
//! link. Every other sentence (a logical formula, a sentence about a
//! function term or a variable) is the same list as an anonymous link. A
//! list of one item is that item, as in Links Notation.
//!
//! Constants get the import's namespace ([`super::Options::namespace`]);
//! the logical operators `=>`, `<=>`, `and`, `or`, `not`, `forall` and
//! `exists` get `kif.`, so that they are never confused with the kernel's
//! own words. Variables (`?X`, `@ROW`) are kept as they are written: they
//! are inert names, a formula is data until somebody gives it a meaning.
//!
//! With [`super::Options::rules`] an implication that is a Horn clause
//! over plain relations (`(=> (and (parent ?X ?Y) (instance ?X Human))
//! (instance ?Y Human))`) is *also* written as a kernel rule,
//! `name: rule premises conclusions`, with the words the foundation of
//! [`super::Options::foundation`] has for `rule` and for the conjunction
//! of several premises, and the kernel can then derive with it. The
//! formula itself is still kept as it was written.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use super::names::{lexical_name, Sink, XSD};
use super::scan::Scanner;
use super::{ImportError, Options};
use crate::kernel::foundation::role;
use crate::kernel::network::nest;
use crate::kernel::{Duplet, Foundation, Term};

/// How deep lists may be nested in a KIF file.
pub const MAX_DEPTH: usize = 128;

/// How deep the links of one sentence may nest. A list of `n` items is
/// `n - 1` links deep, so this also bounds the length of a list.
pub const MAX_LINK_DEPTH: usize = 512;

/// The operators of the logic, as opposed to the relations of an ontology.
pub const OPERATORS: [&str; 7] = ["=>", "<=>", "and", "or", "not", "forall", "exists"];

const TOO_DEEP: &str = "sentences that nest deeper than 512 links and were skipped";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Item {
    Atom(String),
    Str(String),
    List(Vec<Self>),
}

/// What an atom is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Constant,
    Operator,
    Variable,
    Row,
    Integer,
    Decimal,
    Double,
}

fn kind(atom: &str) -> Kind {
    if atom.starts_with('?') {
        return Kind::Variable;
    }
    if atom.starts_with('@') {
        return Kind::Row;
    }
    if OPERATORS.contains(&atom) {
        return Kind::Operator;
    }
    let digits = atom.strip_prefix(['-', '+']).unwrap_or(atom);
    let (mantissa, exponent) = digits
        .split_once(['e', 'E'])
        .map_or((digits, None), |(m, e)| (m, Some(e)));
    let (whole, fraction) = mantissa
        .split_once('.')
        .map_or((mantissa, None), |(w, f)| (w, Some(f)));
    let all_digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let number = all_digits(whole)
        && fraction.is_none_or(all_digits)
        && exponent.is_none_or(|e| all_digits(e.strip_prefix(['-', '+']).unwrap_or(e)));
    match (number, fraction, exponent) {
        (false, _, _) => Kind::Constant,
        (true, _, Some(_)) => Kind::Double,
        (true, Some(_), None) => Kind::Decimal,
        (true, None, None) => Kind::Integer,
    }
}

struct Reader<'a> {
    sink: &'a mut Sink,
    rules: bool,
    /// The words rules are written with: `rule` and the conjunction.
    words: (String, String),
}

impl Reader<'_> {
    fn literal(&mut self, datatype: &str, lexical: &str) -> Term {
        Term::pair(
            self.sink.namer.iri_term(&format!("{XSD}{datatype}")),
            lexical_name(lexical),
        )
    }

    fn atom(&mut self, atom: &str) -> Term {
        match kind(atom) {
            Kind::Constant => Term::name(self.sink.namer.local(atom)),
            Kind::Operator => Term::name(format!("kif.{atom}")),
            Kind::Variable | Kind::Row => Term::name(atom),
            Kind::Integer => self.literal("integer", atom),
            Kind::Decimal => self.literal("decimal", atom),
            Kind::Double => self.literal("double", atom),
        }
    }

    /// Left-nest terms that come with their depths; `None` when the
    /// result would nest too deep.
    fn nested(terms: Vec<(Term, usize)>) -> Option<(Term, usize)> {
        let mut terms = terms.into_iter();
        let mut result = terms.next()?;
        for (term, depth) in terms {
            let depth = result.1.max(depth) + 1;
            if depth > MAX_LINK_DEPTH {
                return None;
            }
            result = (Term::pair(result.0, term), depth);
        }
        Some(result)
    }

    /// The term of an item and how deep its links nest.
    fn term(&mut self, item: &Item) -> Option<(Term, usize)> {
        match item {
            Item::Atom(atom) => {
                let term = self.atom(atom);
                let depth = usize::from(matches!(term, Term::Pair(..)));
                Some((term, depth))
            }
            Item::Str(text) => Some((self.literal("string", text), 1)),
            Item::List(items) if items.is_empty() => Some((Term::name("kif.nil"), 0)),
            Item::List(items) => {
                let mut terms = Vec::with_capacity(items.len());
                for item in items {
                    terms.push(self.term(item)?);
                }
                Self::nested(terms)
            }
        }
    }

    /// One top-level sentence.
    fn sentence(&mut self, items: &[Item]) {
        if items.len() < 2 {
            self.sink
                .count("sentences of fewer than two items, which state no link");
            return;
        }
        let named = |item: &Item| matches!(item, Item::Atom(atom) if kind(atom) == Kind::Constant);
        let duplet = if items.len() >= 3 && named(&items[0]) && named(&items[1]) {
            // `(rel a b ... y z)` describes `a`: `(a (rel b ... y z))`.
            let mut source = vec![self.term(&items[0])];
            for item in &items[2..items.len() - 1] {
                source.push(self.term(item));
            }
            let source: Option<Vec<_>> = source.into_iter().collect();
            let parts = (
                self.term(&items[1]),
                source.and_then(Self::nested),
                self.term(&items[items.len() - 1]),
            );
            match parts {
                // The description is two links deeper than what it holds.
                (Some((id, _)), Some((source, a)), Some((target, b)))
                    if a.max(b) + 2 <= MAX_LINK_DEPTH =>
                {
                    Term::pair(id, Term::pair(source, target)).to_duplet()
                }
                _ => {
                    self.sink.count(TOO_DEEP);
                    return;
                }
            }
        } else {
            let terms: Option<Vec<_>> = items.iter().map(|item| self.term(item)).collect();
            if let Some((term, _)) = terms.and_then(Self::nested) {
                term.to_duplet()
            } else {
                self.sink.count(TOO_DEEP);
                return;
            }
        };
        if self.rules {
            self.rules_of(items, &duplet);
        }
        self.sink.link(duplet);
    }

    // --- rules ------------------------------------------------------------

    /// `(rel x y ...)` as the pattern of the link such a sentence is read
    /// into, with the variables it mentions.
    fn pattern(&mut self, item: &Item, variables: &mut BTreeSet<String>) -> Option<Term> {
        let Item::List(items) = item else {
            return None;
        };
        let [Item::Atom(relation), arguments @ ..] = items.as_slice() else {
            return None;
        };
        if kind(relation) != Kind::Constant || arguments.len() < 2 {
            return None;
        }
        let mut terms = vec![Term::name(self.sink.namer.local(relation))];
        for (at, argument) in arguments.iter().enumerate() {
            terms.push(match argument {
                Item::Atom(atom) => match kind(atom) {
                    Kind::Variable => {
                        let name = format!("${}", &atom[1..]);
                        variables.insert(name.clone());
                        Term::name(name)
                    }
                    Kind::Row | Kind::Operator => return None,
                    Kind::Constant => self.atom(atom),
                    // A sentence about a number is not read with the
                    // number as the name of the link.
                    _ if at == 0 => return None,
                    _ => self.atom(atom),
                },
                Item::Str(_) if at == 0 => return None,
                Item::Str(text) => self.literal("string", text),
                Item::List(_) => return None,
            });
        }
        if terms.len() > MAX_LINK_DEPTH {
            return None;
        }
        let target = terms.pop()?;
        let id = terms.remove(1);
        Some(Term::pair(id, Term::pair(nest(terms), target)))
    }

    /// One relation or a conjunction of them, as patterns.
    fn patterns(&mut self, item: &Item, variables: &mut BTreeSet<String>) -> Option<Vec<Term>> {
        if let Item::List(items) = item {
            if let [Item::Atom(operator), conjuncts @ ..] = items.as_slice() {
                if operator == "and" {
                    if conjuncts.is_empty() {
                        return None;
                    }
                    return conjuncts
                        .iter()
                        .map(|conjunct| self.pattern(conjunct, variables))
                        .collect();
                }
            }
        }
        Some(vec![self.pattern(item, variables)?])
    }

    fn rule(&mut self, premises: &Item, conclusions: &Item, key: &str) -> bool {
        let (mut bound, mut needed) = (BTreeSet::new(), BTreeSet::new());
        let (Some(premises), Some(conclusions)) = (
            self.patterns(premises, &mut bound),
            self.patterns(conclusions, &mut needed),
        ) else {
            return false;
        };
        if !needed.is_subset(&bound) {
            return false;
        }
        let digest = Sha256::digest(key.as_bytes());
        let hex = digest[..6].iter().fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
        let name = Term::name(self.sink.namer.local(&format!("rule.{hex}")));
        let (rule, and) = &self.words;
        // One pattern stands as it is; several are a conjunction.
        let group = |mut patterns: Vec<Term>| {
            if patterns.len() == 1 {
                patterns.remove(0)
            } else {
                patterns.insert(0, Term::name(and.clone()));
                nest(patterns)
            }
        };
        let content = Term::pair(group(premises), group(conclusions));
        self.sink
            .extra(Duplet::new(name, Term::name(rule.clone()), content));
        true
    }

    /// Write the rules an implication can be read as.
    fn rules_of(&mut self, items: &[Item], duplet: &Duplet) {
        let [Item::Atom(operator), left, right] = items else {
            return;
        };
        let key = duplet.to_term().to_string();
        let read = match operator.as_str() {
            "=>" => self.rule(left, right, &key),
            "<=>" => {
                let forth = self.rule(left, right, &key);
                let back = self.rule(right, left, &format!("{key} <="));
                forth || back
            }
            _ => return,
        };
        self.sink.count(if read {
            "implications that were also written as rules"
        } else {
            "implications that are not Horn clauses over plain relations and were not written as rules"
        });
    }
}

/// Read a string after its opening quote.
fn string(scan: &mut Scanner<'_>) -> Result<String, ImportError> {
    let start = scan.line();
    let mut text = String::new();
    loop {
        match scan.bump() {
            None => {
                return Err(ImportError::at(
                    start,
                    "the string that starts here is never closed",
                ))
            }
            Some('"') => return Ok(text),
            Some('\\') => match scan.peek() {
                Some(escaped @ ('"' | '\\')) => {
                    scan.bump();
                    text.push(escaped);
                }
                _ => text.push('\\'),
            },
            Some(c) => text.push(c),
        }
    }
}

/// Read a SUO-KIF document into `sink`.
pub fn read(text: &str, options: &Options, sink: &mut Sink) -> Result<(), ImportError> {
    let core;
    let foundation: &Foundation = if let Some(given) = &options.foundation {
        given
    } else {
        core = Foundation::core();
        &core
    };
    let mut reader = Reader {
        sink,
        rules: options.rules,
        words: (
            foundation.word(role::RULE).to_owned(),
            foundation.word(role::CONJUNCTION).to_owned(),
        ),
    };
    let mut scan = Scanner::new(text);
    // The lists that are open, each with the line it was opened on.
    let mut open: Vec<(Vec<Item>, usize)> = Vec::new();
    loop {
        scan.skip_whitespace();
        let Some(c) = scan.peek() else {
            break;
        };
        match c {
            ';' => {
                scan.take_while(|c| c != '\n');
            }
            '(' => {
                if open.len() >= MAX_DEPTH {
                    return Err(scan.error(format!("lists are nested deeper than {MAX_DEPTH}")));
                }
                open.push((Vec::new(), scan.line()));
                scan.bump();
            }
            ')' => {
                let Some((items, _)) = open.pop() else {
                    return Err(scan.error("`)` closes nothing"));
                };
                scan.bump();
                match open.last_mut() {
                    Some((outer, _)) => outer.push(Item::List(items)),
                    None => reader.sentence(&items),
                }
            }
            _ => {
                let item = if c == '"' {
                    scan.bump();
                    Item::Str(string(&mut scan)?)
                } else {
                    Item::Atom(
                        scan.take_while(|c| {
                            !c.is_whitespace() && !matches!(c, '(' | ')' | '"' | ';')
                        })
                        .to_owned(),
                    )
                };
                match open.last_mut() {
                    Some((items, _)) => items.push(item),
                    None => {
                        return Err(scan
                            .error("a sentence is a list in parentheses; this is outside of one"))
                    }
                }
            }
        }
    }
    match open.first() {
        Some((_, line)) => Err(ImportError::at(
            *line,
            "the list that starts here is never closed",
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
#[path = "../../tests/internal/import/kif.rs"]
mod tests;
