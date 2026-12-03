//! Deterministic, provenance-preserving merge with context isolation.
//!
//! Merging is not a kernel primitive: the kernel only stores duplets with
//! contexts. This module applies a *merge policy* that is itself data, the
//! description of two words:
//!
//! ```lino
//! exclusive
//!   zfc.regularity afa.anti-foundation
//! functional
//!   capital
//! ```
//!
//! `(exclusive (a b))` says the names `a` and `b` cannot be defined in one
//! context; `(functional p)` says a link may be described by `p` with one
//! value only. Conflicting facts are kept, not dropped: they are isolated
//! under namespace-scoped names (`zfc.regularity` of the context
//! `theories.zfc` becomes `theories.zfc.zfc.regularity` wherever that
//! context says the name; a description that conflicts gets its property
//! prefixed, `(france (a.capital paris))`, and what describes that
//! description follows it), and every output fact records which input it
//! came from.
//!
//! The records are descriptions too: `((fact) (provenance context))`
//! describes the fact itself, `(name (isolated context))` an isolated name
//! and `(left (conflict right))` one side of a conflict.
//!
//! The policy words (`exclusive`, `functional`) and the record words
//! (`provenance`, `isolated`, `conflict`) are bindings of the foundation.
//! Conflicts are found through an index from names to facts, so merging
//! large imported ontologies costs time proportional to their size plus the
//! number of conflicts, not to the square of their size.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::foundation::{role, Foundation};
use super::network::{property_of, Network};
use super::term::{Duplet, Term};
use super::KernelError;

/// A merge policy extracted from a network.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    /// Pairs of names that must not be defined in one context.
    pub exclusive: Vec<(String, String)>,
    /// Properties that describe a link with one value only.
    pub functional: Vec<String>,
}

/// A conflict found while merging.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    /// Why the facts conflict (`exclusive` or `functional`).
    pub kind: String,
    /// Isolated fact and its context.
    pub left: (Duplet, String),
    /// The fact it conflicted with and its context.
    pub right: (Duplet, String),
}

/// Result of a merge.
#[derive(Clone, Debug)]
pub struct Merged {
    /// The merged network: shared facts keep their names, isolated facts
    /// are namespaced by context, provenance facts record the origin.
    pub network: Network,
    /// Detected conflicts in deterministic order.
    pub conflicts: Vec<Conflict>,
    /// Facts that were isolated (name, context).
    pub isolated: Vec<(Duplet, String)>,
}

impl Policy {
    /// Read the descriptions `(exclusive (a b))` and `(functional p)` (the
    /// two words come from the network's foundation). The definitions of
    /// the two words are vocabulary, not policy.
    #[must_use]
    pub fn from_network(net: &Network) -> Self {
        let mut policy = Self::default();
        let foundation = net.foundation();
        for f in net.with_source(&foundation.term(role::EXCLUSIVE)) {
            if !f.duplet.is_anonymous() {
                continue;
            }
            if let Term::Pair(a, b) = &f.duplet.target {
                if let (Term::Name(a), Term::Name(b)) = (a.as_ref(), b.as_ref()) {
                    policy.exclusive.push((a.to_string(), b.to_string()));
                }
            }
        }
        for f in net.with_source(&foundation.term(role::FUNCTIONAL)) {
            if let (true, Term::Name(p)) = (f.duplet.is_anonymous(), &f.duplet.target) {
                policy.functional.push(p.to_string());
            }
        }
        policy
    }

    /// Read a policy somebody wrote, refusing one written as a definition:
    /// `exclusive: a b` defines the word `exclusive` as the link from `a`
    /// to `b` and would be read as no policy at all. A policy describes the
    /// word (`exclusive` with `a b` indented under it); the only definition
    /// of the word a policy document may carry is its typing
    /// (`exclusive: role.word exclusive`).
    ///
    /// # Errors
    ///
    /// Names the definition that was meant as a description.
    pub fn read(net: &Network) -> Result<Self, KernelError> {
        let foundation = net.foundation();
        for role in [role::EXCLUSIVE, role::FUNCTIONAL] {
            let word = foundation.term(role);
            let defined = net
                .with_id(&word)
                .map(|f| &f.duplet)
                .find(|d| d.target != word)
                .cloned();
            if let Some(d) = defined {
                return Err(KernelError::Invalid(format!(
                    "`{d}` defines the policy word `{word}`, so it states no policy: a policy \
                     describes the word, as `{word}` with `{} {}` indented under it",
                    d.source, d.target
                )));
            }
        }
        Ok(Self::from_network(net))
    }

