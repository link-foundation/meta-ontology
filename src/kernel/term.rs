//! Terms and duplets: the only data shapes the frozen kernel knows about.
//!
//! A *duplet* is a link `(id: source target)`. Every concept, type, term,
//! object, class, rule, axiom, label and provenance record in the kernel is a
//! duplet; n-ary links are links of links (left-nested pairs, `(a b c)` is
//! `((a b) c)` like function application), so no unary
//! node ever exists. Names are symbolic and namespace-scoped (`owl.Class`),
//! never sequential numbers.

use std::fmt;
use std::sync::Arc;

/// A term is the thing a duplet position can hold.
///
/// A term is immutable and its parts are shared: a copy of a term is a new
/// reference to the same names and pairs, never a second tree. A link that is
/// identified by its own structure (`(x (p o))`) therefore holds that
/// structure once, although its id, its source and its target all show it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Term {
    /// A symbolic, namespace-scoped name such as `type` or `owl.Class`.
    /// Names starting with `$` are pattern variables.
    Name(Arc<str>),
    /// An anonymous nested link `(source target)` identified by its structure.
    Pair(Arc<Self>, Arc<Self>),
    /// A nested identified link `(id: source target)` that is *mentioned*
    /// (for example inside a rule or a negation) rather than asserted.
    Link(Arc<Duplet>),
}

/// A duplet `(id: source target)`; the single primitive of the kernel.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Duplet {
    /// The name of the link. Several duplets may share one name: a name is
    /// the set of duplets carrying it (this is how multiple inheritance and
    /// multi-valued labels work).
    pub id: Term,
    /// Source end.
    pub source: Term,
    /// Target end.
    pub target: Term,
}

impl Term {
    /// Build a symbolic name.
    pub fn name(name: impl AsRef<str>) -> Self {
        Self::Name(Arc::from(name.as_ref()))
    }

    /// Build an anonymous pair `(a b)`.
    #[must_use]
    pub fn pair(a: Self, b: Self) -> Self {
        Self::Pair(Arc::new(a), Arc::new(b))
    }

    /// Build a mentioned link `(id: a b)`.
    #[must_use]
    pub fn link(id: Self, source: Self, target: Self) -> Self {
        Self::Link(Arc::new(Duplet { id, source, target }))
    }

    /// True for pattern variables (`$x`).
    #[must_use]
    pub fn is_variable(&self) -> bool {
        matches!(self, Self::Name(n) if n.starts_with('$'))
    }

    /// True when the term contains no variables.
    #[must_use]
    pub fn is_ground(&self) -> bool {
        match self {
            Self::Name(_) => !self.is_variable(),
            Self::Pair(a, b) => a.is_ground() && b.is_ground(),
            Self::Link(d) => d.is_ground(),
        }
    }

    /// The symbolic name when the term is one.
    #[must_use]
    pub fn as_name(&self) -> Option<&str> {
        match self {
            Self::Name(n) => Some(n),
            _ => None,
        }
    }

    /// View this term as a duplet: pairs become `((a b): a b)`, mentioned
    /// links become themselves and names become points `(n: n n)`.
    #[must_use]
    pub fn to_duplet(&self) -> Duplet {
        match self {
            Self::Name(_) => Duplet {
                id: self.clone(),
                source: self.clone(),
                target: self.clone(),
            },
            Self::Pair(a, b) => Duplet {
                id: self.clone(),
                source: (**a).clone(),
                target: (**b).clone(),
            },
            Self::Link(d) => (**d).clone(),
        }
    }

    /// Nesting depth (names have depth 0).
    #[must_use]
    pub fn depth(&self) -> usize {
        match self {
            Self::Name(_) => 0,
            Self::Pair(a, b) => 1 + a.depth().max(b.depth()),
            Self::Link(d) => 1 + d.depth(),
        }
    }

    /// Rename every symbolic name using `f`; the structure is kept intact.
    #[must_use]
    pub fn map_names(&self, f: &dyn Fn(&str) -> String) -> Self {
        match self {
            Self::Name(n) => Self::name(f(n)),
            Self::Pair(a, b) => Self::pair(a.map_names(f), b.map_names(f)),
            Self::Link(d) => Self::Link(Arc::new(d.map_names(f))),
        }
    }

