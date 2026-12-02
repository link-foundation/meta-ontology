//! JSON command API shared by the CLI, the WASM build and the JS runner.
//!
//! Every runtime talks to the kernel through [`run_json`]: a request is a
//! JSON object with a `command` and arguments, the response is a JSON object
//! with `ok` and either a result or an `error`. Keeping one entry point is
//! what makes Rust/JS parity checkable.

use serde_json::{json, Map, Value};

use super::bisimulation::{Mode, Partition};
use super::conformance::run_document;
use super::merge::{merge, Policy};
use super::network::{parse_duplet, parse_term, KernelError, Network};
use super::rules::Bounds;

/// Kernel API version reported by `version`.
pub const API_VERSION: &str = "1";

/// Version of the frozen kernel itself, independent of the host crate
/// (native CLI, WASM build, ...) that embeds it. Every runtime embedding the
/// same kernel sources reports the same value.
pub const KERNEL_VERSION: &str = "1.0.0";

fn str_arg<'a>(req: &'a Map<String, Value>, key: &str) -> Result<&'a str, KernelError> {
    req.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| KernelError::Invalid(format!("missing string field `{key}`")))
}

fn opt_str<'a>(req: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    req.get(key).and_then(Value::as_str)
}

fn mode_arg(req: &Map<String, Value>) -> Mode {
    match opt_str(req, "mode") {
        Some("named") => Mode::Named,
        _ => Mode::Structural,
    }
}

fn bounds_arg(req: &Map<String, Value>) -> Bounds {
    let d = Bounds::default();
    let get = |k: &str, default: usize| {
        req.get(k)
            .and_then(Value::as_u64)
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(default)
    };
    Bounds {
        max_facts: get("max_facts", d.max_facts),
        max_rounds: get("max_rounds", d.max_rounds),
        max_depth: get("max_depth", d.max_depth),
    }
}

/// Load the `network` field: either a string (one context named `input`)
/// or an object mapping context names to documents.
fn network_arg(req: &Map<String, Value>, key: &str) -> Result<Network, KernelError> {
    let mut net = Network::new();
    match req.get(key) {
        Some(Value::String(text)) => {
            net.absorb("input", text)?;
        }
        Some(Value::Object(map)) => {
            for (ctx, text) in map {
                let text = text.as_str().ok_or_else(|| {
                    KernelError::Invalid(format!("context `{ctx}` must be a string"))
                })?;
                net.absorb(ctx, text)?;
            }
        }
        Some(Value::Array(items)) => {
            for (i, item) in items.iter().enumerate() {
                let obj = item
                    .as_object()
                    .ok_or_else(|| KernelError::Invalid(format!("input {i} must be an object")))?;
                net.absorb(str_arg(obj, "name")?, str_arg(obj, "text")?)?;
            }
        }
        Some(_) => {
            return Err(KernelError::Invalid(format!(
                "`{key}` must be a string, object or array"
            )))
        }
        None => return Err(KernelError::Invalid(format!("missing field `{key}`"))),
    }
    Ok(net)
}

