//! Deterministic, provenance-preserving merge with context isolation.
//!
//! Merging is not a kernel primitive: the kernel only stores duplets with
//! contexts. This module applies a *merge policy* that is itself data:
//! `exclusive: a b` says the names `a` and `b` cannot be asserted in one
//! context, `functional: p` says `p` may have at most one target per source.
//! Conflicting facts are kept, not dropped: they are isolated under
//! namespace-scoped names (`zfc.foundation`), and every output fact records
//! which input it came from.

use std::collections::BTreeMap;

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
    /// Read `exclusive: a b` and `functional: p` declarations. Typing facts
    /// such as `exclusive: merge exclusive` are vocabulary, not policy.
    #[must_use]
    pub fn from_network(net: &Network) -> Self {
        let mut policy = Self::default();
        let typing = |f: &Fact| f.duplet.target == f.duplet.id;
        for f in net.with_id(&Term::name("exclusive")) {
            if typing(f) {
                continue;
            }
            if let (Term::Name(a), Term::Name(b)) = (&f.duplet.source, &f.duplet.target) {
                policy.exclusive.push((a.clone(), b.clone()));
            }
        }
        for f in net.with_id(&Term::name("functional")) {
            if typing(f) {
                continue;
            }
            if let Term::Name(p) = &f.duplet.source {
                policy.functional.push(p.clone());
            }
        }
        policy
    }

    fn excludes(&self, a: &str, b: &str) -> bool {
        self.exclusive
            .iter()
            .any(|(x, y)| (x == a && y == b) || (x == b && y == a))
    }

    /// Why do two facts conflict, if they do?
    fn conflict_kind(&self, a: &Duplet, b: &Duplet) -> Option<&'static str> {
        if let (Term::Name(x), Term::Name(y)) = (&a.id, &b.id) {
            if self.excludes(x, y) {
                return Some("exclusive");
            }
            if x == y
                && self.functional.iter().any(|p| p == x)
                && a.source == b.source
                && a.target != b.target
            {
                return Some("functional");
            }
        }
        None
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
/// same order, same output.
#[must_use]
pub fn merge(inputs: &[(String, Network)], policy: &Policy) -> Merged {
    let facts: Vec<(&Fact, &str)> = inputs
        .iter()
        .flat_map(|(name, net)| net.facts().iter().map(move |f| (f, name.as_str())))
        .collect();
    let mut conflicts = Vec::new();
    let mut isolated_idx: Vec<bool> = vec![false; facts.len()];
    for i in 0..facts.len() {
        for j in 0..i {
            let (fi, ci) = facts[i];
            let (fj, cj) = facts[j];
            if ci == cj {
                continue;
            }
            if let Some(kind) = policy.conflict_kind(&fi.duplet, &fj.duplet) {
                isolated_idx[i] = true;
                isolated_idx[j] = true;
                conflicts.push(Conflict {
                    kind: kind.to_owned(),
                    left: (fi.duplet.clone(), ci.to_owned()),
                    right: (fj.duplet.clone(), cj.to_owned()),
                });
            }
        }
    }
    let mut network = Network::new();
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
        let prov = Duplet::new(Term::name("provenance"), d.to_term(), Term::name(ctx));
        network.insert(prov, "provenance");
    }
    for (d, ctx) in &isolated {
        network.insert(
            Duplet::new(
                Term::name("isolated"),
                d.id.clone(),
                Term::name(ctx.clone()),
            ),
            "provenance",
        );
    }
    for c in &conflicts {
        network.insert(
            Duplet::new(
                Term::name("conflict"),
                Term::name(format!("{}.{}", c.left.1, name_of(&c.left.0))),
                Term::name(format!("{}.{}", c.right.1, name_of(&c.right.0))),
            ),
            "provenance",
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
    for f in net.with_id(&Term::name("provenance")) {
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
        let lino = m.network.to_lino();
        assert!(lino.contains("zfc.foundation: axiom zfc.foundation\n"));
        assert!(lino.contains("afa.anti-foundation: axiom afa.anti-foundation\n"));
        assert!(lino.contains("set: type set\n"));
        assert!(lino.contains("provenance: (set: type set) zfc\n"));
        assert!(lino.contains("provenance: (set: type set) afa\n"));
        assert!(lino.contains("isolated: zfc.foundation zfc\n"));
        assert!(lino.contains("conflict: afa.anti-foundation zfc.foundation\n"));
        assert!(!lino.contains("\nfoundation: axiom foundation\n"));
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
            Network::from_lino("b", "capital: france lyon\ncapital: spain madrid\n").unwrap(),
        );
        let m1 = merge(&[a.clone(), b.clone()], &policy);
        let m2 = merge(&[a, b], &policy);
        assert_eq!(m1.network.to_lino(), m2.network.to_lino());
        assert_eq!(m1.conflicts.len(), 1);
        assert_eq!(m1.conflicts[0].kind, "functional");
        assert!(m1.network.to_lino().contains("b.capital: france lyon\n"));
        assert!(m1.network.to_lino().contains("capital: spain madrid\n"));
        let none = merge(&inputs(), &Policy::default());
        assert_eq!(none.conflicts, Vec::new());
        assert_eq!(none.network.contexts(), ["zfc+afa", "provenance"]);
    }
}