    /// Collect every symbolic name mentioned in this term.
    pub fn collect_names<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Self::Name(n) => out.push(n),
            Self::Pair(a, b) => {
                a.collect_names(out);
                b.collect_names(out);
            }
            Self::Link(d) => d.collect_names(out),
        }
    }

    /// Flatten a left-nested pair list `(((a b) c) d)` into `[a, b, c, d]`.
    ///
    /// Only the left spine is flattened, so the *head* of a list is always
    /// `items[0]` and a nested list in any later position is kept intact:
    /// `(and (in x y) (q: r s))` flattens to `[and, (in x y), (q: r s)]`.
    #[must_use]
    pub fn flatten_list(&self) -> Vec<&Self> {
        let mut out = Vec::new();
        let mut cur = self;
        while let Self::Pair(a, b) = cur {
            out.push(&**b);
            cur = a;
        }
        out.push(cur);
        out.reverse();
        out
    }

    /// Leftmost leaf of a term: the head of a list, the id of a mentioned
    /// link, or the name itself.
    #[must_use]
    pub fn head(&self) -> &Self {
        match self {
            Self::Name(_) => self,
            Self::Pair(a, _) => a.head(),
            Self::Link(d) => d.id.head(),
        }
    }
}

impl Duplet {
    /// Build a duplet.
    #[must_use]
    pub const fn new(id: Term, source: Term, target: Term) -> Self {
        Self { id, source, target }
    }

    /// A point `(n: n n)`: the self-referential duplet of a name.
    pub fn point(name: impl AsRef<str>) -> Self {
        let t = Term::name(name);
        Self::new(t.clone(), t.clone(), t)
    }

    /// True when no position contains a variable.
    #[must_use]
    pub fn is_ground(&self) -> bool {
        self.id.is_ground() && self.source.is_ground() && self.target.is_ground()
    }

    /// Nesting depth of the deepest position.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.id
            .depth()
            .max(self.source.depth())
            .max(self.target.depth())
    }

    /// Rename every symbolic name using `f`.
    #[must_use]
    pub fn map_names(&self, f: &dyn Fn(&str) -> String) -> Self {
        Self::new(
            self.id.map_names(f),
            self.source.map_names(f),
            self.target.map_names(f),
        )
    }

    /// Collect every symbolic name mentioned in this duplet.
    pub fn collect_names<'a>(&'a self, out: &mut Vec<&'a str>) {
        self.id.collect_names(out);
        self.source.collect_names(out);
        self.target.collect_names(out);
    }

    /// True when the duplet is an anonymous top-level pair whose identity is
    /// its own structure.
    #[must_use]
    pub fn is_anonymous(&self) -> bool {
        matches!(&self.id, Term::Pair(a, b) if **a == self.source && **b == self.target)
    }

    /// Links Notation can only name duplets with symbolic ids, so a duplet
    /// whose id is a compound term that is not its own structure is
    /// normalised into the anonymous list `(id source target)`.
    #[must_use]
    pub fn normalized(self) -> Self {
        match &self.id {
            Term::Name(_) => self,
            _ if self.is_anonymous() => self,
            _ => Term::pair(self.id.clone(), Term::pair(self.source, self.target)).to_duplet(),
        }
    }

    /// The duplet as a mentioned term.
    #[must_use]
    pub fn to_term(&self) -> Term {
        if self.is_anonymous() {
            self.id.clone()
        } else {
            Term::Link(Arc::new(self.clone()))
        }
    }
}

/// Write a name the way Links Notation reads it back as exactly this text:
/// bare when that is safe, quoted (a quote inside is doubled) when it holds
/// whitespace, a parenthesis, a colon, a quote or a leading `#`, and as a
/// versioned literal when it is empty or holds a control character.
fn write_name(f: &mut fmt::Formatter<'_>, name: &str) -> fmt::Result {
    f.write_str(&links_notation::quote_reference(name))
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(n) => write_name(f, n),
            Self::Pair(..) => {
                let items: Vec<String> = self
                    .flatten_list()
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                write!(f, "({})", items.join(" "))
            }
            Self::Link(d) => write!(f, "({d})"),
        }
    }
}

