//! Associative pattern matching: the second frozen kernel capability.
//!
//! A pattern is a duplet whose positions may contain variables (`$x`) or
//! nested patterns. Matching binds variables by structure only; the kernel
//! has no idea what `type`, `rule` or `not` mean until data says so.

use std::collections::{BTreeMap, BTreeSet};

use super::network::{property_of, Fact, Network};
use super::term::{Duplet, Term};

/// Variable bindings produced by matching.
pub type Substitution = BTreeMap<String, Term>;

/// Match `pattern` against the ground `term`, extending `subst`.
pub fn unify(pattern: &Term, term: &Term, subst: &mut Substitution) -> bool {
    match (pattern, term) {
        (Term::Name(v), _) if v.starts_with('$') => {
            if let Some(bound) = subst.get(&**v) {
                return bound == term;
            }
            subst.insert(v.to_string(), term.clone());
            true
        }
        (Term::Name(a), Term::Name(b)) => a == b,
        (Term::Pair(a1, b1), Term::Pair(a2, b2)) => unify(a1, a2, subst) && unify(b1, b2, subst),
        (Term::Link(p), Term::Link(d)) => unify_duplet(p, d, subst),
        // An anonymous link is the pair of its source and target, so a link
        // pattern meets it nested exactly as it meets it as a fact.
        (Term::Link(p), Term::Pair(..)) => unify_duplet(p, &term.to_duplet(), subst),
        _ => false,
    }
}

/// Match a duplet pattern against a ground duplet, extending `subst`.
pub fn unify_duplet(pattern: &Duplet, duplet: &Duplet, subst: &mut Substitution) -> bool {
    unify(&pattern.id, &duplet.id, subst)
        && unify(&pattern.source, &duplet.source, subst)
        && unify(&pattern.target, &duplet.target, subst)
}

/// Apply bindings to a term; unbound variables stay as they are.
#[must_use]
pub fn apply(term: &Term, subst: &Substitution) -> Term {
    match term {
        Term::Name(v) if v.starts_with('$') => {
            subst.get(&**v).cloned().unwrap_or_else(|| term.clone())
        }
        Term::Name(_) => term.clone(),
        Term::Pair(a, b) => Term::pair(apply(a, subst), apply(b, subst)),
        // `to_term` gives a link bound to its own structure back as the
        // anonymous pair, the one spelling such a link has.
        Term::Link(d) => apply_duplet(d, subst).to_term(),
    }
}

/// Apply bindings to every position of a duplet.
#[must_use]
pub fn apply_duplet(d: &Duplet, subst: &Substitution) -> Duplet {
    Duplet::new(
        apply(&d.id, subst),
        apply(&d.source, subst),
        apply(&d.target, subst),
    )
}

