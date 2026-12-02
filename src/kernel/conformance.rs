//! Self-hosted conformance corpus.
//!
//! A conformance file is ordinary Links Notation in the indented style:
//!
//! ```text
//! case: self-loops-are-bisimilar
//!   given: k
//!     a: a a
//!     b: b b
//!   expect: (equivalent a b) proven
//! ```
//!
//! `case: name` opens a case, `given: ctx` opens a context whose indented
//! statements are asserted, `include: ctx` pulls a context from the base
//! network (for example a theory file), and `expect: (query ...) value`
//! states what the kernel must answer. Every runtime (Rust, JS/WASM, ...)
//! runs the same files, so the corpus, not the implementation, defines the
//! semantics.

use std::fmt::Write as _;

use links_notation::LiNo;

use super::bisimulation::Mode;
use super::merge::{merge, Policy};
use super::network::{desugar, nest, parse_document, term_of, KernelError, Network};
use super::rules::{Bounds, Derivation, Stop};
use super::term::{Duplet, Term};

/// One expectation inside a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expectation {
    /// The query, e.g. `(equivalent a b)`.
    pub query: Term,
    /// The expected answer, e.g. `proven`.
    pub expected: Term,
}

/// A parsed conformance case.
#[derive(Clone, Debug)]
pub struct Case {
    /// Case name.
    pub name: String,
    /// Facts asserted by the case (plus included base contexts).
    pub network: Network,
    /// Expectations in file order.
    pub expectations: Vec<Expectation>,
    /// Resource bounds for rule evaluation (`bounds: facts rounds depth`).
    pub bounds: Bounds,
}

/// The outcome of one expectation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// Query as written.
    pub query: String,
    /// Expected answer as written.
    pub expected: String,
    /// Actual answer (or an error message).
    pub actual: String,
    /// Whether expected and actual agree.
    pub ok: bool,
}

/// The outcome of one case.
#[derive(Clone, Debug)]
pub struct CaseResult {
    /// Case name.
    pub name: String,
    /// Checks in file order.
    pub checks: Vec<Check>,
}

impl CaseResult {
    /// True when every check passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|c| c.ok)
    }
}

/// The outcome of a whole suite.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Case results in file order.
    pub cases: Vec<CaseResult>,
}

impl Report {
    /// Number of checks that passed.
    #[must_use]
    pub fn passed(&self) -> usize {
        self.cases
            .iter()
            .flat_map(|c| &c.checks)
            .filter(|c| c.ok)
            .count()
    }

    /// Number of checks that failed.
    #[must_use]
    pub fn failed(&self) -> usize {
        self.cases
            .iter()
            .flat_map(|c| &c.checks)
            .filter(|c| !c.ok)
            .count()
    }

    /// True when nothing failed and at least one check ran.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.failed() == 0 && self.passed() > 0
    }

    /// Human-readable summary, one line per failing check plus totals.
    #[must_use]
    pub fn summary(&self) -> String {
        let mut out = String::new();
        for case in &self.cases {
            let mark = if case.passed() { "ok" } else { "FAIL" };
            let _ = writeln!(out, "{mark} {}", case.name);
            for c in case.checks.iter().filter(|c| !c.ok) {
                let _ = writeln!(
                    out,
                    "  {} expected {} got {}",
                    c.query, c.expected, c.actual
                );
            }
        }
        let _ = writeln!(
            out,
            "{} cases, {} checks passed, {} failed",
            self.cases.len(),
            self.passed(),
            self.failed()
        );
        out
    }
}

fn is_link_named(node: &LiNo<String>, name: &str) -> bool {
    matches!(node, LiNo::Link { id: Some(id), .. } if id == name)
}

fn single_ref(values: &[LiNo<String>]) -> Option<String> {
    match values {
        [LiNo::Ref(r)] => Some(r.clone()),
        _ => None,
    }
}