impl fmt::Display for Duplet {
    /// Top-level, low-parentheses Links Notation: `id: source target`, and
    /// `id: source first second` when the target is the pair
    /// `(first second)`, so that a rule reads `r: rule premises conclusions`
    /// with its two parts apart. An anonymous duplet is written as the list
    /// that names it, so `((a b) c)` is the flat `(a b c)` the reader nests
    /// the same way.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_anonymous() {
            return write!(f, "{}", self.id);
        }
        match &self.target {
            Term::Pair(first, second) => {
                write!(f, "{}: {} {first} {second}", self.id, self.source)
            }
            target => write!(f, "{}: {} {target}", self.id, self.source),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_round_trip_shapes() {
        let d = Duplet::new(
            Term::name("rule"),
            Term::pair(
                Term::name("a"),
                Term::link(Term::name("x"), Term::name("y"), Term::name("x")),
            ),
            Term::name("b c"),
        );
        assert_eq!(d.to_string(), "rule: (a (x: y x)) 'b c'");
        assert_eq!(Duplet::point("type").to_string(), "type: type type");
        let anon = Term::pair(Term::name("a"), Term::name("b")).to_duplet();
        assert!(anon.is_anonymous());
        assert_eq!(anon.to_string(), "(a b)");
    }

    /// A description `(x (p o))` shows its property three times: in its id,
    /// as its target, and wherever the link is copied. It holds it once.
    #[test]
    fn a_copy_of_a_term_shares_its_parts() {
        let said = Term::pair(Term::name("p"), Term::name("a long object"));
        let described = Term::pair(Term::name("x"), said).to_duplet();
        let (Term::Pair(_, in_id), Term::Pair(property, object)) =
            (&described.id, &described.target)
        else {
            panic!("a description is a pair of a subject and a pair");
        };
        let Term::Pair(id_property, id_object) = &**in_id else {
            panic!("the id of a description ends in its property");
        };
        assert!(Arc::ptr_eq(property, id_property) && Arc::ptr_eq(object, id_object));
        let copy = described.clone();
        let (Term::Pair(_, copied), Term::Pair(_, original)) = (&copy.id, &described.id) else {
            panic!("a copy has the shape of what it copies");
        };
        assert!(Arc::ptr_eq(copied, original));
        assert_eq!(copy, described);
    }

    #[test]
    fn variables_and_groundness() {
        let v = Term::name("$x");
        assert!(v.is_variable());
        assert!(!v.is_ground());
        let d = Duplet::new(v, Term::name("a"), Term::name("b"));
        assert!(!d.is_ground());
        assert!(Duplet::point("a").is_ground());
    }

    #[test]
    fn compound_ids_are_normalised_to_lists() {
        let d = Duplet::new(
            Term::pair(Term::name("s"), Term::name("zero")),
            Term::name("nat"),
            Term::pair(Term::name("s"), Term::name("zero")),
        )
        .normalized();
        assert!(d.is_anonymous());
        // Written as the list that names it: `((s zero) (nat (s zero)))`.
        assert_eq!(d.to_string(), "(s zero (nat (s zero)))");
        assert_eq!(Duplet::point("a").normalized(), Duplet::point("a"));
    }

    #[test]
    fn flatten_and_depth() {
        let list = Term::pair(
            Term::pair(Term::name("a"), Term::name("b")),
            Term::name("c"),
        );
        let items: Vec<String> = list
            .flatten_list()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(items, ["a", "b", "c"]);
        assert_eq!(list.depth(), 2);
        assert_eq!(list.to_string(), "(a b c)");
        assert_eq!(list.head(), &Term::name("a"));
        let tail_nested = Term::pair(
            Term::name("a"),
            Term::pair(Term::name("b"), Term::name("c")),
        );
        assert_eq!(tail_nested.to_string(), "(a (b c))");
        assert_eq!(tail_nested.flatten_list().len(), 2);
    }
}