    /// True when `d` can take part in a conflict under this policy: a
    /// description by a functional property, or the definition of a name of
    /// an exclusive pair. Only these facts are needed to plan a merge.
    #[must_use]
    pub fn concerns(&self, d: &Duplet) -> bool {
        if let Some(Term::Name(p)) = property_of(d) {
            return self.functional.iter().any(|f| **f == **p);
        }
        match &d.id {
            Term::Name(n) => self.exclusive.iter().any(|(a, b)| **a == **n || **b == **n),
            _ => false,
        }
    }

    /// Pairs of conflicting facts, as indexes into `facts` (larger index
    /// first) with the kind of the conflict, in the order the facts were
    /// given. Facts of one context never conflict with each other.
    ///
    /// An exclusive pair conflicts between the definitions of its two
    /// names; a functional property between two descriptions of one link
    /// that give it different values.
    fn conflicts(&self, facts: &[(&Duplet, &str)]) -> BTreeMap<(usize, usize), &'static str> {
        let functional: BTreeSet<&str> = self.functional.iter().map(String::as_str).collect();
        let exclusive: BTreeSet<&str> = self
            .exclusive
            .iter()
            .flat_map(|(a, b)| [a.as_str(), b.as_str()])
            .collect();
        let mut defined: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        let mut described: BTreeMap<(&str, &Term), Vec<usize>> = BTreeMap::new();
        for (k, (d, _)) in facts.iter().enumerate() {
            if let Some(Term::Name(p)) = property_of(d) {
                if functional.contains(&**p) {
                    described.entry((&**p, &d.source)).or_default().push(k);
                }
            } else if let Term::Name(n) = &d.id {
                if exclusive.contains(&**n) {
                    defined.entry(&**n).or_default().push(k);
                }
            }
        }
        let mut found: BTreeMap<(usize, usize), &'static str> = BTreeMap::new();
        for group in described.values() {
            for (n, &i) in group.iter().enumerate() {
                for &j in &group[..n] {
                    if facts[i].1 != facts[j].1 && facts[i].0.target != facts[j].0.target {
                        found.insert((i, j), role::FUNCTIONAL);
                    }
                }
            }
        }
        let none: Vec<usize> = Vec::new();
        for (a, b) in &self.exclusive {
            let left = defined.get(a.as_str()).unwrap_or(&none);
            let right = defined.get(b.as_str()).unwrap_or(&none);
            for &i in left {
                for &j in right {
                    if i != j && facts[i].1 != facts[j].1 {
                        found.insert((i.max(j), i.min(j)), role::EXCLUSIVE);
                    }
                }
            }
        }
        found
    }
}

/// The name a description is about, when it is about a name: `x` in
/// `(x (p o))` and in `(x p)`.
fn subject_name(d: &Duplet) -> Option<&str> {
    if d.is_anonymous() {
        d.source.as_name()
    } else {
        None
    }
}

/// The same term with its first word prefixed by the context.
fn isolate_head(t: &Term, context: &str) -> Term {
    match t {
        Term::Name(n) => Term::name(format!("{context}.{n}")),
        Term::Pair(a, b) => Term::pair(isolate_head(a, context), (**b).clone()),
        Term::Link(_) => t.clone(),
    }
}

/// The name under which one side of a conflict is isolated: the defined
/// name, or the property of a description, prefixed by the context.
fn isolated_name(d: &Duplet, context: &str) -> Term {
    let word = property_of(d).unwrap_or(&d.id);
    isolate_head(word, context)
}

