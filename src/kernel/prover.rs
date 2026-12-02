//! Context-relative evaluation: the fourth frozen kernel capability.
//!
//! Truth is relative to a set of contexts and a set of rules, both of which
//! are data. A goal is evaluated by running the rules to a fixed point and
//! then checking evidence *for* the goal and evidence *against* it (an
//! asserted or derived `(not goal)`), giving one of Belnap's four values.
//! Statements that are independent of the axioms (Gödel-style), or whose
//! derivation exceeds the bound (Turing-style), are reported explicitly as
//! `unknown`; the kernel never hangs and never explodes on paradoxes.

use super::bisimulation::{Proof, Verdict};
use super::network::Network;
use super::pattern::Substitution;
use super::rules::{negation, Bounds, Derivation, Stop};
use super::term::Duplet;

/// Belnap's four truth values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Belnap {
    /// Evidence for, none against.
    True,
    /// Evidence against, none for.
    False,
    /// Evidence for and against: the paradox is quarantined, not exploded.
    Both,
    /// No evidence either way (ungrounded, independent, or unbounded).
    Neither,
}

impl Belnap {
    /// Lower-case name used in `.lino` conformance expectations.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
            Self::Both => "both",
            Self::Neither => "neither",
        }
    }
}

/// Result of a context-relative evaluation.
#[derive(Clone, Debug)]
pub struct Evaluation {
    /// Four-valued verdict.
    pub value: Belnap,
    /// Why the derivation stopped.
    pub stop: Stop,
    /// Bindings for which the goal holds (one empty binding for ground goals).
    pub for_evidence: Vec<Substitution>,
    /// Bindings for which the negated goal holds.
    pub against_evidence: Vec<Substitution>,
    /// Number of facts the rules derived before the verdict was read off.
    pub derived: usize,
}

impl Derivation {
    /// Evaluate `goal` (ground or pattern) against this saturated network.
    #[must_use]
    pub fn evaluate(&self, goal: &Duplet) -> Evaluation {
        let for_evidence = self.solutions(goal);
        let against_evidence = self.solutions(&negation(goal));
        let value = match (for_evidence.is_empty(), against_evidence.is_empty()) {
            (false, true) => Belnap::True,
            (true, false) => Belnap::False,
            (false, false) => Belnap::Both,
            (true, true) => Belnap::Neither,
        };
        Evaluation {
            value,
            stop: self.stop.clone(),
            for_evidence,
            against_evidence,
            derived: self.steps.len(),
        }
    }

    /// Prove `goal` against this saturated network.
    ///
    /// * `proven` when the goal is derivable (trace lists the steps);
    /// * `refuted` when its negation is derivable and it is not;
    /// * `unknown` with reason `not-derivable-within-axioms` when a fixed
    ///   point is reached without deriving either, or `resource-bound`
    ///   when the bound was hit first. Contradictory evidence yields
    ///   `unknown` with reason `both`.
    #[must_use]
    pub fn prove(&self, goal: &Duplet) -> Proof {
        let eval = self.evaluate(goal);
        let mut trace = Vec::new();
        match eval.value {
            Belnap::True | Belnap::Both => {
                let instance = eval
                    .for_evidence
                    .first()
                    .map_or_else(|| goal.clone(), |s| super::pattern::apply_duplet(goal, s));
                for step in self.explain(&instance).iter().rev() {
                    let premises: Vec<String> =
                        step.premises.iter().map(|p| format!("({p})")).collect();
                    trace.push(format!(
                        "{} by {} from {}",
                        step.fact,
                        step.rule,
                        premises.join(" ")
                    ));
                }
                if trace.is_empty() {
                    trace.push(format!("{instance} is asserted"));
                }
            }
            Belnap::False => trace.push(format!("(not ({goal})) holds")),
            Belnap::Neither => {}
        }
        let (verdict, reason) = match (eval.value, &eval.stop) {
            (Belnap::True, _) => (Verdict::Proven, "derived"),
            (Belnap::False, _) => (Verdict::Refuted, "negation-derived"),
            (Belnap::Both, _) => (Verdict::Unknown, "both"),
            (Belnap::Neither, Stop::FixedPoint) => {
                (Verdict::Unknown, "not-derivable-within-axioms")
            }
            (Belnap::Neither, Stop::Bound { .. }) => (Verdict::Unknown, "resource-bound"),
        };
        if let Stop::Bound { facts, rounds } = eval.stop {
            trace.push(format!(
                "stopped at bound after {facts} derived facts and {rounds} rounds"
            ));
        }
        if self.truncated > 0 {
            trace.push(format!(
                "{} conclusions beyond the depth bound were cut",
                self.truncated
            ));
        }
        Proof {
            verdict,
            reason: reason.to_owned(),
            trace,
        }
    }
}

