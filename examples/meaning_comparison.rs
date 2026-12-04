//! Compare controlled English expressions under a shared ontology profile.

use std::collections::{BTreeMap, BTreeSet};

use clap::Parser;
use meta_ontology::kernel::foundation::role;
use meta_ontology::kernel::{rules::negation, Bounds, Duplet, Network, Rule, Stop, Term};
use serde::Serialize;

const PROFILE: &str = "bird-claims-v1";
const CLASS_MEMBERSHIP: &str = "rdf.type";

#[derive(Parser)]
#[command(about = "Compare two or more expressions under the bird-claims-v1 profile")]
struct Args {
    /// One quoted argument per expression. Periods join claims within an expression.
    #[arg(required = true, num_args = 2..)]
    expressions: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum Polarity {
    Affirmed,
    Denied,
}

impl Polarity {
    const fn opposite(self) -> Self {
        match self {
            Self::Affirmed => Self::Denied,
            Self::Denied => Self::Affirmed,
        }
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize)]
struct Claim {
    subject: String,
    class: String,
    polarity: Polarity,
}

impl Claim {
    fn duplet(&self, network: &Network) -> Duplet {
        let membership = Term::pair(
            Term::name(&self.subject),
            Term::pair(Term::name(CLASS_MEMBERSHIP), Term::name(&self.class)),
        )
        .to_duplet();
        match self.polarity {
            Polarity::Affirmed => membership,
            Polarity::Denied => negation(&membership, network.foundation()),
        }
    }

    fn from_duplet(duplet: &Duplet, network: &Network) -> Self {
        let negative = duplet.source == network.foundation().term(role::NEGATION);
        let membership = if negative {
            duplet.target.to_duplet()
        } else {
            duplet.clone()
        };
        let Term::Pair(predicate, class) = &membership.target else {
            panic!("a membership consequence must have a predicate and a class");
        };
        assert_eq!(predicate.as_name(), Some(CLASS_MEMBERSHIP));
        Self {
            subject: membership.source.as_name().expect("a subject name").into(),
            class: class.as_name().expect("a class name").into(),
            polarity: if negative {
                Polarity::Denied
            } else {
                Polarity::Affirmed
            },
        }
    }
}

struct Profile {
    network: Network,
    rules: Vec<Rule>,
    subjects: BTreeMap<String, BTreeSet<String>>,
    predicates: BTreeMap<String, BTreeSet<(String, Polarity)>>,
}

fn phrase_bindings(network: &Network, role: &str) -> Vec<(String, String)> {
    network
        .with_property(&Term::name(role))
        .map(|fact| {
            let Term::Pair(_, phrase) = &fact.duplet.target else {
                unreachable!("property descriptions have a pair target");
            };
            (
                phrase.as_name().expect("a quoted phrase").into(),
                fact.duplet.source.as_name().expect("a binding name").into(),
            )
        })
        .collect()
}

impl Profile {
    fn load() -> Self {
        let network = Network::from_lino(PROFILE, include_str!("meaning_comparison/profile.lino"))
            .expect("the bundled meaning profile is valid Links Notation");
        let rdfs = Network::from_lino("rdfs", include_str!("../networks/theories/rdf.lino"))
            .expect("the bundled RDF theory is valid Links Notation");
        let mut rules = network.rules();
        rules.push(
            rdfs.rules()
                .into_iter()
                .find(|rule| rule.name.as_name() == Some("rdfs9"))
                .expect("the RDF theory defines rdfs9"),
        );
        let mut subjects = BTreeMap::<_, BTreeSet<_>>::new();
        for (phrase, subject) in phrase_bindings(&network, "subject-phrase") {
            subjects.entry(phrase).or_default().insert(subject);
        }
        let mut predicates = BTreeMap::<_, BTreeSet<_>>::new();
        for (role, polarity) in [
            ("affirmative-phrase", Polarity::Affirmed),
            ("negative-phrase", Polarity::Denied),
        ] {
            for (phrase, class) in phrase_bindings(&network, role) {
                predicates
                    .entry(phrase)
                    .or_default()
                    .insert((class, polarity));
            }
        }
        Self {
            network,
            rules,
            subjects,
            predicates,
        }
    }

    fn candidates(&self, clause: &str) -> BTreeSet<Claim> {
        let clause = clause
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        let mut claims = BTreeSet::new();
        for (at, _) in clause.match_indices(' ') {
            if let (Some(subjects), Some(predicates)) = (
                self.subjects.get(&clause[..at]),
                self.predicates.get(&clause[at + 1..]),
            ) {
                for subject in subjects {
                    for (class, polarity) in predicates {
                        claims.insert(Claim {
                            subject: subject.clone(),
                            class: class.clone(),
                            polarity: *polarity,
                        });
                    }
                }
            }
        }
        claims
    }

