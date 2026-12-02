//! Cycle-safe equivalence: the third frozen kernel capability.
//!
//! Identity in the kernel is structural and bisimulation-invariant. Partition
//! refinement (Kanellakis–Smolka style, iterated to the coarsest stable
//! partition) assigns every term a class colour computed from the colours of
//! its successors, so self-referential and mutually recursive definitions
//! terminate in at most one round per term. The stable colours double as a
//! content-addressed canonical hash.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use super::network::Network;
use super::term::{Duplet, Term};

/// A 32-byte colour / hash.
pub type Hash = [u8; 32];

/// What the initial colouring may see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Mode {
    /// Names are invisible: only link structure distinguishes terms. Two
    /// networks that differ by a consistent renaming hash identically.
    #[default]
    Structural,
    /// Names seed the colours: content addressing of a concrete network.
    Named,
}

/// Verdict of a proof attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    /// Established within the axioms and bounds.
    Proven,
    /// Shown false (a distinguishing move or an asserted negation).
    Refuted,
    /// Neither: not derivable within the axioms, or the bound was hit.
    Unknown,
}

impl Verdict {
    /// Lower-case name used in `.lino` conformance expectations.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proven => "proven",
            Self::Refuted => "refuted",
            Self::Unknown => "unknown",
        }
    }
}

/// A proof result with an explanation trail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    /// Outcome.
    pub verdict: Verdict,
    /// Machine-readable reason (`bisimilar`, `distinguished`,
    /// `not-derivable-within-axioms`, `resource-bound`, ...).
    pub reason: String,
    /// Human-readable trace, one line per step.
    pub trace: Vec<String>,
}

/// Stable colouring of every term in a network.
#[derive(Clone, Debug)]
pub struct Partition {
    colours: BTreeMap<Term, Hash>,
    history: Vec<BTreeMap<Term, Hash>>,
    mode: Mode,
}

