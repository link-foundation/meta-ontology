//! Context-relative evaluation: the fourth frozen kernel capability.
//!
//! Truth is relative to a set of contexts and a set of rules, both of which
//! are data. A goal is evaluated by running the rules to a fixed point and
//! then checking evidence *for* the goal and evidence *against* it (an
//! asserted or derived `(not goal)`), giving one of Belnap's four values.
//! Statements that are independent of the axioms (Gödel-style), or whose
//! derivation exceeds the bound (Turing-style), are reported explicitly as
//! `unknown`; the kernel never hangs and never explodes on paradoxes.
//!
//! The four evidence states are what the host computes. How they are
//! *named* and which verdict each one earns is a binding of the network's
//! [`Foundation`]: the default `core` foundation names them
//! `true`/`false`/`both`/`neither` and answers `unknown` for the last two,
//! a closed-world foundation may answer `refuted` when nothing is
//! derivable, a paraconsistent one may accept `both` as `proven`. One thing
//! is not negotiable: a derivation cut by the resource bound is always
//! `unknown`, whatever the foundation says.

use super::bisimulation::{Proof, Verdict};
use super::foundation::{role, Foundation};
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
    /// Name of the value in the host seed (the `core` foundation).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
            Self::Both => "both",
            Self::Neither => "neither",
        }
    }

    /// Position of the value in [`Foundation::verdicts`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::True => 0,
            Self::False => 1,
            Self::Both => 2,
            Self::Neither => 3,
        }
    }

    /// The foundation role that names this value.
    #[must_use]
    pub const fn role(self) -> &'static str {
        match self {
            Self::True => role::EVIDENCE_FOR,
            Self::False => role::EVIDENCE_AGAINST,
            Self::Both => role::EVIDENCE_BOTH,
            Self::Neither => role::EVIDENCE_NONE,
        }
    }

    /// Name of the value under `foundation`.
    #[must_use]
    pub fn word(self, foundation: &Foundation) -> &str {
        foundation.word(self.role())
    }

    /// Verdict the value earns under `foundation` when the derivation
    /// reached a fixed point.
    #[must_use]
    pub const fn verdict(self, foundation: &Foundation) -> Verdict {
        foundation.verdicts()[self.index()]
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
        let against_evidence = self.solutions(&negation(goal, self.network.foundation()));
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
    /// Under the default foundation:
    ///
    /// * `proven` when the goal is derivable (trace lists the steps);
    /// * `refuted` when its negation is derivable and it is not;
    /// * `unknown` with reason `not-derivable-within-axioms` when a fixed
    ///   point is reached without deriving either, or `resource-bound`
    ///   when a bound was hit first: the fact or round bound stopped the
    ///   run, or conclusions beyond the depth bound were cut on the way.
    ///   Contradictory evidence yields `unknown` with reason `both`.
    ///
    /// Another foundation may map the four evidence states to other
    /// verdicts; the reasons stay the same, and a derivation cut by the
    /// bound without evidence is `unknown` under every foundation.
    #[must_use]
    pub fn prove(&self, goal: &Duplet) -> Proof {
        let foundation = self.network.foundation();
        let eval = self.evaluate(goal);
        let mut trace = Vec::new();
        match eval.value {
            Belnap::True | Belnap::Both => {
                let instance = eval
                    .for_evidence
                    .first()
                    .map_or_else(|| goal.clone(), |s| super::pattern::apply_duplet(goal, s));
                for step in self.explain(&instance).iter().rev() {
                    // An anonymous link is written in parentheses already.
                    let premises: Vec<String> = step
                        .premises
                        .iter()
                        .map(|p| {
                            if p.is_anonymous() {
                                p.to_string()
                            } else {
                                format!("({p})")
                            }
                        })
                        .collect();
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
            Belnap::False => trace.push(format!("{} holds", negation(goal, foundation))),
            Belnap::Neither => {}
        }
        let mapped = eval.value.verdict(foundation);
        let (verdict, reason) = match (eval.value, &eval.stop) {
            (Belnap::True, _) => (mapped, "derived"),
            (Belnap::False, _) => (mapped, "negation-derived"),
            (Belnap::Both, _) => (mapped, "both"),
            // A closure that cut conclusions at the depth bound is not the
            // whole closure, so absence from it proves nothing.
            (Belnap::Neither, Stop::FixedPoint) if self.truncated == 0 => {
                (mapped, "not-derivable-within-axioms")
            }
            (Belnap::Neither, _) => (Verdict::Unknown, "resource-bound"),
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

/// How many instances a universal proof lists before summarising the
/// rest, unless the caller asks for another limit.
pub const LISTED: usize = 8;

impl Derivation {
    /// Prove a universally quantified statement about this saturated
    /// network: *whenever the premises match, the conclusions hold*.
    ///
    /// The statement has the shape of a rule, and proving it is checking
    /// that the rule is admissible: every instance of the premises in the
    /// closure already has its conclusions in the closure. Variables that
    /// occur only in a conclusion are existential, so
    /// `($x: $t $x) ($t: $u $t)` reads "every type in use is itself
    /// defined". Facts that still contain variables (pattern shapes, rule
    /// bodies) are schemas, not instances, and are skipped.
    ///
    /// The four evidence states of the statement are read off its
    /// instances and earn their verdict from the foundation, exactly as
    /// for a single goal:
    ///
    /// * every conclusion holds (or there is no instance at all): evidence
    ///   *for*, reason `derived`;
    /// * some instance has a conclusion whose negation is derived and
    ///   which is not derived itself: evidence *against*, reason
    ///   `negation-derived`, the counterexample is in the trace;
    /// * otherwise some conclusion is simply missing: no evidence, reason
    ///   `not-derivable-within-axioms`, the counterexample is in the trace;
    /// * otherwise some conclusion is both derived and denied: reason
    ///   `both`.
    ///
    /// Conclusions that keep variables after an instance is substituted are
    /// existential and are read together: they hold when the closure has
    /// one joint instance of them all. No fact denies an existential, so
    /// such conclusions are either derived or not derivable.
    ///
    /// A statement about *all* instances can only be read off a complete
    /// closure. When the derivation was stopped by a bound, or conclusions
    /// were cut at the depth bound, the answer is `unknown` with reason
    /// `resource-bound` under every foundation.
    #[must_use]
    pub fn entails(&self, premises: &[Duplet], conclusions: &[Duplet]) -> Proof {
        self.entails_listing(premises, conclusions, LISTED)
    }

    /// Like [`Self::entails`], listing up to `listed` instances in the
    /// trace instead of the default [`LISTED`].
    #[must_use]
    pub fn entails_listing(
        &self,
        premises: &[Duplet],
        conclusions: &[Duplet],
        listed: usize,
    ) -> Proof {
        let foundation = self.network.foundation();
        let instances: Vec<Substitution> = self
            .network
            .query(premises)
            .into_iter()
            .filter(|s| s.values().all(super::term::Term::is_ground))
            .collect();
        let show = |s: &Substitution| -> String {
            let shown: Vec<String> = premises
                .iter()
                .map(|p| super::pattern::apply_duplet(p, s).to_term().to_string())
                .collect();
            shown.join(" ")
        };
        let mut trace = vec![format!(
            "{} {} of the premises",
            instances.len(),
            if instances.len() == 1 {
                "instance"
            } else {
                "instances"
            }
        )];
        let mut holds: Vec<String> = Vec::new();
        // Counterexamples by kind: denied, missing, contested.
        let mut failures: [Vec<String>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for subst in &instances {
            let mut worst: Option<(usize, String)> = None;
            let mut note = |kind: usize, line: String| {
                if worst.as_ref().is_none_or(|(k, _)| kind < *k) {
                    worst = Some((kind, line));
                }
            };
            // Conclusions that still carry variables are existential and
            // share those variables: they hold when the closure has one
            // joint instance of them all.
            let mut open: Vec<Duplet> = Vec::new();
            for conclusion in conclusions {
                let goal = super::pattern::apply_duplet(conclusion, subst);
                if !goal.is_ground() {
                    open.push(goal);
                    continue;
                }
                match self.evaluate(&goal).value {
                    Belnap::True => {}
                    Belnap::False => note(
                        0,
                        format!("{} but {} holds", show(subst), negation(&goal, foundation)),
                    ),
                    Belnap::Neither => note(
                        1,
                        format!("{} but {} is not derivable", show(subst), goal.to_term()),
                    ),
                    Belnap::Both => note(
                        2,
                        format!(
                            "{} and {} is both derived and denied",
                            show(subst),
                            goal.to_term()
                        ),
                    ),
                }
            }
            if !open.is_empty() && self.network.query(&open).is_empty() {
                let wanted: Vec<String> = open.iter().map(|g| g.to_term().to_string()).collect();
                note(
                    1,
                    format!("{} but {} is not derivable", show(subst), wanted.join(" ")),
                );
            }
            match worst {
                Some((kind, line)) => failures[kind].push(line),
                None => holds.push(format!("{} holds", show(subst))),
            }
        }
        let (value, lines) = match &failures {
            [denied, _, _] if !denied.is_empty() => (Belnap::False, denied),
            [_, missing, _] if !missing.is_empty() => (Belnap::Neither, missing),
            [_, _, contested] if !contested.is_empty() => (Belnap::Both, contested),
            _ => (Belnap::True, &holds),
        };
        trace.extend(lines.iter().take(listed).cloned());
        if lines.len() > listed {
            trace.push(format!("and {} more", lines.len() - listed));
        }
        if instances.is_empty() {
            trace.push("holds vacuously".to_owned());
        }
        let complete = self.stop == Stop::FixedPoint && self.truncated == 0;
        let (verdict, reason) = if complete {
            let reason = match value {
                Belnap::True => "derived",
                Belnap::False => "negation-derived",
                Belnap::Both => "both",
                Belnap::Neither => "not-derivable-within-axioms",
            };
            (value.verdict(foundation), reason)
        } else {
            trace.push(
                "the closure is incomplete, so a statement about every instance stays open"
                    .to_owned(),
            );
            (Verdict::Unknown, "resource-bound")
        };
        Proof {
            verdict,
            reason: reason.to_owned(),
            trace,
        }
    }
}

impl Network {
    /// Prove a universally quantified statement; see
    /// [`Derivation::entails`].
    #[must_use]
    pub fn entails(&self, premises: &[Duplet], conclusions: &[Duplet], bounds: Bounds) -> Proof {
        self.saturate(bounds).entails(premises, conclusions)
    }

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
#[path = "../../tests/internal/kernel/prover.rs"]
mod tests;
