//! JSON command API shared by the CLI, the WASM build and the JS runner.
//!
//! Every runtime talks to the kernel through [`run_json`]: a request is a
//! JSON object with a `command` and arguments, the response is a JSON object
//! with `ok` and either a result or an `error`. Keeping one entry point is
//! what makes Rust/JS parity checkable.
//!
//! Every command that reads a network accepts two optional fields:
//! `foundations`, documents declaring foundations, and `foundation`, the
//! name of the one to use (the default is `core`). The network is read with
//! the foundation as `foundations` declares it and evaluated under the
//! foundation as `foundations` *and the network itself* declare it, so a
//! network may carry its own foundation. An unknown name is an error, never
//! a silent fallback to the default.

use std::sync::Arc;

use serde_json::{json, Map, Value};

use super::bisimulation::Verdict;
use super::bisimulation::{Mode, Partition};
use super::conformance::run_document;
use super::foundation::{Foundation, DEFAULT};
use super::merge::{merge, Conflict, Policy};
use super::network::{lint, parse_duplet_in, parse_term, KernelError, Network};
use super::prover::LISTED;
use super::rules::{patterns_text, statement_of, Bounds};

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

fn bounds_arg(req: &Map<String, Value>, net: &Network) -> Bounds {
    let d = net.bounds();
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

/// The documents of a field: a string (one context named `input`), an
/// object mapping context names to documents, or an array of
/// `{name, text}` objects.
fn documents_arg(
    req: &Map<String, Value>,
    key: &str,
) -> Result<Vec<(String, String)>, KernelError> {
    let mut out = Vec::new();
    match req.get(key) {
        Some(Value::String(text)) => out.push(("input".to_owned(), text.clone())),
        Some(Value::Object(map)) => {
            for (ctx, text) in map {
                let text = text.as_str().ok_or_else(|| {
                    KernelError::Invalid(format!("context `{ctx}` must be a string"))
                })?;
                out.push((ctx.clone(), text.to_owned()));
            }
        }
        Some(Value::Array(items)) => {
            for (i, item) in items.iter().enumerate() {
                let obj = item
                    .as_object()
                    .ok_or_else(|| KernelError::Invalid(format!("input {i} must be an object")))?;
                out.push((
                    str_arg(obj, "name")?.to_owned(),
                    str_arg(obj, "text")?.to_owned(),
                ));
            }
        }
        Some(_) => {
            return Err(KernelError::Invalid(format!(
                "`{key}` must be a string, object or array"
            )))
        }
        None => return Err(KernelError::Invalid(format!("missing field `{key}`"))),
    }
    Ok(out)
}

/// The foundation a request selects, before any network is read.
pub struct Selection {
    /// Name asked for (`core` when the request does not say).
    name: String,
    /// Documents of the `foundations` field, read under the host seed.
    registry: Network,
    /// The foundation to read networks with.
    reader: Arc<Foundation>,
}

impl Selection {
    /// The foundation `req` selects with its `foundation` and
    /// `foundations` fields.
    ///
    /// # Errors
    ///
    /// When `foundations` cannot be read or does not declare the name.
    pub fn of(req: &Map<String, Value>) -> Result<Self, KernelError> {
        let name = opt_str(req, "foundation").unwrap_or(DEFAULT).to_owned();
        let mut registry = Network::new();
        if req.contains_key("foundations") {
            for (ctx, text) in documents_arg(req, "foundations")? {
                registry.absorb(&ctx, &text)?;
            }
        }
        // A name the registry does not declare may still be declared by the
        // network; until then text is read with the default foundation.
        let reader = match Foundation::resolve(&name, &registry) {
            Ok(f) => f,
            Err(KernelError::NotFound(_)) => Foundation::resolve(DEFAULT, &registry)?,
            Err(e) => return Err(e),
        };
        Ok(Self {
            name,
            registry,
            reader: Arc::new(reader),
        })
    }

    /// Read the documents of `key` and switch the network to the selected
    /// foundation as the registry and the network together declare it.
    ///
    /// # Errors
    ///
    /// When a document is missing or is not a network, or the foundation
    /// is not declared.
    pub fn network(&self, req: &Map<String, Value>, key: &str) -> Result<Network, KernelError> {
        let mut net = Network::with_foundation(Arc::clone(&self.reader));
        for (ctx, text) in documents_arg(req, key)? {
            net.absorb(&ctx, &text)?;
        }
        self.settle(&mut net)?;
        Ok(net)
    }

    /// Read one named document under the selected foundation (or the
    /// one the document itself declares under that name).
    ///
    /// # Errors
    ///
    /// When the text is not a network.
    pub fn document(&self, context: &str, text: &str) -> Result<Network, KernelError> {
        let mut net = Network::from_lino_in(context, text, Arc::clone(&self.reader))?;
        self.settle(&mut net)?;
        Ok(net)
    }

    fn settle(&self, net: &mut Network) -> Result<(), KernelError> {
        let resolved = Foundation::resolve_in(&self.name, &[&self.registry, net])?;
        if resolved != *self.reader {
            net.set_foundation(Arc::new(resolved));
        }
        Ok(())
    }
}

/// A conflict of a merge as the `merge` response lists it.
#[must_use]
pub fn conflict_json(c: &Conflict) -> Value {
    json!({
        "kind": c.kind,
        "left": c.left.0.to_string(), "left_context": c.left.1,
        "right": c.right.0.to_string(), "right_context": c.right.1,
    })
}

/// The foundation a request selects when its text declares none.
///
/// That is the one its `foundation` field names, as its `foundations` field
/// declares it (`core` otherwise). A host that writes text for the kernel to
/// read (an importer, say) writes it with the words of this foundation.
///
/// # Errors
///
/// When `foundations` cannot be read, or does not declare the foundation
/// that is named.
pub fn reader(req: &Map<String, Value>) -> Result<Arc<Foundation>, KernelError> {
    let selection = Selection::of(req)?;
    let mut nothing = Network::with_foundation(Arc::clone(&selection.reader));
    selection.settle(&mut nothing)?;
    Ok(nothing.foundation_handle())
}

fn foundation_json(f: &Foundation, registries: &[&Network]) -> Value {
    json!({
        "name": f.name(),
        "lineage": f.lineage(),
        "registered": Foundation::registered_in(registries),
        "bindings": f.bindings().iter().map(|b| json!({
            "role": b.role,
            "kind": b.kind.as_str(),
            "word": b.value,
            "status": b.status.as_str(),
            "defined_by": b.defined_by,
        })).collect::<Vec<_>>(),
        "lino": f.to_lino(),
        "report": f.report(registries),
    })
}

fn execute(req: &Map<String, Value>) -> Result<Value, KernelError> {
    let command = str_arg(req, "command")?;
    if command == "version" {
        return Ok(json!({
            "api": API_VERSION,
            "kernel": KERNEL_VERSION,
            "host": env!("CARGO_PKG_VERSION"),
        }));
    }
    if command == "pattern-equivalent" {
        let equivalent =
            super::grounded::pattern_equivalent(str_arg(req, "a")?, str_arg(req, "b")?)?;
        return Ok(json!({ "equivalent": equivalent }));
    }
    let selection = Selection::of(req)?;
    let network_arg = |req: &Map<String, Value>, key: &str| selection.network(req, key);
    Ok(match command {
        "foundation" => {
            let net = if req.contains_key("network") {
                network_arg(req, "network")?
            } else {
                let mut net = Network::with_foundation(Arc::clone(&selection.reader));
                selection.settle(&mut net)?;
                net
            };
            foundation_json(net.foundation(), &[&selection.registry, &net])
        }
        "lint" => {
            let mut found = Vec::new();
            for (ctx, text) in documents_arg(req, "network")? {
                for r in lint(&ctx, &text)? {
                    found.push(json!({
                        "context": ctx, "parent": r.parent, "id": r.id, "count": r.count,
                    }));
                }
            }
            json!({ "clean": found.is_empty(), "redefinitions": found })
        }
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
            let goal = parse_duplet_in(str_arg(req, "goal")?, net.foundation())?;
            let proof = net.prove(&goal, bounds_arg(req, &net));
            json!({
                "verdict": proof.verdict.as_str(),
                "reason": proof.reason,
                "trace": proof.trace,
                "foundation": net.foundation().name(),
            })
        }
        "entails" => {
            let net = network_arg(req, "network")?;
            let listed = req
                .get("listed")
                .and_then(Value::as_u64)
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(LISTED);
            // `stated` asks about the links as written: no rule is applied,
            // so the closure is the network itself and is always complete.
            let stated = req.get("stated").and_then(Value::as_bool).unwrap_or(false);
            let bounds = bounds_arg(req, &net);
            let closure = if stated {
                net.derive(&[], bounds)
            } else {
                net.saturate(bounds)
            };
            if let Some(marker) = req.get("marked").and_then(Value::as_str) {
                // Every statement stored as data under the marker word.
                let foundation = net.foundation();
                let mut statements = Vec::new();
                let mut proven = 0_usize;
                let mut refuted = 0_usize;
                for s in net.marked(&parse_term(marker)?) {
                    let proof = closure.entails_listing(&s.premises, &s.conclusions, listed);
                    match proof.verdict {
                        Verdict::Proven => proven += 1,
                        Verdict::Refuted => refuted += 1,
                        Verdict::Unknown => {}
                    }
                    statements.push(json!({
                        "name": s.name.to_string(),
                        "statement": format!(
                            "{} {}",
                            patterns_text(&s.premises, foundation),
                            patterns_text(&s.conclusions, foundation)
                        ),
                        "verdict": proof.verdict.as_str(),
                        "reason": proof.reason,
                        "trace": proof.trace,
                    }));
                }
                let verdict = if refuted > 0 {
                    Verdict::Refuted
                } else if proven == statements.len() {
                    Verdict::Proven
                } else {
                    Verdict::Unknown
                };
                return Ok(json!({
                    "verdict": verdict.as_str(),
                    "marked": marker,
                    "proven": proven,
                    "total": statements.len(),
                    "statements": statements,
                    "stated": stated,
                    "foundation": foundation.name(),
                }));
            }
            let text = str_arg(req, "statement")?;
            let (premises, conclusions) = statement_of(&parse_term(text)?, net.foundation())
                .ok_or_else(|| {
                    KernelError::Invalid(format!(
                        "a statement has the shape `(premises) (conclusions)`, found `{}`",
                        text.trim()
                    ))
                })?;
            let proof = closure.entails_listing(&premises, &conclusions, listed);
            json!({
                "verdict": proof.verdict.as_str(),
                "reason": proof.reason,
                "trace": proof.trace,
                "stated": stated,
                "foundation": net.foundation().name(),
            })
        }
        "value" => {
            let net = network_arg(req, "network")?;
            let goal = parse_duplet_in(str_arg(req, "goal")?, net.foundation())?;
            let contexts: Vec<&str> = req
                .get("contexts")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            let eval = if contexts.is_empty() {
                net.evaluate(&goal, bounds_arg(req, &net))
            } else {
                net.evaluate_in(&contexts, &goal, bounds_arg(req, &net))
            };
            json!({
                "value": eval.value.word(net.foundation()),
                "evidence": eval.value.as_str(),
                "foundation": net.foundation().name(),
                "for": eval.for_evidence.len(),
                "against": eval.against_evidence.len(),
                "derived": eval.derived,
                "stop": format!("{:?}", eval.stop),
            })
        }
        "derive" => {
            let net = network_arg(req, "network")?;
            let d = net.saturate(bounds_arg(req, &net));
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
                    selection.document(name, str_arg(obj, "text")?)?,
                ));
            }
            let policy = match opt_str(req, "policy") {
                Some(text) => Policy::read(&selection.document("policy", text)?)?,
                None => Policy::default(),
            };
            let merged = merge(&inputs, &policy);
            json!({
                "lino": merged.network.to_lino(),
                "facts": merged.network.len(),
                "conflicts": merged.conflicts.iter().map(conflict_json).collect::<Vec<_>>(),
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
            let rendered = lex.render(&net);
            json!({
                "lino": rendered.to_lino(),
                // The foundation the rendered text is read and evaluated
                // under: its words are renamed together with the links.
                "foundation": rendered.foundation().name(),
                "foundation_lino": rendered.foundation().to_lino(),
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
            let base = if req.contains_key("base") {
                network_arg(req, "base")?
            } else {
                let mut net = Network::with_foundation(Arc::clone(&selection.reader));
                selection.settle(&mut net)?;
                net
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
    if obj.get("command").and_then(Value::as_str) == Some("grounded") {
        return super::grounded::run(obj);
    }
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
            &json!({"command":"prove","network":{"t":"rdfs9: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n"},"goal":"a: c a"}),
        );
        assert_eq!(r["verdict"], "proven");
        let r = run_value(
            &json!({"command":"merge","inputs":[{"name":"zfc","text":"f: axiom f\n"},{"name":"afa","text":"g: axiom g\n"}],"policy":"exclusive\n  f g\n"}),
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
            &json!({"command":"conformance","suite":"case c\n  given k\n    a: a a\n  expect (count) 1\n"}),
        );
        assert_eq!(r["ok"], true);
        assert_eq!(r["all_passed"], true);
        assert_eq!(r["passed"], 1);
        let r = run_value(
            &json!({"command":"conformance","suite":"case c\n  given k\n    a: a a\n  expect (count) 2\n"}),
        );
        assert_eq!(r["ok"], true);
        assert_eq!(r["all_passed"], false);
        let r = run_value(&json!({"command":"value","network":"p: true p\n","goal":"p: true p"}));
        assert_eq!(r["value"], "true");
    }

    const CLOSED: &str = "closed: foundation closed\n  extends core\n  negation no\n  evidence-none absent\n  verdict-none refuted\n";

    #[test]
    fn a_request_selects_its_foundation() {
        let open =
            run_value(&json!({"command":"prove","network":"p: true p\n","goal":"q: true q"}));
        assert_eq!(open["verdict"], "unknown");
        assert_eq!(open["foundation"], "core");
        let closed = run_value(
            &json!({"command":"prove","network":"p: true p\n","goal":"q: true q","foundation":"closed","foundations":CLOSED}),
        );
        assert_eq!(closed["verdict"], "refuted");
        assert_eq!(closed["reason"], "not-derivable-within-axioms");
        assert_eq!(closed["foundation"], "closed");
        // A network may carry the foundation it is evaluated under.
        let carried = run_value(
            &json!({"command":"value","network":{"f":CLOSED,"k":"(no (r: true r))\n"},"goal":"q: true q","foundation":"closed"}),
        );
        assert_eq!(carried["value"], "absent");
        assert_eq!(carried["evidence"], "neither");
        let r = run_value(
            &json!({"command":"value","network":{"f":CLOSED,"k":"(no (r: true r))\n"},"goal":"r: true r","foundation":"closed"}),
        );
        assert_eq!(r["value"], "false");
        // An unknown foundation is an error, not a fallback.
        let r = run_value(
            &json!({"command":"prove","network":"p: true p\n","goal":"p: true p","foundation":"nope"}),
        );
        assert_eq!(r["ok"], false);
        assert!(r["error"]
            .as_str()
            .unwrap()
            .contains("foundation `nope` is not declared"));
        // The default itself is redefinable.
        let r = run_value(
            &json!({"command":"foundation","foundations":"core: foundation core\n  max-depth 4\n"}),
        );
        assert_eq!(r["name"], "core");
        assert!(r["report"]
            .as_str()
            .unwrap()
            .contains("role max-depth bound 4 user-overridden core\n"));
        let r = run_value(&json!({"command":"foundation"}));
        assert!(r["report"]
            .as_str()
            .unwrap()
            .contains("role conjunction notation and host-seed host\n"));
        assert_eq!(r["registered"], json!(["core"]));
    }

    #[test]
    fn a_foundation_renames_the_notation_keywords() {
        let ru = "ru: foundation ru\n  conjunction и\n  disjunction или\n  rule правило\n";
        let r = run_value(
            &json!({"command":"prove","foundation":"ru","foundations":ru,"network":"r: правило (и ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n","goal":"a: c a"}),
        );
        assert_eq!(r["verdict"], "proven", "{r}");
        let r = run_value(
            &json!({"command":"normalize","foundation":"ru","foundations":ru,"network":"x:\n  и\n    a x\n    b x\n"}),
        );
        assert_eq!(r["facts"], 2);
        assert_eq!(r["lino"], "x:\n  и\n    a x\n    b x\n");
    }

    #[test]
    fn lint_reports_names_defined_twice() {
        let r = run_value(
            &json!({"command":"lint","network":{"a":"x: a x\nx: b x\n","b":"x:\n  and\n    a x\n    b x\n"}}),
        );
        assert_eq!(r["clean"], false);
        assert_eq!(
            r["redefinitions"],
            json!([{"context":"a","parent":"","id":"x","count":2}])
        );
        let r = run_value(&json!({"command":"lint","network":"x:\n  and\n    a x\n    b x\n"}));
        assert_eq!(r["clean"], true);
        // A description is not a second definition.
        let r = run_value(&json!({"command":"lint","network":"x: a x\n  b x\nx\n  p o\n"}));
        assert_eq!(r["clean"], true);
    }

    #[test]
    fn rendering_reports_the_foundation_of_the_rendered_text() {
        let r = run_value(
            &json!({"command":"render","network":"m: rule (and ($x: man $x) (alive $x)) ($x: mortal $x)\n","lexicon":"ru: lexicon ru\nru.rule: правило rule\nru.and: и and\n","base":"ru"}),
        );
        assert_eq!(r["lossless"], true, "{r}");
        assert_eq!(r["foundation"], "core.ru");
        assert_eq!(
            r["lino"],
            "m: правило (и ($x: man $x) (alive $x)) ($x: mortal $x)\n"
        );
        let back = run_value(
            &json!({"command":"prove","foundation":"core.ru","foundations":r["foundation_lino"],"network":{"k":r["lino"],"facts":"socrates: man socrates\n(alive socrates)\n"},"goal":"socrates: mortal socrates"}),
        );
        assert_eq!(back["verdict"], "proven", "{back}");
    }
}