impl Network {
    /// Candidate facts for a pattern, using whichever position is ground.
    /// A description pattern with an unknown subject, `($s (p $o))`, is
    /// found by the first word of its property.
    fn candidates<'a>(&'a self, pattern: &'a Duplet) -> Box<dyn Iterator<Item = &'a Fact> + 'a> {
        if pattern.id.is_ground() {
            Box::new(self.with_id(&pattern.id))
        } else if pattern.id.head().is_ground() && !matches!(pattern.id, Term::Link(_)) {
            Box::new(self.with_head(pattern.id.head()))
        } else if pattern.source.is_ground() {
            Box::new(self.with_source(&pattern.source))
        } else if pattern.target.is_ground() {
            Box::new(self.with_target(&pattern.target))
        } else if let Some(property) = property_of(pattern).filter(|p| p.is_ground()) {
            Box::new(self.with_property(property))
        } else {
            Box::new(self.facts().iter())
        }
    }

    /// All substitutions under which `pattern` matches an asserted fact,
    /// starting from `seed` bindings. Results are deterministic (fact order).
    #[must_use]
    pub fn matches(&self, pattern: &Duplet, seed: &Substitution) -> Vec<Substitution> {
        self.matches_since(pattern, seed, 0)
    }

    /// Like [`Self::matches`], but only facts whose serial is at least
    /// `since` are considered (the delta of a semi-naive round).
    #[must_use]
    pub fn matches_since(
        &self,
        pattern: &Duplet,
        seed: &Substitution,
        since: usize,
    ) -> Vec<Substitution> {
        let grounded = apply_duplet(pattern, seed);
        let mut out = Vec::new();
        for fact in self.candidates(&grounded) {
            if fact.serial < since {
                continue;
            }
            let mut s = seed.clone();
            if unify_duplet(&grounded, &fact.duplet, &mut s) {
                out.push(s);
            }
        }
        out
    }

    /// Conjunctive query: every substitution satisfying all patterns.
    #[must_use]
    pub fn query(&self, patterns: &[Duplet]) -> Vec<Substitution> {
        self.join(patterns, None, 0).into_iter().collect()
    }

    /// Semi-naive conjunctive query: every substitution satisfying all
    /// patterns in which at least one pattern matched a fact with serial
    /// `since` or later. With `since == 0` this is [`Self::query`].
    #[must_use]
    pub fn query_since(&self, patterns: &[Duplet], since: usize) -> Vec<Substitution> {
        if since == 0 {
            return self.query(patterns);
        }
        let mut out = BTreeSet::new();
        for delta in 0..patterns.len() {
            out.extend(self.join(patterns, Some(delta), since));
        }
        out.into_iter().collect()
    }

    fn join(
        &self,
        patterns: &[Duplet],
        delta: Option<usize>,
        since: usize,
    ) -> BTreeSet<Substitution> {
        let mut frontier: BTreeSet<Substitution> = BTreeSet::new();
        frontier.insert(Substitution::new());
        for (i, p) in patterns.iter().enumerate() {
            let min = if delta == Some(i) { since } else { 0 };
            let mut next = BTreeSet::new();
            for s in &frontier {
                next.extend(self.matches_since(p, s, min));
            }
            frontier = next;
            if frontier.is_empty() {
                break;
            }
        }
        frontier
    }

    /// Facts matching a single pattern.
    #[must_use]
    pub fn select<'a>(&'a self, pattern: &'a Duplet) -> Vec<&'a Fact> {
        self.candidates(pattern)
            .filter(|f| unify_duplet(pattern, &f.duplet, &mut Substitution::new()))
            .collect()
    }

    /// Direct types of a term: the `t` of its definition `(x: t x)`, and
    /// the `u` of every description `(x (u x))`, which is how an additional
    /// parent is written under the link:
    ///
    /// ```lino
    /// child: parent-a child
    ///   parent-b child
    /// ```
    ///
    /// Both lines have the shape `type child`; the first defines `child`,
    /// the second describes it (native multiple inheritance).
    #[must_use]
    pub fn types_of(&self, x: &Term) -> Vec<Term> {
        let mut out: Vec<Term> = Vec::new();
        for f in self.with_id(x) {
            if &f.duplet.target == x && !out.contains(&f.duplet.source) {
                out.push(f.duplet.source.clone());
            }
        }
        for f in self.with_source(x) {
            if let Some(t) = parent_in(&f.duplet) {
                if !out.contains(t) {
                    out.push(t.clone());
                }
            }
        }
        out
    }

    /// Direct instances or subtypes of `t`: every `x` defined `(x: t x)` or
    /// described `(x (t x))`.
    #[must_use]
    pub fn instances_of(&self, t: &Term) -> Vec<Term> {
        let mut out: Vec<Term> = Vec::new();
        for f in self.with_source(t) {
            if f.duplet.id == f.duplet.target && !out.contains(&f.duplet.target) {
                out.push(f.duplet.target.clone());
            }
        }
        for f in self.with_property(t.head()) {
            if parent_in(&f.duplet) == Some(t) && !out.contains(&f.duplet.source) {
                out.push(f.duplet.source.clone());
            }
        }
        out
    }

    /// Transitive closure of [`Self::types_of`], cycle-safe (a visited set
    /// makes `type: type type` and mutual definitions terminate). The result
    /// includes `x` itself only when it is its own type.
    #[must_use]
    pub fn supertypes(&self, x: &Term) -> Vec<Term> {
        let mut seen: Vec<Term> = Vec::new();
        let mut stack = vec![x.clone()];
        while let Some(cur) = stack.pop() {
            for t in self.types_of(&cur) {
                if !seen.contains(&t) {
                    seen.push(t.clone());
                    stack.push(t);
                }
            }
        }
        seen.sort();
        seen
    }

    /// Is `x` of type `t`, directly or through the cycle-safe closure?
    #[must_use]
    pub fn is_a(&self, x: &Term, t: &Term) -> bool {
        self.supertypes(x).contains(t)
    }

    /// Associative (pattern) typing: `x` conforms to a pattern type `t`
    /// when `t` is defined `t: pattern shape` and the shape matches a
    /// duplet named `x`, or `x` itself when it is a mentioned link or an
    /// anonymous pair. A shape is a mentioned link `($x: $y $x)` or an
    /// anonymous pair `(and $p $q)`. Declared types fall back to
    /// [`Self::is_a`].
    #[must_use]
    pub fn conforms(&self, x: &Term, t: &Term) -> bool {
        if self.is_a(x, t) {
            return true;
        }
        let pattern = self.foundation().term(super::foundation::role::PATTERN);
        let subjects: Vec<Duplet> = match x {
            Term::Link(d) => vec![(**d).clone()],
            Term::Pair(..) => vec![x.to_duplet()],
            Term::Name(_) => self.with_id(x).map(|f| f.duplet.clone()).collect(),
        };
        for shape in self.with_id(t) {
            if shape.duplet.source != pattern {
                continue;
            }
            let p = match &shape.duplet.target {
                Term::Link(p) => (**p).clone(),
                Term::Pair(..) => shape.duplet.target.to_duplet(),
                Term::Name(_) => continue,
            };
            if subjects
                .iter()
                .any(|d| unify_duplet(&p, d, &mut Substitution::new()))
            {
                return true;
            }
        }
        false
    }
}

