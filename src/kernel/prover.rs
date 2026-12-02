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
            "liar-a: rule (liar: true liar) (not (liar: true liar))\nliar-b: rule (not (liar: true liar)) (liar: true liar)\nsky: blue sky\n",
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
        let n = net("rdfs9: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n");
        let bounds = Bounds::default();
        let proven = n.prove(&fact("a", "c", "a"), bounds);
        assert_eq!(proven.verdict, Verdict::Proven);
        assert!(proven.trace[0].contains("by rdfs9"));
        let unknown = n.prove(&fact("c", "a", "c"), bounds);
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(unknown.reason, "not-derivable-within-axioms");
        let growing = net("succ: rule (nat $n) (nat (s $n))\n(nat zero)\n");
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

    #[test]
    fn the_foundation_names_values_and_maps_verdicts() {
        let text = "closed: foundation closed\n  extends core\n  negation no\n  evidence-none absent\n  verdict-none refuted\n  verdict-both proven\n";
        let mut n = Network::new();
        n.absorb("foundations", text).unwrap();
        n.use_foundation("closed").unwrap();
        n.absorb("facts", "p: true p\nr: true r\n(no (r: true r))\n")
            .unwrap();
        let bounds = n.bounds();
        let absent = n.evaluate(&fact("q", "true", "q"), bounds);
        assert_eq!(absent.value.word(n.foundation()), "absent");
        // Closed world: not derivable at a fixed point means refuted.
        let closed = n.prove(&fact("q", "true", "q"), bounds);
        assert_eq!(closed.verdict, Verdict::Refuted);
        assert_eq!(closed.reason, "not-derivable-within-axioms");
        // Paraconsistent: contradictory evidence still proves.
        let both = n.prove(&fact("r", "true", "r"), bounds);
        assert_eq!(both.verdict, Verdict::Proven);
        assert_eq!(both.reason, "both");
        // The bound is never overridden: no foundation can turn a cut
        // derivation into a refutation.
        n.absorb("growing", "succ: rule (nat $n) (nat (s $n))\n(nat zero)\n")
            .unwrap();
        let cut = n.prove(
            &fact("q", "true", "q"),
            Bounds {
                max_facts: 3,
                max_rounds: 64,
                max_depth: 64,
            },
        );
        assert_eq!(cut.verdict, Verdict::Unknown);
        assert_eq!(cut.reason, "resource-bound");
        // Nor a closure that reached a fixed point only because conclusions
        // beyond the depth bound were cut.
        let deep = n.saturate(bounds);
        assert_eq!(deep.stop, Stop::FixedPoint);
        assert!(deep.truncated > 0);
        let deep = deep.prove(&fact("q", "true", "q"));
        assert_eq!(deep.verdict, Verdict::Unknown);
        assert_eq!(deep.reason, "resource-bound");
    }

    fn statement(text: &str, n: &Network) -> (Vec<Duplet>, Vec<Duplet>) {
        crate::kernel::rules::statement_of(
            &crate::kernel::network::parse_term(text).unwrap(),
            n.foundation(),
        )
        .unwrap()
    }

    #[test]
    fn universal_statements_are_admissible_rules() {
        let n = net(
            "type: type type\nconcept: type concept\nclass: type class\npattern: type pattern\nlabel: pattern ($l: $w $c)\n",
        );
        let bounds = n.bounds();
        // Every type in use is itself defined ($u is existential).
        let (p, c) = statement("($x: $t $x) ($t: $u $t)", &n);
        let closed = n.entails(&p, &c, bounds);
        assert_eq!(closed.verdict, Verdict::Proven);
        assert_eq!(closed.reason, "derived");
        // The definition of `label` is not an instance: its content is a shape,
        // not `label` itself.
        assert_eq!(closed.trace[0], "4 instances of the premises");
        let open = net("a: b a\n");
        let (p, c) = statement("($x: $t $x) ($t: $u $t)", &open);
        let gap = open.entails(&p, &c, bounds);
        assert_eq!(gap.verdict, Verdict::Unknown);
        assert_eq!(gap.reason, "not-derivable-within-axioms");
        assert_eq!(gap.trace[1], "(a: b a) but (b: $u b) is not derivable");
    }

    #[test]
    fn universal_statements_report_counterexamples_and_bounds() {
        let n = net("a: bird a\nb: bird b\n(flies a)\n(not (flies b))\n");
        let bounds = n.bounds();
        let (p, c) = statement("($x: bird $x) (flies $x)", &n);
        let refuted = n.entails(&p, &c, bounds);
        assert_eq!(refuted.verdict, Verdict::Refuted);
        assert_eq!(refuted.reason, "negation-derived");
        assert_eq!(refuted.trace[1], "(b: bird b) but (not (flies b)) holds");
        // No instance at all: vacuously true.
        let (p, c) = statement("($x: fish $x) (flies $x)", &n);
        let vacuous = n.entails(&p, &c, bounds);
        assert_eq!(vacuous.verdict, Verdict::Proven);
        assert_eq!(
            vacuous.trace,
            ["0 instances of the premises", "holds vacuously"]
        );
        // Several premises and several conclusions.
        let (p, c) = statement(
            "(and ($x: bird $x) (flies $x)) (and ($x: bird $x) (flies $x))",
            &n,
        );
        assert_eq!((p.len(), c.len()), (2, 2));
        assert_eq!(n.entails(&p, &c, bounds).verdict, Verdict::Proven);
        // A closure that was cut says nothing about every instance.
        let growing = net("succ: rule (nat $n) (nat (s $n))\n(nat zero)\n");
        let (p, c) = statement("(nat $n) (nat (s $n))", &growing);
        let cut = growing.entails(&p, &c, bounds);
        assert_eq!(cut.verdict, Verdict::Unknown);
        assert_eq!(cut.reason, "resource-bound");
    }

    #[test]
    fn existential_conclusions_are_read_together() {
        // `$b` is not bound by the premise: both conclusions must hold of
        // one and the same `$b`.
        let n = net(
            "kind: type kind\npart: type part\nbody: type body\nwheel: part wheel\ncar: kind car\n  has wheel\nboat: kind boat\n  has sail\nsail: body sail\n",
        );
        let bounds = n.bounds();
        let (p, c) = statement("($x: kind $x) (and ($x (has $b)) ($b: part $b))", &n);
        let apart = n.entails(&p, &c, bounds);
        assert_eq!(apart.verdict, Verdict::Unknown);
        assert_eq!(apart.reason, "not-derivable-within-axioms");
        assert_eq!(
            apart.trace[1],
            "(boat: kind boat) but (boat (has $b)) ($b: part $b) is not derivable"
        );
        // A denial elsewhere never turns an existential into a contradiction.
        let denied = net(
            "kind: type kind\npart: type part\nwheel: part wheel\ncar: kind car\n  has wheel\n(not (car (has sail)))\n",
        );
        let (p, c) = statement("($x: kind $x) (and ($x (has $b)) ($b: part $b))", &denied);
        let joined = denied.entails(&p, &c, denied.bounds());
        assert_eq!(joined.verdict, Verdict::Proven);
        assert_eq!(joined.reason, "derived");
    }

    #[test]
    fn a_statement_over_what_is_written_ignores_the_rules() {
        let n = net("bird: type bird\na: bird a\nfly: rule ($x: bird $x) (flies $x)\n");
        let (p, c) = statement("($x: bird $x) (flies $x)", &n);
        let bounds = n.bounds();
        assert_eq!(n.entails(&p, &c, bounds).verdict, Verdict::Proven);
        let stated = n.derive(&[], bounds).entails(&p, &c);
        assert_eq!(stated.verdict, Verdict::Unknown);
        assert_eq!(
            stated.trace[1],
            "(a: bird a) but (flies a) is not derivable"
        );
    }

    #[test]
    fn theorems_are_data_that_is_checked_and_never_applied() {
        let n = net(
            "theorem: type theorem\nbird: type bird\na: bird a\nall-birds-fly: theorem ($x: bird $x) (flies $x)\n",
        );
        assert_eq!(n.rules().len(), 0);
        let theorems = n.marked(&Term::name("theorem"));
        assert_eq!(theorems.len(), 1);
        assert_eq!(theorems[0].name, Term::name("all-birds-fly"));
        // Were the theorem applied as a rule it would prove itself.
        let open = n.entails(&theorems[0].premises, &theorems[0].conclusions, n.bounds());
        assert_eq!(open.verdict, Verdict::Unknown);
        let with_fact = net(
            "theorem: type theorem\nbird: type bird\na: bird a\n(flies a)\nall-birds-fly: theorem ($x: bird $x) (flies $x)\n",
        );
        let t = &with_fact.marked(&Term::name("theorem"))[0];
        let proven = with_fact.entails(&t.premises, &t.conclusions, with_fact.bounds());
        assert_eq!(proven.verdict, Verdict::Proven);
    }
}