/// What isolation changes in the facts of one context: the names it
/// renames, and the descriptions whose property it prefixes.
///
/// A link is referred to by what it is, so a fact that mentions an isolated
/// link has to say it the new way too: the description of a description,
/// `((bob (age 5)) (since 2020))`, would otherwise stay on a link the
/// merged network no longer has.
#[derive(Clone, Debug, Default)]
struct Isolation {
    names: BTreeSet<String>,
    described: BTreeSet<Term>,
}

impl Isolation {
    fn term(&self, t: &Term, context: &str) -> Term {
        match t {
            Term::Name(n) if self.names.contains(&**n) => Term::name(format!("{context}.{n}")),
            Term::Name(_) => t.clone(),
            Term::Pair(a, b) => {
                let target = self.term(b, context);
                let target = if self.described.contains(t) {
                    isolate_head(&target, context)
                } else {
                    target
                };
                Term::pair(self.term(a, context), target)
            }
            Term::Link(d) => Term::Link(Arc::new(self.duplet(d, context))),
        }
    }

    fn duplet(&self, d: &Duplet, context: &str) -> Duplet {
        if d.is_anonymous() {
            return self.term(&d.id, context).to_duplet();
        }
        Duplet::new(
            self.term(&d.id, context),
            self.term(&d.source, context),
            self.term(&d.target, context),
        )
    }
}

/// What a merge decides before it writes a fact: the conflicts, and what
/// each context isolates because of them.
///
/// A plan needs only the facts a policy [concerns](Policy::concerns), in
/// the order of the merge, so a merge too large for memory can plan from
/// them and then [apply](Plan::apply) the plan to one input at a time.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// The conflicts, in the order of the facts.
    pub conflicts: Vec<Conflict>,
    isolation: BTreeMap<String, Isolation>,
}

impl Plan {
    /// Plan the merge of `facts` (each with the name of its input, in the
    /// order of the merge) under `policy`. Facts the policy does not
    /// concern may be left out: they never conflict.
    #[must_use]
    pub fn new(policy: &Policy, facts: &[(&Duplet, &str)]) -> Self {
        let mut plan = Self::default();
        // A conflicting description is isolated by its property; a
        // conflicting definition isolates its name in the whole context it
        // was defined in.
        for ((i, j), kind) in policy.conflicts(facts) {
            for k in [i, j] {
                let (d, ctx) = facts[k];
                let changes = plan.isolation.entry(ctx.to_owned()).or_default();
                match d.id.as_name() {
                    Some(n) if kind == role::EXCLUSIVE => {
                        changes.names.insert(n.to_owned());
                    }
                    _ => {
                        changes.described.insert(d.id.clone());
                    }
                }
            }
            plan.conflicts.push(Conflict {
                kind: kind.to_owned(),
                left: (facts[i].0.clone(), facts[i].1.to_owned()),
                right: (facts[j].0.clone(), facts[j].1.to_owned()),
            });
        }
        plan
    }

    /// The fact `d` of the input `context` as the merge writes it, and the
    /// isolated name it records, if any.
    #[must_use]
    pub fn apply(&self, d: &Duplet, context: &str) -> (Duplet, Option<Term>) {
        let Some(changes) = self.isolation.get(context) else {
            return (d.clone(), None);
        };
        let duplet = changes.duplet(d, context);
        let renamed =
            d.id.as_name()
                .or_else(|| subject_name(d))
                .filter(|n| changes.names.contains(*n));
        let name = renamed.map_or_else(
            || {
                changes
                    .described
                    .contains(&d.id)
                    .then(|| isolated_name(d, context))
            },
            |n| Some(Term::name(format!("{context}.{n}"))),
        );
        (duplet, name)
    }

