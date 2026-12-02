//! Self-hosted conformance corpus.
//!
//! A conformance file is ordinary Links Notation in the indented style:
//!
//! ```text
//! case self-loops-are-bisimilar
//!   given k
//!     a: a a
//!     b: b b
//!   expect (equivalent a b) proven
//! ```
//!
//! `case name` opens a case, `given ctx` opens a context whose indented
//! statements are asserted, `include ctx` pulls a context from the base
//! network (for example a theory file), `bounds facts rounds depth` sets
//! the resource bounds, `foundation name` switches the foundation the
//! following statements are read and evaluated under, and
//! `expect (query ...) value` states what the kernel must answer. None of
//! these lines defines a name, so none of them carries a colon: a colon is
//! reserved for definitions, and a name is defined once.
//!
//! Every runtime (Rust, JS/WASM, ...) runs the same files, so the corpus,
//! not the implementation, defines the semantics.

use std::fmt::Write as _;
use std::sync::Arc;

use links_notation::LiNo;

use super::bisimulation::Mode;
use super::bisimulation::Verdict;
use super::foundation::{Foundation, Status};
use super::merge::{merge, Policy};
use super::network::{nest, parse_document, statements_of, term_of, KernelError, Network};
use super::rules::{patterns_of, Bounds, Derivation, Stop};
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
    /// Resource bounds for rule evaluation (`bounds facts rounds depth`);
    /// the bounds of the case's foundation when the case does not say.
    pub bounds: Option<Bounds>,
}

impl Case {
    /// The bounds the case runs under.
    #[must_use]
    pub fn effective_bounds(&self) -> Bounds {
        self.bounds.unwrap_or_else(|| self.network.bounds())
    }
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

/// The words of an anonymous list headed by the bare word `head`:
/// `(given k)` is `Some([k])` for the head `given`.
fn headed<'a>(node: &'a LiNo<String>, head: &str) -> Option<&'a [LiNo<String>]> {
    match node {
        LiNo::Link { id: None, values } => match values.split_first() {
            Some((LiNo::Ref(first), rest)) if first == head => Some(rest),
            _ => None,
        },
        _ => None,
    }
}

const fn single_ref(values: &[LiNo<String>]) -> Option<&str> {
    match values {
        [LiNo::Ref(r)] => Some(r.as_str()),
        _ => None,
    }
}

/// `(case name)`.
fn is_case(node: &LiNo<String>) -> bool {
    headed(node, "case").and_then(single_ref).is_some()
}

/// The context of `((case name) (given ctx))`.
fn given_context(node: &LiNo<String>) -> Option<&str> {
    match node {
        LiNo::Link { id: None, values } => match values.as_slice() {
            [case, given] if is_case(case) => headed(given, "given").and_then(single_ref),
            _ => None,
        },
        _ => None,
    }
}

/// A statement written under a `given` line arrives as the pair
/// `(((case name) (given ctx)) statement)`, and a line indented under that
/// statement as `((((case name) (given ctx)) statement) child)`. Strip the
/// prefix: the context, and the statement as it would stand at top level.
fn given_statement(node: &LiNo<String>) -> Option<(&str, LiNo<String>)> {
    let LiNo::Link { id: None, values } = node else {
        return None;
    };
    let [parent, child] = values.as_slice() else {
        return None;
    };
    if let Some(ctx) = given_context(parent) {
        return Some((ctx, child.clone()));
    }
    let (ctx, outer) = given_statement(parent)?;
    Some((
        ctx,
        LiNo::Link {
            id: None,
            values: vec![outer, child.clone()],
        },
    ))
}

const RETIRED: [&str; 5] = ["case", "given", "include", "bounds", "expect"];