/// The additional parent a description states: `u` in `(x (u x))`.
///
/// The parent is a name. A property of several words that happens to end
/// with the name of its subject, `(x (label a x))`, is the same pair as
/// `(x ((label a) x))`, because lists nest to the left; it is a property,
/// not a parent.
fn parent_in(d: &Duplet) -> Option<&Term> {
    match &d.target {
        Term::Pair(u, x) if d.is_anonymous() && **x == d.source && u.as_name().is_some() => Some(u),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(text: &str) -> Network {
        Network::from_lino("t", text).unwrap()
    }

    #[test]
    fn unification_binds_consistently() {
        let p = Duplet::new(Term::name("$x"), Term::name("$c"), Term::name("$x"));
        let mut s = Substitution::new();
        assert!(unify_duplet(
            &p,
            &Duplet::new(Term::name("a"), Term::name("t"), Term::name("a")),
            &mut s
        ));
        assert_eq!(s["$x"], Term::name("a"));
        let mut s2 = Substitution::new();
        assert!(!unify_duplet(
            &p,
            &Duplet::new(Term::name("a"), Term::name("t"), Term::name("b")),
            &mut s2
        ));
    }

    #[test]
    fn a_link_pattern_meets_an_anonymous_link_nested() {
        // `(flies b)` is the link whose id is its own structure; nested
        // under `not` it is that same pair, and `($i: $s $t)` meets it.
        let n = net("a: bird a\n(flies b)\n(not (flies b))\n(not (a: bird a))\n");
        let parse = |text| crate::kernel::network::parse_duplet(text).unwrap();
        let both = [parse("$i: $s $t"), parse("not ($i: $s $t)")];
        let found = n.query(&both);
        assert_eq!(found.len(), 2);
        let ids: Vec<String> = found.iter().map(|s| s["$i"].to_string()).collect();
        assert!(ids.contains(&"a".to_owned()));
        assert!(ids.contains(&"(flies b)".to_owned()));
        // Substituting gives the anonymous link back in its one spelling.
        let anonymous = found.iter().find(|s| s["$i"] != Term::name("a")).unwrap();
        assert_eq!(
            apply_duplet(&both[1], anonymous).to_string(),
            "(not (flies b))"
        );
    }

    #[test]
    fn conjunctive_query_joins_on_shared_variables() {
        let n = net("a: t a\nb: a b\nt: type t\n");
        let patterns = [
            Duplet::new(Term::name("$x"), Term::name("$c"), Term::name("$x")),
            Duplet::new(Term::name("$c"), Term::name("$d"), Term::name("$c")),
        ];
        let results = n.query(&patterns);
        let pairs: Vec<(String, String)> = results
            .iter()
            .map(|s| (s["$x"].to_string(), s["$d"].to_string()))
            .collect();
        assert!(pairs.contains(&("b".into(), "t".into())));
        assert!(pairs.contains(&("a".into(), "type".into())));
    }

    #[test]
    fn multiple_inheritance_and_cyclic_closure() {
        // The main parent is the definition; a further parent describes
        // the link. The issue's two-definition form reads the same way.
        let n = net(
            "type: type type\nconcept: type concept\nchild: parent-a child\n  parent-b child\n  label a child\nparent-a: concept parent-a\nparent-b: concept parent-b\n",
        );
        let child = Term::name("child");
        assert_eq!(n.types_of(&child).len(), 2);
        let twice = net("child:\n  and\n    parent-a child\n    parent-b child\n");
        assert_eq!(twice.types_of(&child), n.types_of(&child));
        assert_eq!(
            n.instances_of(&Term::name("parent-b")),
            twice.instances_of(&Term::name("parent-b"))
        );
        let sup = n.supertypes(&child);
        assert!(sup.contains(&Term::name("type")));
        assert!(n.is_a(&child, &Term::name("concept")));
        assert!(n.is_a(&Term::name("type"), &Term::name("type")));
        assert_eq!(n.instances_of(&Term::name("concept")).len(), 2);
    }

    #[test]
    fn pattern_types_match_by_shape() {
        let n = net("self-loop: pattern ($x: $y $x)\nq: t q\nz: a b\n");
        assert!(n.conforms(&Term::name("q"), &Term::name("self-loop")));
        assert!(!n.conforms(&Term::name("z"), &Term::name("self-loop")));
    }
}