    /// The records a merge adds under `foundation`: the provenance of every
    /// written fact (given in order), then every isolated name, then every
    /// conflict. Each record is a description, `((fact) (provenance
    /// context))`, `(name (isolated context))`, `(left (conflict right))`.
    pub fn records<'a>(
        &'a self,
        foundation: &'a Foundation,
        isolated_names: &'a [(Term, String)],
    ) -> impl Iterator<Item = Duplet> + 'a {
        let names = isolated_names
            .iter()
            .map(|(name, ctx)| record(foundation, name.clone(), role::ISOLATED, ctx));
        let conflicts = self.conflicts.iter().map(|c| {
            Term::pair(
                isolated_name(&c.left.0, &c.left.1),
                Term::pair(
                    foundation.term(role::CONFLICT),
                    isolated_name(&c.right.0, &c.right.1),
                ),
            )
            .to_duplet()
        });
        names.chain(conflicts)
    }
}

/// The record `(subject (word context))` of the role `word`.
fn record(foundation: &Foundation, subject: Term, word: &str, context: &str) -> Duplet {
    Term::pair(
        subject,
        Term::pair(foundation.term(word), Term::name(context)),
    )
    .to_duplet()
}

/// The record that the written fact `d` came from the input `context`.
#[must_use]
pub fn provenance(foundation: &Foundation, d: &Duplet, context: &str) -> Duplet {
    record(foundation, d.to_term(), role::PROVENANCE, context)
}

/// Merge `inputs` (in order) under `policy`. Deterministic: same inputs,
/// same order, same output. The merged network keeps the foundation of the
/// first input (the default one when there is no input).
#[must_use]
pub fn merge(inputs: &[(String, Network)], policy: &Policy) -> Merged {
    let foundation = inputs
        .first()
        .map_or_else(Foundation::core, |(_, net)| net.foundation_handle());
    let facts = || {
        inputs
            .iter()
            .flat_map(|(name, net)| net.facts().iter().map(move |f| (&f.duplet, name.as_str())))
    };
    let concerned: Vec<(&Duplet, &str)> = facts().filter(|(d, _)| policy.concerns(d)).collect();
    let plan = Plan::new(policy, &concerned);
    let records = foundation.word(role::PROVENANCE).to_owned();
    let mut network = Network::with_foundation(foundation.clone());
    let mut isolated = Vec::new();
    let mut isolated_names: Vec<(Term, String)> = Vec::new();
    let mut provenance_of: Vec<(Duplet, &str)> = Vec::new();
    let merged_name = inputs
        .iter()
        .map(|(n, _)| n.as_str())
        .collect::<Vec<_>>()
        .join("+");
    for (d, ctx) in facts() {
        let (duplet, name) = plan.apply(d, ctx);
        if let Some(name) = name {
            if !isolated_names.iter().any(|(t, c)| *t == name && c == ctx) {
                isolated_names.push((name, ctx.to_owned()));
            }
        }
        if duplet != *d {
            isolated.push((duplet.clone(), ctx.to_owned()));
        }
        network.insert(duplet.clone(), &merged_name);
        provenance_of.push((duplet, ctx));
    }
    for (d, ctx) in provenance_of {
        network.insert(provenance(&foundation, &d, ctx), &records);
    }
    for d in plan.records(&foundation, &isolated_names) {
        network.insert(d, &records);
    }
    Merged {
        network,
        conflicts: plan.conflicts,
        isolated,
    }
}