/// Parse a conformance document into cases. `base` supplies contexts for
/// `include` lines and foundations for `foundation` lines.
///
/// Every case starts under the foundation `base` is read under, as `base`
/// itself declares it: a base that carries the links defining its own
/// foundation is judged by those links, whichever host loaded it.
pub fn parse_cases(name: &str, text: &str, base: &Network) -> Result<Vec<Case>, KernelError> {
    let nodes = parse_document(name, text)?;
    let start = Foundation::resolve(base.foundation().name(), base)
        .map_or_else(|_| base.foundation_handle(), Arc::new);
    let mut cases: Vec<Case> = Vec::new();
    for node in &nodes {
        if let LiNo::Link { id: Some(id), .. } = node {
            if RETIRED.contains(&id.as_str()) {
                return Err(KernelError::Invalid(format!(
                    "`{name}`: `{id}:` defines a name called `{id}`; conformance lines carry no colon: write `{id} ...`"
                )));
            }
        }
        if let Some(case_name) = headed(node, "case").and_then(single_ref) {
            cases.push(Case {
                name: case_name.to_owned(),
                network: Network::with_foundation(Arc::clone(&start)),
                expectations: Vec::new(),
                bounds: None,
            });
            continue;
        }
        let Some(case) = cases.last_mut() else {
            return Err(KernelError::Invalid(format!(
                "`{name}`: statement before any case: {}",
                term_of(node)
            )));
        };
        if let Some((ctx, statement)) = given_statement(node) {
            let ctx = ctx.to_owned();
            let foundation = case.network.foundation_handle();
            let duplets = statements_of(&statement, &foundation).map_err(|e| {
                KernelError::Invalid(format!("`{name}`: case `{}`: {e}", case.name))
            })?;
            for d in duplets {
                case.network.insert(d, &ctx);
            }
            continue;
        }
        match node {
            LiNo::Link { id: None, values } if values.len() == 2 && is_case(&values[0]) => {
                section(name, case, base, &values[1])?;
            }
            other => {
                return Err(KernelError::Invalid(format!(
                    "`{name}`: case `{}` has a statement at an unexpected depth: {}",
                    case.name,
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
    child: &LiNo<String>,
) -> Result<(), KernelError> {
    if let Some(values) = headed(child, "given") {
        single_ref(values)
            .ok_or_else(|| KernelError::Invalid(format!("`{file}`: given needs a context name")))?;
        return Ok(());
    }
    if let Some(values) = headed(child, "include") {
        let ctx = single_ref(values).ok_or_else(|| {
            KernelError::Invalid(format!("`{file}`: include needs a context name"))
        })?;
        let included = base.restrict(&[ctx]);
        if included.is_empty() {
            return Err(KernelError::NotFound(format!(
                "`{file}`: context `{ctx}` to include"
            )));
        }
        for f in included.facts() {
            case.network.insert(f.duplet.clone(), &f.context);
        }
        return Ok(());
    }
    if let Some(values) = headed(child, "foundation") {
        let wanted = single_ref(values)
            .ok_or_else(|| KernelError::Invalid(format!("`{file}`: foundation needs a name")))?;
        // Declarations are applied in order, so what the case has stated so
        // far overrides what the base declares for the same foundation.
        let foundation = Foundation::resolve_in(wanted, &[base, &case.network])
            .map_err(|e| KernelError::Invalid(format!("`{file}`: case `{}`: {e}", case.name)))?;
        case.network.set_foundation(Arc::new(foundation));
        return Ok(());
    }
    if let Some(values) = headed(child, "bounds") {
        let numbers: Vec<usize> = values
            .iter()
            .map(|v| term_of(v).to_string().parse::<usize>())
            .collect::<Result<_, _>>()
            .map_err(|e| KernelError::Invalid(format!("`{file}`: bounds: {e}")))?;
        return if let [facts, rounds, depth] = numbers[..] {
            case.bounds = Some(Bounds {
                max_facts: facts,
                max_rounds: rounds,
                max_depth: depth,
            });
            Ok(())
        } else {
            Err(KernelError::Invalid(format!(
                "`{file}`: bounds needs `facts rounds depth`"
            )))
        };
    }
    if let Some(values) = headed(child, "expect") {
        if values.len() >= 2 {
            case.expectations.push(Expectation {
                query: term_of(&values[0]),
                expected: nest(values[1..].iter().map(term_of).collect()),
            });
            return Ok(());
        }
    }
    Err(KernelError::Invalid(format!(
        "`{file}`: case `{}` has unexpected section {}",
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
    answer_bounded(net, query, net.bounds(), saturated)
}

/// The rule closure of `net`, computed on first use and then reused.
fn closure<'a>(
    saturated: &'a mut Option<Derivation>,
    net: &Network,
    bounds: Bounds,
) -> &'a Derivation {
    saturated.get_or_insert_with(|| net.saturate(bounds))
}

/// Every query kind an `expect` line may ask. The semantics network
/// (`networks/semantics/operational.lino`) states one `query.<kind>` for
/// each of them, and the test suite keeps the two lists equal.
pub const QUERIES: [&str; 35] = [
    "count",
    "contains",
    "equivalent",
    "same-shape",
    "hash",
    "prove",
    "reason",
    "entails",
    "entails-reason",
    "instances",
    "statements",
    "unproven",
    "stated",
    "value",
    "value-in",
    "derived",
    "truncated",
    "stop",
    "is-a",
    "conforms",
    "supertypes",
    "render",
    "lossless",
    "missing",
    "merge-conflicts",
    "merge-contains",
    "render-prove",
    "render-value",
    "foundation",
    "word",
    "status",
    "self-defined",
    "reads",
    "reads-as",
    "redefinitions",
];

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
        // A universal statement: whenever the first argument matches, the
        // second holds.
        "entails" | "entails-reason" => {
            let premises = patterns_of(arg_term(args, 0)?, net.foundation());
            let conclusions = patterns_of(arg_term(args, 1)?, net.foundation());
            let proof = closure(saturated, net, bounds).entails(&premises, &conclusions);
            if kind == "entails" {
                proof.verdict.as_str().to_owned()
            } else {
                proof.reason
            }
        }
        // How many ways the patterns match the closure.
        "statements" | "unproven" => {
            let marked = net.marked(arg_term(args, 0)?);
            if kind == "statements" {
                marked.len().to_string()
            } else {
                let d = closure(saturated, net, bounds);
                marked
                    .iter()
                    .filter(|s| d.entails(&s.premises, &s.conclusions).verdict != Verdict::Proven)
                    .count()
                    .to_string()
            }
        }
        "stated" => {
            // The inner query over the links as written: no rule applied.
            let mut stated = Some(net.derive(&[], bounds));
            answer_bounded(net, arg_term(args, 0)?, bounds, &mut stated)?
        }
        "instances" => {
            let patterns = patterns_of(arg_term(args, 0)?, net.foundation());
            closure(saturated, net, bounds)
                .network
                .query(&patterns)
                .len()
                .to_string()
        }
        "value" => closure(saturated, net, bounds)
            .evaluate(&pattern_arg(args, 0)?)
            .value
            .word(net.foundation())
            .to_owned(),
        "value-in" => {
            let last = args.len().saturating_sub(1);
            let contexts: Vec<&str> = (0..last)
                .map(|i| arg_name(args, i))
                .collect::<Result<_, _>>()?;
            net.evaluate_in(&contexts, &pattern_arg(args, last)?, bounds)
                .value
                .word(net.foundation())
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
            let mut one = Network::with_foundation(net.foundation_handle());
            one.insert(d, "x");
            lex.render(&one)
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
                args.len()
                    .checked_sub(1)
                    .ok_or_else(|| KernelError::Invalid("missing argument 0".to_owned()))?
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
        // The whole network rendered into a language base, then asked to
        // prove a goal written in that base: proofs survive rewriting.
        "render-prove" | "render-value" => {
            let rendered = net.lexicon(arg_name(args, 0)?).render(net);
            let derivation = rendered.saturate(bounds);
            let goal = pattern_arg(args, 1)?;
            if kind == "render-prove" {
                derivation.prove(&goal).verdict.as_str().to_owned()
            } else {
                derivation
                    .evaluate(&goal)
                    .value
                    .word(rendered.foundation())
                    .to_owned()
            }
        }
        "foundation" => net.foundation().name().to_owned(),
        "word" | "status" => {
            let wanted = arg_name(args, 0)?;
            let binding = net
                .foundation()
                .bindings()
                .iter()
                .find(|b| b.role == wanted)
                .ok_or_else(|| {
                    KernelError::Invalid(format!("unknown foundation role `{wanted}`"))
                })?;
            if kind == "word" {
                binding.value.clone()
            } else {
                binding.status.as_str().to_owned()
            }
        }
        // Does the foundation declared as data under this name state every
        // role, and state it exactly as the host seed does?
        "self-defined" => Foundation::resolve(arg_name(args, 0)?, net).map_or_else(
            |e| format!("error: {e}"),
            |f| {
                f.bindings()
                    .iter()
                    .all(|b| b.status == Status::LinksDefined)
                    .to_string()
            },
        ),
        // How many statements does a piece of notation read as under the
        // case's foundation? `invalid` when the reader rejects it.
        "reads" => Network::from_lino_in("text", arg_name(args, 0)?, net.foundation_handle())
            .map_or_else(|_| "invalid".to_owned(), |n| n.len().to_string()),
        // Does a piece of notation read as exactly the facts of a context?
        "reads-as" => {
            let read = Network::from_lino_in("text", arg_name(args, 0)?, net.foundation_handle());
            read.map_or_else(
                |_| "invalid".to_owned(),
                |n| {
                    (n.duplets() == net.restrict(&[arg_name(args, 1).unwrap_or("")]).duplets())
                        .to_string()
                },
            )
        }
        // How many names does a piece of notation define more than once
        // among sibling statements? The single-definition style has none.
        "redefinitions" => super::network::lint("text", arg_name(args, 0)?)
            .map_or_else(|_| "invalid".to_owned(), |found| found.len().to_string()),
        other => {
            return Err(KernelError::Invalid(format!(
                "unknown query kind `{other}`"
            )))
        }
    };
    Ok(text)
}

/// Run every case.
#[must_use]
pub fn run_cases(cases: &[Case]) -> Report {
    let mut report = Report::default();
    for case in cases {
        let mut saturated = None;
        let bounds = case.effective_bounds();
        let checks = case
            .expectations
            .iter()
            .map(|e| {
                let expected = e.expected.to_string();
                let actual = answer_bounded(&case.network, &e.query, bounds, &mut saturated)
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

    const SUITE: &str = "case self-loops\n  given k\n    a: a a\n    b: b b\n  expect (equivalent a b) proven\n  expect (equivalent a b named) refuted\n  expect (count k) 2\n  expect (count) 2\ncase rules\n  given t\n    rdfs9: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\n    a: b a\n    b: c b\n  expect (prove (a: c a)) proven\n  expect (prove (c: a c)) unknown\n  expect (reason (c: a c)) not-derivable-within-axioms\n  expect (is-a a c) true\n  expect (derived) 1\n";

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
        let text = "case inc\n  include theory\n  given more\n    (not (x: y x))\n  expect (count) 2\n  expect (count theory) 1\n  expect (value (x: y x)) true\n  expect (contains (set: type set)) true\n";
        let report = run_document("t", text, &base).unwrap();
        assert_eq!(report.passed(), 3);
        assert_eq!(report.failed(), 1);
        assert!(report.summary().contains("expected true got false"));
        assert!(matches!(
            run_document("t", "case x\n  include nope\n", &base),
            Err(KernelError::NotFound(_))
        ));
        assert!(matches!(
            run_document("t", "a: b c\n", &base),
            Err(KernelError::Invalid(_))
        ));
    }

    #[test]
    fn the_retired_colon_spelling_is_explained() {
        let err = run_document("t", "case: x\n  expect: (count) 0\n", &Network::new()).unwrap_err();
        assert!(err.to_string().contains("write `case ...`"), "{err}");
    }

    #[test]
    fn merge_and_render_queries() {
        let text = "case m\n  given policy\n    exclusive\n      foundation anti-foundation\n    ru: lexicon ru\n    ru.set: множество set\n    ru.type: тип type\n  given zfc\n    set: type set\n    foundation: axiom foundation\n  given afa\n    set: type set\n    anti-foundation: axiom anti-foundation\n  expect (merge-conflicts zfc afa) 1\n  expect (merge-contains zfc afa (zfc.foundation: axiom zfc.foundation)) true\n  expect (merge-contains zfc afa (set: type set)) true\n  expect (render ru (set: type set)) (множество: тип множество)\n  expect (lossless ru zfc) true\n  expect (missing ru zfc) 2\n  expect (same-shape zfc afa) true\n";
        let report = run_document("t", text, &Network::new()).unwrap();
        assert!(report.ok(), "{}", report.summary());
    }

    #[test]
    fn every_listed_query_kind_is_answered() {
        let net = Network::from_lino("t", "a: a a\n").unwrap();
        for kind in QUERIES {
            // Without its arguments a known kind complains about them (or
            // answers); only an unknown kind is rejected by name.
            let outcome = answer_bounded(&net, &Term::name(kind), net.bounds(), &mut None);
            if let Err(e) = outcome {
                assert!(!e.to_string().contains("unknown query kind"), "{kind}: {e}");
            }
        }
        let err = answer_bounded(&net, &Term::name("nope"), net.bounds(), &mut None).unwrap_err();
        assert!(err.to_string().contains("unknown query kind `nope`"));
    }

    #[test]
    fn a_case_selects_and_declares_its_foundation() {
        let text = "case closed-world\n  given foundations\n    closed: foundation closed\n      extends core\n      negation no\n      evidence-none absent\n      verdict-none refuted\n  expect (foundation) core\n  expect (prove (q: true q)) unknown\ncase closed-world-selected\n  given foundations\n    closed: foundation closed\n      extends core\n      negation no\n      evidence-none absent\n      verdict-none refuted\n  foundation closed\n  given facts\n    p: true p\n    (no (r: true r))\n  expect (foundation) closed\n  expect (word negation) no\n  expect (status negation) user-overridden\n  expect (status rule) host-seed\n  expect (value (q: true q)) absent\n  expect (prove (q: true q)) refuted\n  expect (reason (q: true q)) not-derivable-within-axioms\n  expect (prove (r: true r)) refuted\n  expect (reason (r: true r)) negation-derived\n  expect (prove (p: true p)) proven\n";
        let report = run_document("t", text, &Network::new()).unwrap();
        assert!(report.ok(), "{}", report.summary());
        let err = run_document("t", "case x\n  foundation nope\n", &Network::new()).unwrap_err();
        assert!(err.to_string().contains("is not declared"), "{err}");
    }

    #[test]
    fn statements_nest_under_given_statements() {
        // A line indented under a definition describes the defined link: the
        // additional parent `b x` is the anonymous link `(x (b x))`, and the
        // definition of `x` stays the one link `x: a x`.
        let text = "case nested\n  given k\n    x: a x\n      b x\n  expect (count) 2\n  expect (contains (x (b x))) true\n  expect (contains (x: a x)) true\n  expect (is-a x a) true\n  expect (is-a x b) true\n  expect (reads 'x: (a x) and (b x)') 2\n  expect (reads 'x: (a x) and b') invalid\n  expect (reads-as 'x: a x' k) false\n";
        let report = run_document("t", text, &Network::new()).unwrap();
        assert!(report.ok(), "{}", report.summary());
    }
}
