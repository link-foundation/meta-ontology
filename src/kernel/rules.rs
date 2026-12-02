//! Rule interpretation with coinductive tabling.
//!
//! Inference rules are data (a definition that lists `rule r` and a shape
//! `(premises) (conclusions)`), and the kernel only knows how to match
//! premises and instantiate conclusions until a fixed point or a resource
//! bound is reached. It never hangs: cycles are tabled and open-ended term
//! growth is cut by the bound with an explicit `unknown` verdict.
//!
//! The words involved (the rule marker, the conjunction of premises, the
//! negation head, the context of derived facts and the default bounds) are
//! bindings of the network's [`Foundation`], not constants of this module.

use super::foundation::{role, Foundation};
use super::network::Network;
use super::pattern::{apply_duplet, Substitution};
use super::term::{Duplet, Term};

/// A rule: premises must all match, conclusions are then asserted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Rule name (the duplet id).
    pub name: Term,
    /// Patterns that must match.
    pub premises: Vec<Duplet>,
    /// Patterns instantiated and asserted when the premises match.
    pub conclusions: Vec<Duplet>,
}

/// Why a derivation stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// No rule produced a new fact: a fixed point was reached.
    FixedPoint,
    /// The fact or round bound was hit before a fixed point.
    Bound {
        /// Facts derived when the bound was hit.
        facts: usize,
        /// Rounds completed when the bound was hit.
        rounds: usize,
    },
}

/// One derived fact with its justification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The derived duplet.
    pub fact: Duplet,
    /// Rule that produced it.
    pub rule: Term,
    /// Premise instances the rule matched.
    pub premises: Vec<Duplet>,
}

/// Result of running rules to a fixed point.
#[derive(Clone, Debug)]
pub struct Derivation {
    /// Input facts plus derived facts (in the `derived` context of the
    /// foundation).
    pub network: Network,
    /// Derivation steps in order.
    pub steps: Vec<Step>,
    /// Rounds performed.
    pub rounds: usize,
    /// Conclusions dropped because they were deeper than the depth bound
    /// (open-ended term growth such as `(succ (succ ...))` is cut here).
    pub truncated: usize,
    /// Why the run stopped.
    pub stop: Stop,
}

/// Resource bounds that guarantee termination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// Maximum number of derived facts.
    pub max_facts: usize,
    /// Maximum number of rounds.
    pub max_rounds: usize,
    /// Maximum nesting depth of a derived term (cuts `succ (succ ...)`).
    pub max_depth: usize,
}

impl Bounds {
    /// The default bounds of a foundation.
    #[must_use]
    pub const fn of(foundation: &Foundation) -> Self {
        let [max_facts, max_rounds, max_depth] = foundation.bounds();
        Self {
            max_facts,
            max_rounds,
            max_depth,
        }
    }
}

impl Default for Bounds {
    /// The bounds of the default foundation.
    fn default() -> Self {
        Self::of(&Foundation::core())
    }
}

/// Flatten a premise or conclusion term into duplet patterns.
///
/// * a mentioned link `(x: a b)` is one pattern;
/// * `(and p1 p2 ...)` lists patterns explicitly (`and` being the
///   conjunction word of the foundation);
/// * a bare list whose elements are all mentioned links is a list;
/// * anything else, including `(not L)` and `(t x)`, is one pattern whose
///   id is its own structure.
#[must_use]
pub fn patterns_of(term: &Term, foundation: &Foundation) -> Vec<Duplet> {
    fn single(t: &Term) -> Duplet {
        match t {
            Term::Link(d) => (**d).clone(),
            _ => t.to_duplet(),
        }
    }
    match term {
        Term::Link(d) => vec![(**d).clone()],
        Term::Pair(..) => {
            let items = term.flatten_list();
            if items[0].as_name() == Some(foundation.word(role::CONJUNCTION)) {
                items[1..].iter().map(|t| single(t)).collect()
            } else if items.len() > 1 && items.iter().all(|t| matches!(t, Term::Link(_))) {
                items.into_iter().map(single).collect()
            } else {
                vec![term.to_duplet()]
            }
        }
        Term::Name(_) => vec![term.to_duplet()],
    }
}