/// Group the contexts of a merged network's provenance: context to facts.
#[must_use]
pub fn provenance_index(net: &Network) -> BTreeMap<String, Vec<Duplet>> {
    let word = net.foundation().term(role::PROVENANCE);
    let mut out: BTreeMap<String, Vec<Duplet>> = BTreeMap::new();
    for f in net.with_property(&word) {
        if let Term::Pair(_, ctx) = &f.duplet.target {
            if let Term::Name(ctx) = ctx.as_ref() {
                out.entry(ctx.to_string())
                    .or_default()
                    .push(f.duplet.source.to_duplet());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::network::{lint, parse_duplet};

    fn inputs() -> Vec<(String, Network)> {
        vec![
            (
                "zfc".into(),
                Network::from_lino("zfc", "set: type set\nfoundation: axiom foundation\nextensionality: axiom extensionality\n").unwrap(),
            ),
            (
                "afa".into(),
                Network::from_lino("afa", "set: type set\nanti-foundation: axiom anti-foundation\nextensionality: axiom extensionality\n").unwrap(),
            ),
        ]
    }

    #[test]
    fn isolates_exclusive_axioms_and_keeps_provenance() {
        let policy = Policy::from_network(
            &Network::from_lino("p", "exclusive\n  foundation anti-foundation\n").unwrap(),
        );
        let m = merge(&inputs(), &policy);
        assert_eq!(m.conflicts.len(), 1);
        assert_eq!(m.conflicts[0].kind, "exclusive");
        let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
        assert!(has("zfc.foundation: axiom zfc.foundation"));
        assert!(has("afa.anti-foundation: axiom afa.anti-foundation"));
        assert!(has("set: type set"));
        assert!(has("((set: type set)) (provenance zfc)"));
        assert!(has("((set: type set)) (provenance afa)"));
        assert!(has("zfc.foundation (isolated zfc)"));
        assert!(has("afa.anti-foundation (conflict zfc.foundation)"));
        assert!(!has("foundation: axiom foundation"));
        // One definition per name in the serialised result.
        let lino = m.network.to_lino();
        assert_eq!(lint("merged", &lino).unwrap(), Vec::new());
        assert_eq!(
            Network::from_lino("merged", &lino).unwrap().duplets(),
            m.network.duplets()
        );
        let idx = provenance_index(&m.network);
        assert_eq!(idx["zfc"].len(), 3);
        assert_eq!(idx["afa"].len(), 3);
    }

    #[test]
    fn a_policy_written_as_a_definition_is_refused() {
        let described = "exclusive: role.word exclusive\nexclusive\n  a b\nfunctional\n  p\n";
        let policy = Policy::read(&Network::from_lino("policy", described).unwrap()).unwrap();
        assert_eq!(policy.exclusive, [("a".to_owned(), "b".to_owned())]);
        assert_eq!(policy.functional, ["p"]);
        for (defined, word, body) in [
            ("exclusive: a b\n", "exclusive", "a b"),
            ("functional: p q\n", "functional", "p q"),
        ] {
            let net = Network::from_lino("policy", defined).unwrap();
            // Read loosely it is no policy at all, which is why it is refused.
            assert_eq!(Policy::from_network(&net), Policy::default());
            let error = Policy::read(&net).unwrap_err().to_string();
            assert!(
                error.contains(&format!("defines the policy word `{word}`")),
                "{error}"
            );
            assert!(
                error.contains(&format!("`{word}` with `{body}` indented under it")),
                "{error}"
            );
        }
    }

    #[test]
    fn deterministic_and_functional_conflicts() {
        let policy =
            Policy::from_network(&Network::from_lino("p", "functional\n  capital\n").unwrap());
        let a = (
            "a".to_owned(),
            Network::from_lino("a", "france\n  capital paris\n").unwrap(),
        );
        let b = (
            "b".to_owned(),
            Network::from_lino("b", "france\n  capital lyon\nspain\n  capital madrid\n").unwrap(),
        );
        let m1 = merge(&[a.clone(), b.clone()], &policy);
        let m2 = merge(&[a, b], &policy);
        assert_eq!(m1.network.to_lino(), m2.network.to_lino());
        assert_eq!(m1.conflicts.len(), 1);
        assert_eq!(m1.conflicts[0].kind, "functional");
        let has = |text: &str| m1.network.contains(&parse_duplet(text).unwrap());
        assert!(has("france (a.capital paris)"));
        assert!(has("france (b.capital lyon)"));
        assert!(has("spain (capital madrid)"));
        let none = merge(&inputs(), &Policy::default());
        assert_eq!(none.conflicts, Vec::new());
        assert_eq!(none.network.contexts(), ["zfc+afa", "provenance"]);
    }

    /// What describes an isolated link follows it: the description of a
    /// description, and every other mention the context makes of the name.
    #[test]
    fn what_describes_an_isolated_link_follows_it() {
        let read =
            |name: &str, text: &str| (name.to_owned(), Network::from_lino(name, text).unwrap());
        let policy = Policy::from_network(&Network::from_lino("p", "functional\n  age\n").unwrap());
        let first = read(
            "a",
            "bob\n  age 5\n    since 2020\n      checked yes\n  small\n",
        );
        let second = read("b", "bob\n  age 6\n    since 2021\n");
        let m = merge(&[first, second], &policy);
        let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
        assert!(has("bob (a.age 5)") && has("bob (b.age 6)"));
        assert!(has("(bob (a.age 5)) (since 2020)"));
        assert!(has("((bob (a.age 5)) (since 2020)) (checked yes)"));
        assert!(has("(bob (b.age 6)) (since 2021)"));
        assert!(!has("(bob (age 5)) (since 2020)"));
        assert!(has("bob small"));
        assert!(has("a.age (isolated a)") && !has("a.since (isolated a)"));
        assert_eq!(m.isolated.len(), 5);

        let policy = Policy::from_network(
            &Network::from_lino("p", "exclusive\n  foundation anti\n").unwrap(),
        );
        let first = read(
            "z",
            "foundation: axiom foundation\n  label well founded\n    lang en\nother\n  uses foundation\n",
        );
        let second = read("y", "anti: axiom anti\nthird\n  uses foundation\n");
        let m = merge(&[first, second], &policy);
        let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
        assert!(has("z.foundation: axiom z.foundation"));
        assert!(has("z.foundation (label well founded)"));
        assert!(has("(z.foundation (label well founded)) (lang en)"));
        assert!(has("other (uses z.foundation)"));
        // Another context that says the word is not the one that defined it.
        assert!(has("third (uses foundation)"));
        let lino = m.network.to_lino();
        assert_eq!(
            Network::from_lino("merged", &lino).unwrap().duplets(),
            m.network.duplets()
        );
    }

    #[test]
    fn the_foundation_names_the_policy_and_the_records() {
        let registry = "ru: foundation ru\n  extends core\n  exclusive несовместимо\n  provenance происхождение\n  isolated изолировано\n  conflict конфликт\n";
        let mut policy_net = Network::from_lino("foundations", registry).unwrap();
        policy_net.use_foundation("ru").unwrap();
        policy_net
            .absorb("p", "несовместимо\n  foundation anti-foundation\n")
            .unwrap();
        let policy = Policy::from_network(&policy_net);
        assert_eq!(policy.exclusive.len(), 1);
        let ru = policy_net.foundation_handle();
        let inputs: Vec<(String, Network)> = inputs()
            .into_iter()
            .map(|(name, mut net)| {
                net.set_foundation(ru.clone());
                (name, net)
            })
            .collect();
        let m = merge(&inputs, &policy);
        assert_eq!(m.conflicts.len(), 1);
        let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
        assert!(has("((set: type set)) (происхождение zfc)"));
        assert!(has("zfc.foundation (изолировано zfc)"));
        assert!(has("afa.anti-foundation (конфликт zfc.foundation)"));
        assert_eq!(m.network.contexts(), ["zfc+afa", "происхождение"]);
        assert_eq!(provenance_index(&m.network)["zfc"].len(), 3);
    }

    #[test]
    fn conflict_detection_scales_with_the_input_not_its_square() {
        // 20 000 facts per side and one real conflict: an all-pairs scan
        // would compare 400 million pairs.
        let mut a = Network::new();
        let mut b = Network::new();
        for k in 0..20_000 {
            let name = Term::name(format!("n{k}"));
            a.insert(
                Duplet::new(name.clone(), Term::name("type"), name.clone()),
                "a",
            );
            b.insert(Duplet::new(name.clone(), Term::name("kind"), name), "b");
        }
        a.insert(parse_duplet("france (capital paris)").unwrap(), "a");
        b.insert(parse_duplet("france (capital lyon)").unwrap(), "b");
        let policy = Policy {
            exclusive: Vec::new(),
            functional: vec!["capital".to_owned()],
        };
        let m = merge(&[("a".to_owned(), a), ("b".to_owned(), b)], &policy);
        assert_eq!(m.conflicts.len(), 1);
        assert_eq!(m.isolated.len(), 2);
    }
}
