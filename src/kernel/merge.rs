//! Deterministic, provenance-preserving merge with context isolation.
//!
//! Merging is not a kernel primitive: the kernel only stores duplets with
//! contexts. This module applies a *merge policy* that is itself data:
//! `exclusive: a b` says the names `a` and `b` cannot be asserted in one
//! context, `functional: p` says `p` may have at most one target per source.
//! Conflicting facts are kept, not dropped: they are isolated under
//! namespace-scoped names (`zfc.foundation`), and every output fact records
//! which input it came from.
//!
//! The policy words (`exclusive`, `functional`) and the record words
//! (`provenance`, `isolated`, `conflict`) are bindings of the foundation.
//! Conflicts are found through an index from names to facts, so merging
//! large imported ontologies costs time proportional to their size plus the
//! number of conflicts, not to the square of their size.

use std::collections::BTreeMap;

use super::foundation::{role, Foundation};
use super::network::{Fact, Network};
use super::term::{Duplet, Term};

/// A merge policy extracted from a network.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    /// Pairs of names that must not share a context.
    pub exclusive: Vec<(String, String)>,
    /// Names whose duplets must have one target per source.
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
    /// Read `exclusive: a b` and `functional: p` declarations (the two
    /// words come from the network's foundation). Typing facts such as
    /// `exclusive: merge exclusive` are vocabulary, not policy.
    #[must_use]
    pub fn from_network(net: &Network) -> Self {
        let mut policy = Self::default();
        let foundation = net.foundation();
        let typing = |f: &Fact| f.duplet.target == f.duplet.id && f.duplet.source != f.duplet.id;
        for f in net.with_id(&foundation.term(role::EXCLUSIVE)) {
            if typing(f) {
                continue;
            }
            if let (Term::Name(a), Term::Name(b)) = (&f.duplet.source, &f.duplet.target) {
                policy.exclusive.push((a.clone(), b.clone()));
            }
        }
        let functional = foundation.term(role::FUNCTIONAL);
        for f in net.with_id(&functional) {
            // `functional: p` reads as `functional: p p`; a declaration
            // whose target is the word itself types the word instead.
            if f.duplet.target == functional {
                continue;
            }
            if let Term::Name(p) = &f.duplet.source {
                policy.functional.push(p.clone());
            }
        }
        policy
    }

    /// Pairs of conflicting facts, as indexes into `facts` (larger index
    /// first) with the kind of the conflict, in the order the facts were
    /// given. Facts of one context never conflict with each other.
    fn conflicts(&self, facts: &[(&Fact, &str)]) -> BTreeMap<(usize, usize), &'static str> {
        let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (k, (f, _)) in facts.iter().enumerate() {
            if let Term::Name(n) = &f.duplet.id {
                by_name.entry(n.as_str()).or_default().push(k);
            }
        }
        let mut found: BTreeMap<(usize, usize), &'static str> = BTreeMap::new();
        let none: Vec<usize> = Vec::new();
        for p in &self.functional {
            let mut by_source: BTreeMap<&Term, Vec<usize>> = BTreeMap::new();
            for &k in by_name.get(p.as_str()).unwrap_or(&none) {
                by_source
                    .entry(&facts[k].0.duplet.source)
                    .or_default()
                    .push(k);
            }
            for group in by_source.values() {
                for (n, &i) in group.iter().enumerate() {
                    for &j in &group[..n] {
                        if facts[i].1 != facts[j].1
                            && facts[i].0.duplet.target != facts[j].0.duplet.target
                        {
                            found.insert((i, j), role::FUNCTIONAL);
                        }
                    }
                }
            }
        }
        // Exclusive pairs are recorded last: they win over `functional`
        // when both apply to one pair of facts.
        for (a, b) in &self.exclusive {
            let left = by_name.get(a.as_str()).unwrap_or(&none);
            let right = by_name.get(b.as_str()).unwrap_or(&none);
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

/// Prefix the id of a duplet with its context (`ctx.name`).
fn isolate(d: &Duplet, context: &str) -> Duplet {
    let rename = |t: &Term| match t {
        Term::Name(n) => Term::name(format!("{context}.{n}")),
        other => other.clone(),
    };
    let id = rename(&d.id);
    let source = if d.source == d.id {
        id.clone()
    } else {
        d.source.clone()
    };
    let target = if d.target == d.id {
        id.clone()
    } else {
        d.target.clone()
    };
    Duplet::new(id, source, target)
}

/// Merge `inputs` (in order) under `policy`. Deterministic: same inputs,
/// same order, same output. The merged network keeps the foundation of the
/// first input (the default one when there is no input).
#[must_use]
pub fn merge(inputs: &[(String, Network)], policy: &Policy) -> Merged {
    let foundation = inputs
        .first()
        .map_or_else(Foundation::core, |(_, net)| net.foundation_handle());
    let facts: Vec<(&Fact, &str)> = inputs
        .iter()
        .flat_map(|(name, net)| net.facts().iter().map(move |f| (f, name.as_str())))
        .collect();
    let mut conflicts = Vec::new();
    let mut isolated_idx: Vec<bool> = vec![false; facts.len()];
    for ((i, j), kind) in policy.conflicts(&facts) {
        let (fi, ci) = facts[i];
        let (fj, cj) = facts[j];
        isolated_idx[i] = true;
        isolated_idx[j] = true;
        conflicts.push(Conflict {
            kind: kind.to_owned(),
            left: (fi.duplet.clone(), ci.to_owned()),
            right: (fj.duplet.clone(), cj.to_owned()),
        });
    }
    let records = foundation.word(role::PROVENANCE).to_owned();
    let mut network = Network::with_foundation(foundation.clone());
    let mut isolated = Vec::new();
    let mut provenance: Vec<(Duplet, String)> = Vec::new();
    let merged_name = inputs
        .iter()
        .map(|(n, _)| n.as_str())
        .collect::<Vec<_>>()
        .join("+");
    for (k, (fact, ctx)) in facts.iter().enumerate() {
        let duplet = if isolated_idx[k] {
            let d = isolate(&fact.duplet, ctx);
            isolated.push((d.clone(), (*ctx).to_owned()));
            d
        } else {
            fact.duplet.clone()
        };
        network.insert(duplet.clone(), &merged_name);
        provenance.push((duplet, (*ctx).to_owned()));
    }
    for (d, ctx) in provenance {
        let prov = Duplet::new(
            foundation.term(role::PROVENANCE),
            d.to_term(),
            Term::name(ctx),
        );
        network.insert(prov, &records);
    }
    for (d, ctx) in &isolated {
        network.insert(
            Duplet::new(
                foundation.term(role::ISOLATED),
                d.id.clone(),
                Term::name(ctx.clone()),
            ),
            &records,
        );
    }
    for c in &conflicts {
        network.insert(
            Duplet::new(
                foundation.term(role::CONFLICT),
                Term::name(format!("{}.{}", c.left.1, name_of(&c.left.0))),
                Term::name(format!("{}.{}", c.right.1, name_of(&c.right.0))),
            ),
            &records,
        );
    }
    Merged {
        network,
        conflicts,
        isolated,
    }
}

fn name_of(d: &Duplet) -> String {
    d.id.as_name()
        .map_or_else(|| d.id.to_string(), str::to_owned)
}

/// Group the contexts of a merged network's provenance: context to facts.
#[must_use]
pub fn provenance_index(net: &Network) -> BTreeMap<String, Vec<Duplet>> {
    let mut out: BTreeMap<String, Vec<Duplet>> = BTreeMap::new();
    for f in net.with_id(&net.foundation().term(role::PROVENANCE)) {
        if let Term::Name(ctx) = &f.duplet.target {
            out.entry(ctx.clone())
                .or_default()
                .push(f.duplet.source.to_duplet());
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
            &Network::from_lino("p", "exclusive: foundation anti-foundation\n").unwrap(),
        );
        let m = merge(&inputs(), &policy);
        assert_eq!(m.conflicts.len(), 1);
        assert_eq!(m.conflicts[0].kind, "exclusive");
        let has = |text: &str| m.network.contains(&parse_duplet(text).unwrap());
        assert!(has("zfc.foundation: axiom zfc.foundation"));
        assert!(has("afa.anti-foundation: axiom afa.anti-foundation"));
        assert!(has("set: type set"));
        assert!(has("provenance: (set: type set) zfc"));
        assert!(has("provenance: (set: type set) afa"));
        assert!(has("isolated: zfc.foundation zfc"));
        assert!(has("conflict: afa.anti-foundation zfc.foundation"));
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
    fn deterministic_and_functional_conflicts() {
        let policy =
            Policy::from_network(&Network::from_lino("p", "functional: capital\n").unwrap());
        let a = (
            "a".to_owned(),
            Network::from_lino("a", "capital: france paris\n").unwrap(),
        );
        let b = (
            "b".to_owned(),
            Network::from_lino("b", "capital:\n  and\n    france lyon\n    spain madrid\n")
                .unwrap(),
        );
        let m1 = merge(&[a.clone(), b.clone()], &policy);
        let m2 = merge(&[a, b], &policy);
        assert_eq!(m1.network.to_lino(), m2.network.to_lino());
        assert_eq!(m1.conflicts.len(), 1);
        assert_eq!(m1.conflicts[0].kind, "functional");
        let has = |text: &str| m1.network.contains(&parse_duplet(text).unwrap());
        assert!(has("a.capital: france paris"));
        assert!(has("b.capital: france lyon"));
        assert!(has("capital: spain madrid"));
        let none = merge(&inputs(), &Policy::default());
        assert_eq!(none.conflicts, Vec::new());
        assert_eq!(none.network.contexts(), ["zfc+afa", "provenance"]);
    }

    #[test]
    fn the_foundation_names_the_policy_and_the_records() {
        let registry = "ru:\n  and\n    foundation ru\n    extends core\n    exclusive несовместимо\n    provenance происхождение\n    isolated изолировано\n    conflict конфликт\n";
        let mut policy_net = Network::from_lino("foundations", registry).unwrap();
        policy_net.use_foundation("ru").unwrap();
        policy_net
            .absorb("p", "несовместимо: foundation anti-foundation\n")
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
        assert!(has("происхождение: (set: type set) zfc"));
        assert!(has("изолировано: zfc.foundation zfc"));
        assert!(has("конфликт: afa.anti-foundation zfc.foundation"));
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
        a.insert(parse_duplet("capital: france paris").unwrap(), "a");
        b.insert(parse_duplet("capital: france lyon").unwrap(), "b");
        let policy = Policy {
            exclusive: Vec::new(),
            functional: vec!["capital".to_owned()],
        };
        let m = merge(&[("a".to_owned(), a), ("b".to_owned(), b)], &policy);
        assert_eq!(m.conflicts.len(), 1);
        assert_eq!(m.isolated.len(), 2);
    }
}