    fn interpret<'a>(&self, expression: &'a str, bounds: Bounds) -> Interpretation<'a> {
        let expression = expression.trim();
        let clauses = expression.strip_suffix('.').unwrap_or(expression);
        let mut asserted = BTreeSet::new();
        let mut issues = Vec::new();
        for clause in clauses.split('.').map(str::trim) {
            let candidates = self.candidates(clause);
            match candidates.len() {
                1 => asserted.extend(candidates),
                0 => issues.push(GroundingIssue::Unsupported { clause }),
                _ => issues.push(GroundingIssue::Ambiguous { clause, candidates }),
            }
        }
        if !issues.is_empty() {
            return Interpretation::Ungrounded { issues };
        }

        let mut network = self.network.clone();
        for claim in &asserted {
            network.insert(claim.duplet(&network), "expression");
        }
        let closure = network.derive(&self.rules, bounds);
        if closure.stop != Stop::FixedPoint || closure.truncated != 0 {
            return Interpretation::Bounded;
        }
        let inferred: Vec<_> = closure
            .steps
            .into_iter()
            .map(|step| Inference {
                claim: Claim::from_duplet(&step.fact, &network),
                rule: step.rule.to_string(),
            })
            .collect();
        let claims = asserted
            .iter()
            .chain(inferred.iter().map(|inference| &inference.claim))
            .cloned()
            .collect();
        Interpretation::Grounded {
            asserted,
            inferred,
            claims,
        }
    }
}

#[derive(Serialize)]
struct Inference {
    claim: Claim,
    rule: String,
}

#[derive(Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
enum GroundingIssue<'a> {
    Unsupported {
        clause: &'a str,
    },
    Ambiguous {
        clause: &'a str,
        candidates: BTreeSet<Claim>,
    },
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Interpretation<'a> {
    Grounded {
        asserted: BTreeSet<Claim>,
        inferred: Vec<Inference>,
        #[serde(skip)]
        claims: BTreeSet<Claim>,
    },
    Ungrounded {
        issues: Vec<GroundingIssue<'a>>,
    },
    Bounded,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Relation {
    Equivalent,
    LeftEntailsRight,
    RightEntailsLeft,
    Incomparable,
}

#[derive(Serialize)]
struct Comparison<'a> {
    relation: Relation,
    similarity: f64,
    shared: Vec<&'a Claim>,
    left_only: Vec<&'a Claim>,
    right_only: Vec<&'a Claim>,
    /// Claims from the left with explicitly opposite evidence on the right.
    conflicts: Vec<&'a Claim>,
}

fn compare<'a>(
    left: &'a Interpretation<'_>,
    right: &'a Interpretation<'_>,
) -> Option<Comparison<'a>> {
    let (
        Interpretation::Grounded { claims: left, .. },
        Interpretation::Grounded { claims: right, .. },
    ) = (left, right)
    else {
        return None;
    };
    let shared: Vec<_> = left.intersection(right).collect();
    let left_only: Vec<_> = left.difference(right).collect();
    let right_only: Vec<_> = right.difference(left).collect();
    let relation = match (left_only.is_empty(), right_only.is_empty()) {
        (true, true) => Relation::Equivalent,
        (false, true) => Relation::LeftEntailsRight,
        (true, false) => Relation::RightEntailsLeft,
        (false, false) => Relation::Incomparable,
    };
    let conflicts = left
        .iter()
        .filter(|claim| {
            right.contains(&Claim {
                polarity: claim.polarity.opposite(),
                ..(*claim).clone()
            })
        })
        .collect();
    let union_size = shared.len() + left_only.len() + right_only.len();
    // Both closures contain an assertion. With the bundled profile there are
    // at most 32 distinct signed claims across both expressions.
    let count = |size| f64::from(u32::try_from(size).expect("a finite claim count"));
    Some(Comparison {
        relation,
        similarity: count(shared.len()) / count(union_size),
        shared,
        left_only,
        right_only,
        conflicts,
    })
}

#[derive(Serialize)]
struct Pair<'a> {
    left: usize,
    right: usize,
    comparison: Option<Comparison<'a>>,
}

fn pairs<'a>(expressions: &'a [Interpretation<'_>]) -> Vec<Pair<'a>> {
    let mut pairs = Vec::new();
    for (left, interpretation) in expressions.iter().enumerate() {
        for (right, other) in expressions.iter().enumerate().skip(left + 1) {
            pairs.push(Pair {
                left,
                right,
                comparison: compare(interpretation, other),
            });
        }
    }
    pairs
}

#[derive(Serialize)]
struct Report<'a> {
    profile: &'a str,
    expressions: &'a [String],
    meanings: &'a [Interpretation<'a>],
    pairs: Vec<Pair<'a>>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Args { expressions } = Args::parse();
    let profile = Profile::load();
    let meanings: Vec<_> = expressions
        .iter()
        .map(|text| profile.interpret(text, profile.network.bounds()))
        .collect();
    let report = Report {
        profile: PROFILE,
        expressions: &expressions,
        meanings: &meanings,
        pairs: pairs(&meanings),
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
#[path = "../rust/tests/internal/meaning_comparison.rs"]
mod tests;