/// Read a statement of rule shape, `(premises) (conclusions)`, into its
/// premise and conclusion patterns. A name alone has no such shape.
#[must_use]
pub fn statement_of(term: &Term, foundation: &Foundation) -> Option<(Vec<Duplet>, Vec<Duplet>)> {
    match term {
        Term::Pair(premises, conclusions) => Some((
            patterns_of(premises, foundation),
            patterns_of(conclusions, foundation),
        )),
        Term::Link(d) => Some((
            patterns_of(&d.source, foundation),
            patterns_of(&d.target, foundation),
        )),
        Term::Name(_) => None,
    }
}

/// A list of patterns as the text that reads back to it: one pattern as
/// itself, several under the foundation's conjunction word.
#[must_use]
pub fn patterns_text(patterns: &[Duplet], foundation: &Foundation) -> String {
    match patterns {
        [one] => one.to_term().to_string(),
        many => {
            let mut out = format!("({}", foundation.word(role::CONJUNCTION));
            for p in many {
                out.push(' ');
                out.push_str(&p.to_term().to_string());
            }
            out.push(')');
            out
        }
    }
}

/// The negation of a fact, as the duplet asserted by `(not (id: s t))`
/// (`not` being the negation word of the foundation).
#[must_use]
pub fn negation(d: &Duplet, foundation: &Foundation) -> Duplet {
    Term::pair(foundation.term(role::NEGATION), d.to_term()).to_duplet()
}

impl Network {
    /// Rules declared in the network: names `r` with `r: rule r` and shape
    /// facts `r: (premises) (conclusions)` whose two sides are compound
    /// terms. Rules without variables (ground implications) are allowed.
    #[must_use]
    pub fn rules(&self) -> Vec<Rule> {
        self.marked(&self.foundation().term(role::RULE))
    }

    /// Statements of rule shape carried by the names typed by `marker`:
    /// names `t` with `t: marker t` and a shape fact
    /// `t: (premises) (conclusions)`.
    ///
    /// With the foundation's rule word these are the rules that derive;
    /// with any other word (`theorem`, `lemma`, `conjecture`, ...) they are
    /// statements stored as data, to be checked by
    /// [`Derivation::entails`](super::rules::Derivation) and never applied.
    #[must_use]
    pub fn marked(&self, marker: &Term) -> Vec<Rule> {
        let foundation = self.foundation();
        let mut out = Vec::new();
        let names: Vec<Term> = self.instances_of(marker);
        for name in names {
            for f in self.with_id(&name) {
                if f.duplet.source == *marker && f.duplet.target == name {
                    continue;
                }
                let shaped = |t: &Term| matches!(t, Term::Pair(..) | Term::Link(_));
                if !shaped(&f.duplet.source) || !shaped(&f.duplet.target) {
                    continue;
                }
                out.push(Rule {
                    name: name.clone(),
                    premises: patterns_of(&f.duplet.source, foundation),
                    conclusions: patterns_of(&f.duplet.target, foundation),
                });
            }
        }
        out
    }

    /// Run `rules` forward to a fixed point within `bounds`. Derived facts
    /// go to the `derived` context of the foundation; the original facts
    /// are untouched.
    #[must_use]
    pub fn derive(&self, rules: &[Rule], bounds: Bounds) -> Derivation {
        let mut network = self.clone();
        let derived = self.foundation().word(role::DERIVED).to_owned();
        let mut steps: Vec<Step> = Vec::new();
        let mut rounds = 0;
        let mut since = 0;
        let mut truncated = 0;
        loop {
            if rounds >= bounds.max_rounds {
                return Derivation {
                    network,
                    rounds,
                    truncated,
                    stop: Stop::Bound {
                        facts: steps.len(),
                        rounds,
                    },
                    steps,
                };
            }
            rounds += 1;
            let mut added = 0;
            let round_start = network.len();
            for rule in rules {
                for subst in network.query_since(&rule.premises, since) {
                    for conclusion in &rule.conclusions {
                        let fact = apply_duplet(conclusion, &subst).normalized();
                        if !fact.is_ground() || network.contains(&fact) {
                            continue;
                        }
                        if fact.depth() > bounds.max_depth {
                            truncated += 1;
                            continue;
                        }
                        if steps.len() >= bounds.max_facts {
                            return Derivation {
                                network,
                                rounds,
                                truncated,
                                stop: Stop::Bound {
                                    facts: steps.len(),
                                    rounds,
                                },
                                steps,
                            };
                        }
                        let premises = rule
                            .premises
                            .iter()
                            .map(|p| apply_duplet(p, &subst))
                            .collect();
                        network.insert(fact.clone(), &derived);
                        steps.push(Step {
                            fact,
                            rule: rule.name.clone(),
                            premises,
                        });
                        added += 1;
                    }
                }
            }
            if added == 0 {
                return Derivation {
                    network,
                    steps,
                    rounds,
                    truncated,
                    stop: Stop::FixedPoint,
                };
            }
            since = round_start;
        }
    }