/// Parse a conformance document into cases. `base` supplies contexts for
/// `include:` lines.
pub fn parse_cases(name: &str, text: &str, base: &Network) -> Result<Vec<Case>, KernelError> {
    let nodes = parse_document(name, text)?;
    let mut cases: Vec<Case> = Vec::new();
    for node in &nodes {
        match node {
            LiNo::Link {
                id: Some(id),
                values,
            } if id == "case" => {
                let case_name = single_ref(values).ok_or_else(|| {
                    KernelError::Invalid(format!("`{name}`: case needs one name"))
                })?;
                cases.push(Case {
                    name: case_name,
                    network: Network::new(),
                    expectations: Vec::new(),
                    bounds: Bounds::default(),
                });
            }
            LiNo::Link { id: None, values } if values.len() == 2 => {
                let case = cases.last_mut().ok_or_else(|| {
                    KernelError::Invalid(format!("`{name}`: statement before any case"))
                })?;
                section(name, case, base, &values[0], &values[1])?;
            }
            other => {
                return Err(KernelError::Invalid(format!(
                    "`{name}`: unexpected top-level statement {}",
                    term_of(other)
                )))
            }
        }
    }
    Ok(cases)
}

fn section(
    file: &str,
    case: &mut Case,
    base: &Network,
    parent: &LiNo<String>,
    child: &LiNo<String>,
) -> Result<(), KernelError> {
    if is_link_named(parent, "case") {
        return match child {
            LiNo::Link {
                id: Some(id),
                values,
            } if id == "given" => {
                single_ref(values).ok_or_else(|| {
                    KernelError::Invalid(format!("`{file}`: given needs a context name"))
                })?;
                Ok(())
            }
            LiNo::Link {
                id: Some(id),
                values,
            } if id == "include" => {
                let ctx = single_ref(values).ok_or_else(|| {
                    KernelError::Invalid(format!("`{file}`: include needs a context name"))
                })?;
                let included = base.restrict(&[ctx.as_str()]);
                if included.is_empty() {
                    return Err(KernelError::NotFound(format!(
                        "`{file}`: context `{ctx}` to include"
                    )));
                }
                for f in included.facts() {
                    case.network.insert(f.duplet.clone(), &f.context);
                }
                Ok(())
            }
            LiNo::Link {
                id: Some(id),
                values,
            } if id == "bounds" => {
                let numbers: Vec<usize> = values
                    .iter()
                    .map(|v| term_of(v).to_string().parse::<usize>())
                    .collect::<Result<_, _>>()
                    .map_err(|e| KernelError::Invalid(format!("`{file}`: bounds: {e}")))?;
                if let [facts, rounds, depth] = numbers[..] {
                    case.bounds = Bounds {
                        max_facts: facts,
                        max_rounds: rounds,
                        max_depth: depth,
                    };
                    Ok(())
                } else {
                    Err(KernelError::Invalid(format!(
                        "`{file}`: bounds needs `facts rounds depth`"
                    )))
                }
            }
            LiNo::Link {
                id: Some(id),
                values,
            } if id == "expect" && values.len() >= 2 => {
                case.expectations.push(Expectation {
                    query: term_of(&values[0]),
                    expected: nest(values[1..].iter().map(term_of).collect()),
                });
                Ok(())
            }
            other => Err(KernelError::Invalid(format!(
                "`{file}`: case `{}` has unexpected section {}",
                case.name,
                term_of(other)
            ))),
        };
    }
    if let LiNo::Link { id: None, values } = parent {
        if values.len() == 2 && is_link_named(&values[0], "case") {
            if let LiNo::Link {
                id: Some(id),
                values: given,
            } = &values[1]
            {
                if id == "given" {
                    if let Some(ctx) = single_ref(given) {
                        for d in desugar(std::slice::from_ref(child)) {
                            case.network.insert(d, &ctx);
                        }
                        return Ok(());
                    }
                }
            }
        }
    }
    Err(KernelError::Invalid(format!(
        "`{file}`: case `{}` has a statement at an unexpected depth: {}",
        case.name,
        term_of(child)
    )))
}

fn arg_name<'a>(args: &[&'a Term], i: usize) -> Result<&'a str, KernelError> {
    args.get(i)
        .and_then(|t| t.as_name())
        .ok_or_else(|| KernelError::Invalid(format!("missing argument {i}")))
}

fn arg_term<'a>(args: &[&'a Term], i: usize) -> Result<&'a Term, KernelError> {
    args.get(i)
        .copied()
        .ok_or_else(|| KernelError::Invalid(format!("missing argument {i}")))
}

fn mode_arg(args: &[&Term], i: usize) -> Mode {
    match args.get(i).and_then(|t| t.as_name()) {
        Some("named") => Mode::Named,
        _ => Mode::Structural,
    }
}

fn pattern_arg(args: &[&Term], i: usize) -> Result<Duplet, KernelError> {
    Ok(arg_term(args, i)?.to_duplet())
}