fn execute(req: &Map<String, Value>) -> Result<Value, KernelError> {
    let command = str_arg(req, "command")?;
    Ok(match command {
        "version" => json!({
            "api": API_VERSION,
            "kernel": KERNEL_VERSION,
            "host": env!("CARGO_PKG_VERSION"),
        }),
        "normalize" => {
            let net = network_arg(req, "network")?;
            json!({ "lino": net.to_lino(), "sorted": net.to_sorted_lino(), "facts": net.len() })
        }
        "hash" => {
            let net = network_arg(req, "network")?;
            let partition = Partition::refine(&net, mode_arg(req));
            json!({
                "hash": super::bisimulation::hex(&partition.network_hash()),
                "mode": match partition.mode() { Mode::Structural => "structural", Mode::Named => "named" },
                "classes": partition.class_count(),
                "rounds": partition.rounds(),
                "canonical": partition.canonical_lino(&net),
            })
        }
        "equivalent" => {
            let net = network_arg(req, "network")?;
            let a = parse_term(str_arg(req, "a")?)?;
            let b = parse_term(str_arg(req, "b")?)?;
            let proof = net.prove_equivalent(&a, &b, mode_arg(req));
            json!({ "verdict": proof.verdict.as_str(), "reason": proof.reason, "trace": proof.trace })
        }
        "bisimilar" => {
            let a = network_arg(req, "a")?;
            let b = network_arg(req, "b")?;
            json!({ "bisimilar": a.bisimilar(&b, mode_arg(req)) })
        }
        "prove" => {
            let net = network_arg(req, "network")?;
            let goal = parse_duplet(str_arg(req, "goal")?)?;
            let proof = net.prove(&goal, bounds_arg(req));
            json!({ "verdict": proof.verdict.as_str(), "reason": proof.reason, "trace": proof.trace })
        }
        "value" => {
            let net = network_arg(req, "network")?;
            let goal = parse_duplet(str_arg(req, "goal")?)?;
            let contexts: Vec<&str> = req
                .get("contexts")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            let eval = if contexts.is_empty() {
                net.evaluate(&goal, bounds_arg(req))
            } else {
                net.evaluate_in(&contexts, &goal, bounds_arg(req))
            };
            json!({
                "value": eval.value.as_str(),
                "for": eval.for_evidence.len(),
                "against": eval.against_evidence.len(),
                "derived": eval.derived,
                "stop": format!("{:?}", eval.stop),
            })
        }
        "derive" => {
            let net = network_arg(req, "network")?;
            let d = net.saturate(bounds_arg(req));
            json!({
                "derived": d.steps.len(),
                "rounds": d.rounds,
                "stop": format!("{:?}", d.stop),
                "lino": d.network.to_lino(),
            })
        }
        "merge" => {
            let inputs_value = req
                .get("inputs")
                .and_then(Value::as_array)
                .ok_or_else(|| KernelError::Invalid("missing array field `inputs`".into()))?;
            let mut inputs = Vec::new();
            for (i, item) in inputs_value.iter().enumerate() {
                let obj = item
                    .as_object()
                    .ok_or_else(|| KernelError::Invalid(format!("input {i} must be an object")))?;
                let name = str_arg(obj, "name")?;
                inputs.push((
                    name.to_owned(),
                    Network::from_lino(name, str_arg(obj, "text")?)?,
                ));
            }
            let policy = match opt_str(req, "policy") {
                Some(text) => Policy::from_network(&Network::from_lino("policy", text)?),
                None => Policy::default(),
            };
            let merged = merge(&inputs, &policy);
            json!({
                "lino": merged.network.to_lino(),
                "facts": merged.network.len(),
                "conflicts": merged.conflicts.iter().map(|c| json!({
                    "kind": c.kind,
                    "left": c.left.0.to_string(), "left_context": c.left.1,
                    "right": c.right.0.to_string(), "right_context": c.right.1,
                })).collect::<Vec<_>>(),
                "isolated": merged.isolated.iter().map(|(d, c)| json!({ "fact": d.to_string(), "context": c })).collect::<Vec<_>>(),
            })
        }
        "render" => {
            let net = network_arg(req, "network")?;
            let lexicons = match req.get("lexicon") {
                Some(_) => network_arg(req, "lexicon")?,
                None => net.clone(),
            };
            let lex = lexicons.lexicon(str_arg(req, "base")?);
            let report = lex.check(&net);
            json!({
                "lino": lex.render(&net).to_lino(),
                "lossless": report.lossless,
                "complete": report.missing.is_empty(),
                "renamed": report.renamed,
                "missing": report.missing,
                "ambiguous": report.ambiguous,
                "structural_hash": report.structural_hash,
                "source_hash": report.source_hash,
                "rendered_hash": report.rendered_hash,
                "entries": lex.len(),
            })
        }
        "conformance" => {
            let base = match req.get("base") {
                Some(_) => network_arg(req, "base")?,
                None => Network::new(),
            };
            let report = run_document(
                opt_str(req, "name").unwrap_or("suite"),
                str_arg(req, "suite")?,
                &base,
            )?;
            json!({
                "all_passed": report.ok(),
                "passed": report.passed(),
                "failed": report.failed(),
                "summary": report.summary(),
                "cases": report.cases.iter().map(|c| json!({
                    "name": c.name,
                    "passed": c.passed(),
                    "checks": c.checks.iter().map(|k| json!({
                        "query": k.query, "expected": k.expected, "actual": k.actual, "ok": k.ok
                    })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })
        }
        other => return Err(KernelError::Invalid(format!("unknown command `{other}`"))),
    })
}

/// Run one JSON request (as a value) and return the response value.
#[must_use]
pub fn run_value(request: &Value) -> Value {
    let Some(obj) = request.as_object() else {
        return json!({ "ok": false, "error": "request must be a JSON object" });
    };
    match execute(obj) {
        Ok(mut result) => {
            if let Some(map) = result.as_object_mut() {
                map.insert("ok".into(), Value::Bool(true));
            }
            result
        }
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
}

/// Run one JSON request (as text) and return the response as text.
#[must_use]
pub fn run_json(request: &str) -> String {
    let response = match serde_json::from_str::<Value>(request) {
        Ok(v) => run_value(&v),
        Err(e) => json!({ "ok": false, "error": format!("invalid JSON request: {e}") }),
    };
    response.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_equivalent_and_errors() {
        let r: Value = serde_json::from_str(&run_json(
            r#"{"command":"hash","network":"a: a a\nb: b b\n"}"#,
        ))
        .unwrap();
        assert_eq!(r["ok"], true);
        assert_eq!(r["classes"], 1);
        let r = run_value(
            &json!({"command":"equivalent","network":"a: a a\nb: b b\n","a":"a","b":"b","mode":"named"}),
        );
        assert_eq!(r["verdict"], "refuted");
        let r: Value = serde_json::from_str(&run_json("nonsense")).unwrap();
        assert_eq!(r["ok"], false);
        let r = run_value(&json!({"command":"nope"}));
        assert!(r["error"].as_str().unwrap().contains("unknown command"));
        let r = run_value(&json!({"command":"hash","network":"a: b: c\n"}));
        assert_eq!(r["ok"], false);
    }

    #[test]
    fn prove_merge_render_conformance() {
        let r = run_value(
            &json!({"command":"prove","network":{"t":"rdfs9: rule rdfs9\nrdfs9: (($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n"},"goal":"a: c a"}),
        );
        assert_eq!(r["verdict"], "proven");
        let r = run_value(
            &json!({"command":"merge","inputs":[{"name":"zfc","text":"f: axiom f\n"},{"name":"afa","text":"g: axiom g\n"}],"policy":"exclusive: f g\n"}),
        );
        assert_eq!(r["conflicts"].as_array().unwrap().len(), 1);
        assert!(r["lino"].as_str().unwrap().contains("zfc.f: axiom zfc.f"));
        let r = run_value(
            &json!({"command":"render","network":"type: type type\n","lexicon":"ru: lexicon ru\nru.type: тип type\n","base":"ru"}),
        );
        assert_eq!(r["lino"], "тип: тип тип\n");
        assert_eq!(r["lossless"], true);
        assert_eq!(r["complete"], true);
        let r = run_value(
            &json!({"command":"conformance","suite":"case: c\n  given: k\n    a: a a\n  expect: (count) 1\n"}),
        );
        assert_eq!(r["ok"], true);
        assert_eq!(r["all_passed"], true);
        assert_eq!(r["passed"], 1);
        let r = run_value(
            &json!({"command":"conformance","suite":"case: c\n  given: k\n    a: a a\n  expect: (count) 2\n"}),
        );
        assert_eq!(r["ok"], true);
        assert_eq!(r["all_passed"], false);
        let r = run_value(&json!({"command":"value","network":"p: true p\n","goal":"p: true p"}));
        assert_eq!(r["value"], "true");
    }
}