    /// Run the network's own rules to a fixed point.
    #[must_use]
    pub fn saturate(&self, bounds: Bounds) -> Derivation {
        let rules = self.rules();
        self.derive(&rules, bounds)
    }

    /// The default bounds of the network's foundation.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        Bounds::of(self.foundation())
    }
}

impl Derivation {
    /// Justification chain for `fact` (nearest steps first), cycle-safe.
    #[must_use]
    pub fn explain(&self, fact: &Duplet) -> Vec<&Step> {
        let mut out: Vec<&Step> = Vec::new();
        let mut queue = vec![fact.clone()];
        while let Some(cur) = queue.pop() {
            if let Some(step) = self.steps.iter().find(|s| s.fact == cur) {
                if out.iter().any(|s| s.fact == step.fact) {
                    continue;
                }
                out.push(step);
                queue.extend(step.premises.iter().cloned());
            }
        }
        out
    }

    /// True when `fact` holds after derivation (asserted or derived).
    #[must_use]
    pub fn holds(&self, fact: &Duplet) -> bool {
        self.network.contains(fact)
    }

    /// Substitutions (if any) under which `pattern` holds after derivation.
    #[must_use]
    pub fn solutions(&self, pattern: &Duplet) -> Vec<Substitution> {
        self.network.matches(pattern, &Substitution::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(text: &str) -> Network {
        Network::from_lino("t", text).unwrap()
    }

    #[test]
    fn transitivity_rule_reaches_fixed_point_on_cycles() {
        let n = net(
            "rdfs9:\n  and\n    rule rdfs9\n    (($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\nc: a c\n",
        );
        let d = n.saturate(Bounds::default());
        assert_eq!(d.stop, Stop::FixedPoint);
        assert!(d.holds(&Duplet::new(
            Term::name("a"),
            Term::name("c"),
            Term::name("a")
        )));
        assert!(d.holds(&Duplet::new(
            Term::name("a"),
            Term::name("a"),
            Term::name("a")
        )));
        let chain = d.explain(&Duplet::new(
            Term::name("a"),
            Term::name("c"),
            Term::name("a"),
        ));
        assert_ne!(chain.len(), 0);
    }

    #[test]
    fn unbounded_growth_stops_at_bound() {
        let n = net("succ:\n  and\n    rule succ\n    (nat $n) (nat (s $n))\n(nat zero)\n");
        let d = n.saturate(Bounds {
            max_facts: 5,
            max_rounds: 64,
            max_depth: 64,
        });
        assert!(matches!(d.stop, Stop::Bound { .. }));
        assert_eq!(d.steps.len(), 5);
        let shallow = n.saturate(Bounds::default());
        assert_eq!(shallow.stop, Stop::FixedPoint);
        assert_eq!(shallow.steps.len(), Bounds::default().max_depth - 1);
    }

    #[test]
    fn negative_premises_and_conclusions() {
        let n =
            net("r:\n  and\n    rule r\n    ($x: dead $x) (not ($x: alive $x))\nbob: dead bob\n");
        let d = n.saturate(Bounds::default());
        let alive = Duplet::new(Term::name("bob"), Term::name("alive"), Term::name("bob"));
        let core = Foundation::core();
        assert!(d.holds(&negation(&alive, &core)));
        let patterns = patterns_of(
            &Term::pair(
                Term::name("not"),
                Term::link(Term::name("$x"), Term::name("alive"), Term::name("$x")),
            ),
            &core,
        );
        assert_eq!(patterns.len(), 1);
        let listed = patterns_of(
            &Term::pair(
                Term::pair(
                    Term::name("and"),
                    Term::link(Term::name("$x"), Term::name("a"), Term::name("$x")),
                ),
                Term::pair(Term::name("nat"), Term::name("$n")),
            ),
            &core,
        );
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[1].source, Term::name("nat"));
        assert_ne!(d.solutions(&patterns[0]).len(), 0);
    }
}