impl Network {
    /// Evaluate `goal` (ground or pattern) relative to the whole network:
    /// saturate the rules within `bounds`, then read off the four-valued
    /// verdict. Use [`Derivation::evaluate`] to reuse one saturation for
    /// many goals.
    #[must_use]
    pub fn evaluate(&self, goal: &Duplet, bounds: Bounds) -> Evaluation {
        self.saturate(bounds).evaluate(goal)
    }

    /// Evaluate `goal` relative to the given contexts only.
    #[must_use]
    pub fn evaluate_in(&self, contexts: &[&str], goal: &Duplet, bounds: Bounds) -> Evaluation {
        self.restrict(contexts).evaluate(goal, bounds)
    }

    /// Prove `goal` from the network's axioms and rules; see
    /// [`Derivation::prove`] for the verdicts.
    #[must_use]
    pub fn prove(&self, goal: &Duplet, bounds: Bounds) -> Proof {
        self.saturate(bounds).prove(goal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::term::Term;

    fn net(text: &str) -> Network {
        Network::from_lino("t", text).unwrap()
    }

    fn fact(id: &str, s: &str, t: &str) -> Duplet {
        Duplet::new(Term::name(id), Term::name(s), Term::name(t))
    }

    #[test]
    fn four_values() {
        let n = net("p: true p\n(not (q: true q))\nr: true r\n(not (r: true r))\n");
        let b = Bounds::default();
        assert_eq!(n.evaluate(&fact("p", "true", "p"), b).value, Belnap::True);
        assert_eq!(n.evaluate(&fact("q", "true", "q"), b).value, Belnap::False);
        assert_eq!(n.evaluate(&fact("r", "true", "r"), b).value, Belnap::Both);
        assert_eq!(
            n.evaluate(&fact("s", "true", "s"), b).value,
            Belnap::Neither
        );
    }

    #[test]
    fn liar_is_quarantined_not_exploded() {
        let n = net(
            "liar-a: rule liar-a\nliar-a: (liar: true liar) (not (liar: true liar))\nliar-b: rule liar-b\nliar-b: (not (liar: true liar)) (liar: true liar)\nsky: blue sky\n",
        );
        let b = Bounds::default();
        assert_eq!(
            n.evaluate(&fact("liar", "true", "liar"), b).value,
            Belnap::Neither
        );
        assert_eq!(
            n.evaluate(&fact("sky", "blue", "sky"), b).value,
            Belnap::True
        );
        let mut asserted = n;
        asserted.insert(fact("liar", "true", "liar"), "claim");
        let e = asserted.evaluate(&fact("liar", "true", "liar"), b);
        assert_eq!(e.value, Belnap::Both);
        assert_eq!(e.stop, Stop::FixedPoint);
        assert_eq!(
            asserted.evaluate(&fact("sky", "green", "sky"), b).value,
            Belnap::Neither
        );
    }

    #[test]
    fn prove_reports_explicit_unknowns() {
        let n = net(
            "rdfs9: rule rdfs9\nrdfs9: (($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n",
        );
        let bounds = Bounds::default();
        let proven = n.prove(&fact("a", "c", "a"), bounds);
        assert_eq!(proven.verdict, Verdict::Proven);
        assert!(proven.trace[0].contains("by rdfs9"));
        let unknown = n.prove(&fact("c", "a", "c"), bounds);
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(unknown.reason, "not-derivable-within-axioms");
        let growing = net("succ: rule succ\nsucc: (nat $n) (nat (s $n))\n(nat zero)\n");
        let r = growing.prove(
            &fact("halts", "machine", "halts"),
            Bounds {
                max_facts: 3,
                max_rounds: 64,
                max_depth: 64,
            },
        );
        assert_eq!(r.verdict, Verdict::Unknown);
        assert_eq!(r.reason, "resource-bound");
        let refuted = net("(not (p: true p))\n").prove(&fact("p", "true", "p"), bounds);
        assert_eq!(refuted.verdict, Verdict::Refuted);
    }

    #[test]
    fn evaluation_is_context_relative() {
        let mut n = Network::new();
        n.absorb("zfc", "foundation: axiom foundation\n").unwrap();
        n.absorb("afa", "(not (foundation: axiom foundation))\n")
            .unwrap();
        let g = fact("foundation", "axiom", "foundation");
        let b = Bounds::default();
        assert_eq!(n.evaluate(&g, b).value, Belnap::Both);
        assert_eq!(n.evaluate_in(&["zfc"], &g, b).value, Belnap::True);
        assert_eq!(n.evaluate_in(&["afa"], &g, b).value, Belnap::False);
    }
}