fn hash_bytes(parts: &[&[u8]]) -> Hash {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

/// Hex encoding of a hash.
#[must_use]
pub fn hex(hash: &Hash) -> String {
    let mut out = String::with_capacity(64);
    for byte in hash {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// One move out of a term: what kind of move it is and where it leads.
type Move = (&'static [u8], Vec<Term>);
/// The signature of a term in one round: its moves with the class of each
/// term they reach.
type Sig = [(&'static [u8], Vec<Hash>)];

/// Moves out of a term. A name leads to the `(source target)` of each of its
/// definitions, a structural pair to its two ends, a mentioned link to its
/// id and ends. Any term also leads to each link that describes it:
/// `(x (p o))` is a move from `x` to that link, which in turn leads to its
/// two ends and to what describes it. Two links are therefore equivalent
/// only when their descriptions are, and the descriptions of those.
fn successors(net: &Network, term: &Term) -> Vec<Move> {
    let mut out: Vec<Move> = match term {
        Term::Name(_) => net
            .with_id(term)
            .map(|f| -> Move {
                (
                    b"pair",
                    vec![f.duplet.source.clone(), f.duplet.target.clone()],
                )
            })
            .collect(),
        Term::Pair(a, b) => vec![(b"pair", vec![(**a).clone(), (**b).clone()])],
        Term::Link(d) => vec![(
            b"link",
            vec![d.id.clone(), d.source.clone(), d.target.clone()],
        )],
    };
    for f in net.with_source(term) {
        if f.duplet.is_anonymous() {
            out.push((b"described", vec![f.duplet.id.clone()]));
        }
    }
    out
}

impl Partition {
    /// Refine the network's terms to the coarsest bisimulation.
    #[must_use]
    pub fn refine(net: &Network, mode: Mode) -> Self {
        let terms: Vec<Term> = net.terms().into_iter().collect();
        let succ: BTreeMap<&Term, Vec<Move>> =
            terms.iter().map(|t| (t, successors(net, t))).collect();
        let mut colours: BTreeMap<Term, Hash> = terms
            .iter()
            .map(|t| {
                let c = match (mode, t) {
                    (Mode::Named, Term::Name(n)) => hash_bytes(&[b"name:", n.as_bytes()]),
                    _ => [0u8; 32],
                };
                (t.clone(), c)
            })
            .collect();
        let mut history = vec![colours.clone()];
        let mut classes = distinct(&colours);
        loop {
            let refined: BTreeMap<Term, Hash> = terms
                .iter()
                .map(|t| {
                    let mut signatures: BTreeSet<Hash> = BTreeSet::new();
                    for (kind, tuple) in &succ[t] {
                        let mut parts: Vec<&[u8]> = vec![kind];
                        let cols: Vec<&Hash> = tuple
                            .iter()
                            .map(|x| colours.get(x).unwrap_or(&[0u8; 32]))
                            .collect();
                        for c in &cols {
                            parts.push(&c[..]);
                        }
                        signatures.insert(hash_bytes(&parts));
                    }
                    let mut parts: Vec<&[u8]> = vec![&colours[t][..]];
                    for s in &signatures {
                        parts.push(&s[..]);
                    }
                    (t.clone(), hash_bytes(&parts))
                })
                .collect();
            let next_classes = distinct(&refined);
            colours = refined;
            history.push(colours.clone());
            if next_classes == classes {
                break;
            }
            classes = next_classes;
        }
        Self {
            colours,
            history,
            mode,
        }
    }

    /// Rounds of refinement performed.
    #[must_use]
    pub const fn rounds(&self) -> usize {
        self.history.len() - 1
    }

    /// Mode used.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// Stable colour of a term, if it occurs in the network.
    #[must_use]
    pub fn colour(&self, term: &Term) -> Option<&Hash> {
        self.colours.get(term)
    }

    /// Number of bisimulation classes.
    #[must_use]
    pub fn class_count(&self) -> usize {
        distinct(&self.colours)
    }

    /// Terms grouped by class, classes sorted by colour.
    #[must_use]
    pub fn classes(&self) -> BTreeMap<Hash, Vec<Term>> {
        let mut out: BTreeMap<Hash, Vec<Term>> = BTreeMap::new();
        for (t, c) in &self.colours {
            out.entry(*c).or_default().push(t.clone());
        }
        out
    }

    /// Canonical hash of the whole network: the hash of its sorted class
    /// colours. Bisimilar networks (and, in structural mode, consistently
    /// renamed networks) share it.
    #[must_use]
    pub fn network_hash(&self) -> Hash {
        let set: BTreeSet<&Hash> = self.colours.values().collect();
        let parts: Vec<&[u8]> = set.iter().map(|h| &h[..]).collect();
        hash_bytes(&parts)
    }

    /// Canonical quotient as Links Notation: one link per distinct move of
    /// each class, classes named by colour prefix. A definition is written
    /// `class: source target`, a description `class describing`, where
    /// `describing` is the class of the link that describes it.
    #[must_use]
    pub fn canonical_lino(&self, net: &Network) -> String {
        let short = |h: &Hash| format!("h.{}", &hex(h)[..16]);
        let mut lines: BTreeSet<String> = BTreeSet::new();
        for (t, c) in &self.colours {
            for (_, tuple) in successors(net, t) {
                let cols: Vec<String> = tuple
                    .iter()
                    .map(|x| short(self.colours.get(x).unwrap_or(&[0u8; 32])))
                    .collect();
                let line = match cols.as_slice() {
                    [property] => format!("{} {property}", short(c)),
                    [source, target] => format!("{}: {source} {target}", short(c)),
                    _ => format!("{}: {}", short(c), cols.join(" ")),
                };
                lines.insert(line);
            }
        }
        let mut out = String::new();
        for line in lines {
            let _ = writeln!(out, "{line}");
        }
        out
    }

    /// Are two terms bisimilar? Produces a trace: the witness class, or the
    /// first refinement round that separated them together with the
    /// successor tuple that has no counterpart.
    #[must_use]
    pub fn equivalent(&self, net: &Network, a: &Term, b: &Term) -> Proof {
        let (Some(ca), Some(cb)) = (self.colours.get(a), self.colours.get(b)) else {
            return Proof {
                verdict: Verdict::Unknown,
                reason: "unknown-term".into(),
                trace: vec![format!("`{a}` or `{b}` does not occur in the network")],
            };
        };
        if ca == cb {
            return Proof {
                verdict: Verdict::Proven,
                reason: "bisimilar".into(),
                trace: vec![format!(
                    "`{a}` and `{b}` share class {} after {} rounds",
                    &hex(ca)[..16],
                    self.rounds()
                )],
            };
        }
        let mut trace = Vec::new();
        for (round, cols) in self.history.iter().enumerate() {
            if cols.get(a) != cols.get(b) {
                trace.push(format!("`{a}` and `{b}` are separated in round {round}"));
                if round == 0 {
                    trace.push("names differ in named mode".into());
                    break;
                }
                let prev = &self.history[round - 1];
                let sig = |t: &Term| -> Vec<(&'static [u8], Vec<Hash>)> {
                    successors(net, t)
                        .into_iter()
                        .map(|(kind, tuple)| {
                            let cols = tuple
                                .iter()
                                .map(|x| *prev.get(x).unwrap_or(&[0u8; 32]))
                                .collect();
                            (kind, cols)
                        })
                        .collect()
                };
                let (sa, sb) = (sig(a), sig(b));
                let witness = |x: &Term, own: &Sig, other: &Sig| {
                    successors(net, x)
                        .into_iter()
                        .zip(own.iter())
                        .find(|(_, s)| !other.contains(s))
                        .map(|((_, tuple), _)| {
                            let shown: Vec<String> =
                                tuple.iter().map(ToString::to_string).collect();
                            format!(
                                "`{x}` has successor ({}) with no bisimilar counterpart",
                                shown.join(" ")
                            )
                        })
                };
                if let Some(w) = witness(a, &sa, &sb).or_else(|| witness(b, &sb, &sa)) {
                    trace.push(w);
                }
                break;
            }
        }
        Proof {
            verdict: Verdict::Refuted,
            reason: "distinguished".into(),
            trace,
        }
    }
}

fn distinct(colours: &BTreeMap<Term, Hash>) -> usize {
    colours.values().collect::<BTreeSet<_>>().len()
}

impl Network {
    /// Structural canonical hash (hex) of the network.
    #[must_use]
    pub fn canonical_hash(&self, mode: Mode) -> String {
        hex(&Partition::refine(self, mode).network_hash())
    }

    /// Are two networks bisimilar (equal canonical hash in `mode`)?
    #[must_use]
    pub fn bisimilar(&self, other: &Self, mode: Mode) -> bool {
        self.canonical_hash(mode) == other.canonical_hash(mode)
    }

    /// Prove or refute that two terms are bisimilar.
    #[must_use]
    pub fn prove_equivalent(&self, a: &Term, b: &Term, mode: Mode) -> Proof {
        Partition::refine(self, mode).equivalent(self, a, b)
    }

    /// Convenience: do two duplets denote bisimilar links?
    #[must_use]
    pub fn duplets_equivalent(&self, a: &Duplet, b: &Duplet) -> bool {
        self.prove_equivalent(&a.to_term(), &b.to_term(), Mode::Structural)
            .verdict
            == Verdict::Proven
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(text: &str) -> Network {
        Network::from_lino("t", text).unwrap()
    }

    #[test]
    fn self_loops_are_bisimilar_structurally_but_not_by_name() {
        let n = net("type: type type\nlink: link link\n");
        let p = Partition::refine(&n, Mode::Structural);
        assert_eq!(p.class_count(), 1);
        assert_eq!(
            p.equivalent(&n, &Term::name("type"), &Term::name("link"))
                .verdict,
            Verdict::Proven
        );
        let named = Partition::refine(&n, Mode::Named);
        assert_eq!(named.class_count(), 2);
        let proof = named.equivalent(&n, &Term::name("type"), &Term::name("link"));
        assert_eq!(proof.verdict, Verdict::Refuted);
        assert!(proof.trace[0].contains("round 0"));
    }

    #[test]
    fn cycles_of_different_shape_are_distinguished_with_witness() {
        let n = net("a: b a\nb: a b\nc: c c\nd: e d\n");
        let p = Partition::refine(&n, Mode::Structural);
        assert_eq!(
            p.equivalent(&n, &Term::name("a"), &Term::name("c")).verdict,
            Verdict::Proven
        );
        let proof = p.equivalent(&n, &Term::name("d"), &Term::name("c"));
        assert_eq!(proof.verdict, Verdict::Refuted);
        assert!(proof
            .trace
            .iter()
            .any(|l| l.contains("no bisimilar counterpart")));
        assert_eq!(
            p.equivalent(&n, &Term::name("zzz"), &Term::name("c"))
                .verdict,
            Verdict::Unknown
        );
    }

    /// What describes a description tells two links apart as much as the
    /// description does: the move leads to the describing link, not only to
    /// the property it names.
    #[test]
    fn the_description_of_a_description_distinguishes() {
        let same = "a: t a\n  p o\n    since 2020\nb: t b\n  p o\n    since 2020\nt: t t\n";
        let n = net(same);
        let p = Partition::refine(&n, Mode::Structural);
        let verdict = |p: &Partition, n: &Network| {
            p.equivalent(n, &Term::name("a"), &Term::name("b")).verdict
        };
        assert_eq!(verdict(&p, &n), Verdict::Proven);
        for other in [
            "a: t a\n  p o\n    since 2020\nb: t b\n  p o\nt: t t\n",
            "a: t a\n  p o\n    since (x (y z))\nb: t b\n  p o\n    since 2020\nt: t t\n",
        ] {
            let n = net(other);
            let p = Partition::refine(&n, Mode::Structural);
            assert_eq!(verdict(&p, &n), Verdict::Refuted, "{other}");
        }
    }

    #[test]
    fn renaming_preserves_structural_hash_only() {
        let a = net("type: type type\nconcept: type concept\nterm: type term\n");
        let b = net("тип: тип тип\nпонятие: тип понятие\nтермин: тип термин\n");
        assert!(a.bisimilar(&b, Mode::Structural));
        assert!(!a.bisimilar(&b, Mode::Named));
        assert_eq!(a.canonical_hash(Mode::Named).len(), 64);
        let p = Partition::refine(&a, Mode::Structural);
        let canon = p.canonical_lino(&a);
        assert!(canon.starts_with("h."));
        assert_eq!(
            canon,
            Partition::refine(&b, Mode::Structural).canonical_lino(&b)
        );
    }

    #[test]
    fn order_independence_and_stability() {
        let a = net("x: a b\ny: c d\na: a a\nb: b b\nc: c c\nd: d d\n");
        let b = net("d: d d\ny: c d\nc: c c\nb: b b\nx: a b\na: a a\n");
        assert_eq!(a.canonical_hash(Mode::Named), b.canonical_hash(Mode::Named));
        assert!(Partition::refine(&a, Mode::Structural).rounds() <= a.terms().len() + 1);
    }
}