/// Answer a query against a case network. Every answer is a term rendered
/// as text so that it can be compared with the expectation as written.
pub fn answer(net: &Network, query: &Term) -> Result<String, KernelError> {
    answer_cached(net, query, &mut None)
}

/// Like [`answer`], reusing (and filling) `saturated`, the network's rule
/// closure, so that one case with many `prove` expectations saturates once.
pub fn answer_cached(
    net: &Network,
    query: &Term,
    saturated: &mut Option<Derivation>,
) -> Result<String, KernelError> {
    answer_bounded(net, query, Bounds::default(), saturated)
}

/// The rule closure of `net`, computed on first use and then reused.
fn closure<'a>(
    saturated: &'a mut Option<Derivation>,
    net: &Network,
    bounds: Bounds,
) -> &'a Derivation {
    saturated.get_or_insert_with(|| net.saturate(bounds))
}

/// Like [`answer_cached`] with explicit resource bounds for the rules.
pub fn answer_bounded(
    net: &Network,
    query: &Term,
    bounds: Bounds,
    saturated: &mut Option<Derivation>,
) -> Result<String, KernelError> {
    let items = query.flatten_list();
    let kind = items
        .first()
        .and_then(|t| t.as_name())
        .ok_or_else(|| KernelError::Invalid(format!("query `{query}` has no kind")))?;
    let args = &items[1..];
    let text = match kind {
        "count" => {
            if args.is_empty() {
                net.len().to_string()
            } else {
                net.restrict(&[arg_name(args, 0)?]).len().to_string()
            }
        }
        "contains" => net
            .contains(&pattern_arg(args, 0)?.normalized())
            .to_string(),
        "equivalent" => {
            let proof =
                net.prove_equivalent(arg_term(args, 0)?, arg_term(args, 1)?, mode_arg(args, 2));
            proof.verdict.as_str().to_owned()
        }
        "same-shape" => {
            let a = net.restrict(&[arg_name(args, 0)?]);
            let b = net.restrict(&[arg_name(args, 1)?]);
            a.bisimilar(&b, mode_arg(args, 2)).to_string()
        }
        "hash" => net.canonical_hash(mode_arg(args, 0)),
        "prove" => closure(saturated, net, bounds)
            .prove(&pattern_arg(args, 0)?)
            .verdict
            .as_str()
            .to_owned(),
        "reason" => {
            closure(saturated, net, bounds)
                .prove(&pattern_arg(args, 0)?)
                .reason
        }
        "value" => closure(saturated, net, bounds)
            .evaluate(&pattern_arg(args, 0)?)
            .value
            .as_str()
            .to_owned(),
        "value-in" => {
            let last = args.len().saturating_sub(1);
            let contexts: Vec<&str> = (0..last)
                .map(|i| arg_name(args, i))
                .collect::<Result<_, _>>()?;
            net.evaluate_in(&contexts, &pattern_arg(args, last)?, bounds)
                .value
                .as_str()
                .to_owned()
        }
        "derived" => closure(saturated, net, bounds).steps.len().to_string(),
        "truncated" => closure(saturated, net, bounds).truncated.to_string(),
        "stop" => match closure(saturated, net, bounds).stop {
            Stop::FixedPoint => "fixed-point".to_owned(),
            Stop::Bound { .. } => "bound".to_owned(),
        },
        "is-a" => net.is_a(arg_term(args, 0)?, arg_term(args, 1)?).to_string(),
        "conforms" => net
            .conforms(arg_term(args, 0)?, arg_term(args, 1)?)
            .to_string(),
        "supertypes" => {
            let ts = net.supertypes(arg_term(args, 0)?);
            if ts.is_empty() {
                "none".to_owned()
            } else {
                nest(ts).to_string()
            }
        }
        "render" => {
            let lex = net.lexicon(arg_name(args, 0)?);
            let d = pattern_arg(args, 1)?;
            lex.render(&Network::from_duplet(d))
                .duplets()
                .iter()
                .next()
                .map_or_else(String::new, |d| d.to_term().to_string())
        }
        "lossless" | "missing" => {
            let lex = net.lexicon(arg_name(args, 0)?);
            let report = lex.check(&net.restrict(&[arg_name(args, 1)?]));
            if kind == "lossless" {
                report.lossless.to_string()
            } else {
                report.missing.len().to_string()
            }
        }
        "merge-conflicts" | "merge-contains" => {
            let policy = Policy::from_network(net);
            let mut inputs = Vec::new();
            let count = if kind == "merge-conflicts" {
                args.len()
            } else {
                args.len() - 1
            };
            for i in 0..count {
                let ctx = arg_name(args, i)?;
                inputs.push((ctx.to_owned(), net.restrict(&[ctx])));
            }
            let merged = merge(&inputs, &policy);
            if kind == "merge-conflicts" {
                merged.conflicts.len().to_string()
            } else {
                merged
                    .network
                    .contains(&pattern_arg(args, count)?.normalized())
                    .to_string()
            }
        }
        other => {
            return Err(KernelError::Invalid(format!(
                "unknown query kind `{other}`"
            )))
        }
    };
    Ok(text)
}

impl Network {
    /// A network holding one duplet, in context `x`.
    #[must_use]
    pub fn from_duplet(d: Duplet) -> Self {
        let mut n = Self::new();
        n.insert(d, "x");
        n
    }
}

/// Run every case.
#[must_use]
pub fn run_cases(cases: &[Case]) -> Report {
    let mut report = Report::default();
    for case in cases {
        let mut saturated = None;
        let checks = case
            .expectations
            .iter()
            .map(|e| {
                let expected = e.expected.to_string();
                let actual = answer_bounded(&case.network, &e.query, case.bounds, &mut saturated)
                    .unwrap_or_else(|err| format!("error: {err}"));
                Check {
                    query: e.query.to_string(),
                    expected: expected.clone(),
                    ok: actual == expected,
                    actual,
                }
            })
            .collect();
        report.cases.push(CaseResult {
            name: case.name.clone(),
            checks,
        });
    }
    report
}

/// Parse and run a conformance document.
pub fn run_document(name: &str, text: &str, base: &Network) -> Result<Report, KernelError> {
    Ok(run_cases(&parse_cases(name, text, base)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUITE: &str = "case: self-loops\n  given: k\n    a: a a\n    b: b b\n  expect: (equivalent a b) proven\n  expect: (equivalent a b named) refuted\n  expect: (count k) 2\n  expect: (count) 2\ncase: rules\n  given: t\n    rdfs9: rule rdfs9\n    rdfs9: (($x: $c $x) ($c: $d $c)) ($x: $d $x)\n    a: b a\n    b: c b\n  expect: (prove (a: c a)) proven\n  expect: (prove (c: a c)) unknown\n  expect: (reason (c: a c)) not-derivable-within-axioms\n  expect: (is-a a c) true\n  expect: (derived) 1\n";

    #[test]
    fn parses_and_runs() {
        let report = run_document("t", SUITE, &Network::new()).unwrap();
        assert!(report.ok(), "{}", report.summary());
        assert_eq!(report.cases.len(), 2);
        assert_eq!(report.passed(), 9);
    }

    #[test]
    fn reports_failures_and_includes() {
        let base = Network::from_lino("theory", "set: type set\n").unwrap();
        let text = "case: inc\n  include: theory\n  given: more\n    (not (x: y x))\n  expect: (count) 2\n  expect: (count theory) 1\n  expect: (value (x: y x)) true\n  expect: (contains (set: type set)) true\n";
        let report = run_document("t", text, &base).unwrap();
        assert_eq!(report.passed(), 3);
        assert_eq!(report.failed(), 1);
        assert!(report.summary().contains("expected true got false"));
        assert!(matches!(
            run_document("t", "case: x\n  include: nope\n", &base),
            Err(KernelError::NotFound(_))
        ));
        assert!(matches!(
            run_document("t", "a: b c\n", &base),
            Err(KernelError::Invalid(_))
        ));
    }

    #[test]
    fn merge_and_render_queries() {
        let text = "case: m\n  given: policy\n    exclusive: foundation anti-foundation\n    ru: lexicon ru\n    ru.set: множество set\n    ru.type: тип type\n  given: zfc\n    set: type set\n    foundation: axiom foundation\n  given: afa\n    set: type set\n    anti-foundation: axiom anti-foundation\n  expect: (merge-conflicts zfc afa) 1\n  expect: (merge-contains zfc afa (zfc.foundation: axiom zfc.foundation)) true\n  expect: (merge-contains zfc afa (set: type set)) true\n  expect: (render ru (set: type set)) (множество: тип множество)\n  expect: (lossless ru zfc) true\n  expect: (missing ru zfc) 2\n  expect: (same-shape zfc afa) true\n";
        let report = run_document("t", text, &Network::new()).unwrap();
        assert!(report.ok(), "{}", report.summary());
    }
}
