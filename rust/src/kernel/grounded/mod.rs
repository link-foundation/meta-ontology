//! Optional finite, strict duplet profile. Source occurrences, exact rooted
//! graph identity, and recursively grounded identity have distinct contracts.

mod document;
mod graph;
mod merge;
mod program;
mod semantic;

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Map, Value};

use self::graph::{canonical, observed, Graph, Id};
use self::program::{Budget, Program, Receipt, Scope};
use self::semantic::{provenance, Identity, Occurrence, Projection};
use super::network::{parse_term, KernelError};
use super::term::Term;

const MAX_SOURCE: usize = 1 << 20;
const MAX_LINKS: usize = 8_192;
const MAX_WORK: usize = 1_000_000;
const MAX_ROUNDS: usize = 256;

fn invalid(message: impl Into<String>) -> KernelError {
    KernelError::Invalid(message.into())
}

fn required<'a>(req: &'a Map<String, Value>, key: &str) -> Result<&'a str, KernelError> {
    optional(req, key)?.ok_or_else(|| invalid(format!("missing `{key}`")))
}

fn optional<'a>(req: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>, KernelError> {
    req.get(key)
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| invalid(format!("`{key}` must be a string")))
        })
        .transpose()
}

fn budget_arg(
    req: &Map<String, Value>,
    key: &str,
    default: usize,
    maximum: usize,
) -> Result<usize, KernelError> {
    let Some(value) = req.get(key) else {
        return Ok(default);
    };
    value
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&n| n <= maximum)
        .ok_or_else(|| invalid(format!("`{key}` must be an integer from 0 to {maximum}")))
}

fn flag(req: &Map<String, Value>, key: &str) -> Result<bool, KernelError> {
    req.get(key).map_or(Ok(false), |v| {
        v.as_bool()
            .ok_or_else(|| invalid(format!("`{key}` must be boolean")))
    })
}

fn inspect(
    graph: &Graph,
    reversed: bool,
    req: &Map<String, Value>,
    work: usize,
    provenance: Option<Vec<Occurrence>>,
) -> Result<Value, KernelError> {
    let poles = graph.local(reversed);
    let projection = Projection::new(&poles);
    let classes = &projection.classes;
    let forms = &projection.forms;
    let targets: &[Value] = match req.get("targets") {
        None => &[],
        Some(Value::Array(items)) if items.len() <= 32 => items.as_slice(),
        _ => return Err(invalid("`targets` must be an array of up to 32 names")),
    };
    let mut results = Vec::new();
    for target in targets {
        let name = target
            .as_str()
            .ok_or_else(|| invalid("`targets` must contain names"))?;
        let id = graph.id(name)?;
        results.push(json!({
            "name": name,
            "ordinal": graph.ordinals[id],
            "poles": poles[id].map(|p| &graph.names[p]),
            "canonical": canonical(&poles, id),
            "grounded": classes[id].map(|form| canonical(forms, form)),
        }));
    }
    let comparison = match req.get("compare") {
        None => None,
        Some(Value::Array(items)) => {
            let [Value::String(a), Value::String(b)] = items.as_slice() else {
                return Err(invalid("`compare` needs two names"));
            };
            let (a, b) = (graph.id(a)?, graph.id(b)?);
            Some(json!({
                "occurrence": a == b,
                "exact": canonical(&poles, a) == canonical(&poles, b),
                "observed": observed(&poles, a, b, work)?,
                "grounded": classes[a].zip(classes[b]).map(|(x, y)| x == y),
            }))
        }
        Some(_) => return Err(invalid("`compare` needs two names")),
    };
    let mut result = json!({
        "links": poles.len(),
        "grounded_links": classes.iter().flatten().count(),
        "grounded_classes": forms.len(),
        "comparison": comparison,
        "targets": results,
    });
    if let Some(occurrences) = provenance {
        result["identity"] = json!(Identity::Semantic);
        result["projection"] = projection.describe(occurrences);
    }
    Ok(result)
}

fn outcome(error: &KernelError) -> Value {
    let message = error.to_string();
    let status = message
        .strip_prefix("invalid request: ")
        .and_then(|message| message.split_once(':'))
        .map_or("INVALID_REQUEST", |(status, _)| status);
    let status = match status {
        "AMBIGUOUS_CONTEXT" | "INVALID_CONTEXT" | "INVALID_FACT" | "INVALID_PROFILE"
        | "INVALID_PROGRAM" | "INVALID_PROOF" | "INVALID_RULE" | "RESOURCE_LIMIT"
        | "INVALID_DOCUMENT" | "UNGROUNDED_VALUE" => status,
        _ => "INVALID_REQUEST",
    };
    json!({ "ok": false, "status": status, "error": message })
}

enum Support {
    Value(Id),
    Relation([Id; 3]),
}

impl Support {
    fn test(&self, program: &Program) -> bool {
        match *self {
            Self::Value(id) => program.contains(id),
            Self::Relation([tag, a, b]) => program.supports_relation(tag, a, b),
        }
    }
}

fn support_query(
    req: &Map<String, Value>,
    key: &str,
    resolve: &impl Fn(&str) -> Result<Id, KernelError>,
) -> Result<Option<Support>, KernelError> {
    let bad_query = || {
        invalid(format!(
            "`{key}` needs a name or a role/subject/object triple"
        ))
    };
    Ok(match req.get(key) {
        None => None,
        Some(Value::String(name)) => Some(Support::Value(resolve(name)?)),
        Some(Value::Array(items)) => {
            let [Value::String(tag), Value::String(a), Value::String(b)] = items.as_slice() else {
                return Err(bad_query());
            };
            Some(Support::Relation([resolve(tag)?, resolve(a)?, resolve(b)?]))
        }
        Some(_) => return Err(bad_query()),
    })
}

fn relation_query(
    req: &Map<String, Value>,
    resolve: &impl Fn(&str) -> Result<Id, KernelError>,
) -> Result<Option<[Id; 2]>, KernelError> {
    let bad_query = || invalid("`relation` needs a role and a subject");
    let Some(relation) = req.get("relation") else {
        return Ok(None);
    };
    let [Value::String(tag), Value::String(subject)] =
        relation.as_array().ok_or_else(bad_query)?.as_slice()
    else {
        return Err(bad_query());
    };
    Ok(Some([resolve(tag)?, resolve(subject)?]))
}

fn execute(req: &Map<String, Value>) -> Result<Value, KernelError> {
    let operation = optional(req, "operation")?.unwrap_or("inspect");
    let work = budget_arg(req, "max_work", 100_000, MAX_WORK)?;
    if operation == "encode-document" {
        let value = req
            .get("document")
            .ok_or_else(|| invalid("missing `document`"))?;
        return document::encode(value, work);
    }
    if operation == "merge" {
        return merge::run(req);
    }
    let identity = match optional(req, "identity")? {
        None | Some("occurrence") => Identity::Occurrence,
        Some("semantic") => Identity::Semantic,
        Some(_) => return Err(invalid("`identity` must be `occurrence` or `semantic`")),
    };
    let union = if identity == Identity::Semantic && req.contains_key("inputs") {
        if req.contains_key("network") {
            return Err(invalid("supply either `network` or `inputs`"));
        }
        Some(merge::run(req)?)
    } else {
        None
    };
    let source = if let Some(merged) = &union {
        required(
            merged.as_object().expect("merge returns an object"),
            "network",
        )?
    } else {
        required(req, "network")?
    };
    let graph = Graph::read(source, flag(req, "materialize")?)?;
    let id = |key| required(req, key).and_then(|name| graph.id(name));
    let opt_id = |key| optional(req, key).and_then(|v| v.map(|name| graph.id(name)).transpose());
    if operation == "decode-document" {
        return document::decode(&graph, id("entry")?, work);
    }
    let inspect_only = operation == "inspect";
    let body = opt_id("body")?;
    let frame = match body {
        Some(body) => Some(graph.frame(body, opt_id("context")?)?),
        None if inspect_only && union.is_none() && !req.contains_key("context") => None,
        None => return Err(invalid("missing `body`")),
    };
    let provenance = if identity == Identity::Semantic {
        Some(provenance(&graph, union.as_ref())?)
    } else {
        None
    };
    if inspect_only {
        let mut result = inspect(
            &graph,
            frame.is_some_and(|(_, reversed)| reversed),
            req,
            work,
            provenance,
        )?;
        if let (Identity::Semantic, Some(body), Some((marker, _))) = (identity, body, frame) {
            result["frame"] = json!({ "body": graph.names[body], "context": graph.names[marker] });
        }
        return Ok(result);
    }
    if !matches!(operation, "prove" | "verify") {
        return Err(invalid(format!("unknown grounded operation `{operation}`")));
    }
    let (Some(body), Some((marker, reversed))) = (body, frame) else {
        return Err(invalid("missing frame"));
    };
    let mut budget = Budget {
        rounds: budget_arg(req, "max_rounds", 32, MAX_ROUNDS)?,
        work,
    };
    let mut program = Program::read(
        &graph,
        Scope {
            body,
            marker,
            reversed,
            root: opt_id("root")?.map_or_else(|| graph.id("type"), Ok)?,
            grammar: opt_id("grammar")?,
            package: id("package")?,
        },
        identity,
        provenance.as_deref().unwrap_or_default(),
        &mut budget,
    )?;

    let queries = |program: &Program| {
        let resolve = |name: &str| program.value(graph.id(name)?, &graph.names);
        Ok::<_, KernelError>((
            support_query(req, "goal", &resolve)?,
            support_query(req, "against", &resolve)?,
            relation_query(req, &resolve)?,
        ))
    };
    // Validate the semantic query domain before starting bounded search.
    let semantic_queries = if identity == Identity::Semantic {
        Some(queries(&program)?)
    } else {
        None
    };
    let (status, receipt) = if operation == "verify" {
        let receipt = Receipt::deserialize(
            req.get("receipt")
                .ok_or_else(|| invalid("missing `receipt`"))?,
        )
        .map_err(|error| invalid(format!("INVALID_PROOF: {error}")))?;
        program.verify(&receipt, &mut budget)?;
        ("VALID", None)
    } else {
        ("COMPLETE", Some(program.run(&mut budget)?))
    };
    let (goal, against, relation) = match semantic_queries {
        Some(queries) => queries,
        None => queries(&program)?,
    };
    let goal = goal.map(|query| query.test(&program));
    let against = against.map(|query| query.test(&program));
    let verdict = match (goal, against) {
        (None, None) => None,
        (Some(true), Some(true)) => Some("CONFLICT"),
        (_, Some(true)) => Some("REFUTED"),
        (Some(true), _) => Some("PROVED"),
        _ if status == "VALID" => None,
        _ => Some("UNKNOWN"),
    };

    let objects = relation.map(|[tag, subject]| {
        let ids = program.objects(tag, subject);
        if identity == Identity::Semantic {
            let mut labels: Vec<_> = ids.into_iter().map(|id| program.class_label(id)).collect();
            labels.sort_unstable();
            labels
                .into_iter()
                .map(|class| json!({ "class": class }))
                .collect::<Vec<_>>()
        } else {
            ids.into_iter()
                .map(|id| json!({ "id": id, "name": graph.names.get(id) }))
                .collect()
        }
    });
    let (links, facts) = program.counts();
    let relation_status = objects.as_ref().map(|objects| {
        if objects.is_empty() {
            "UNBOUND"
        } else {
            "BOUND"
        }
    });
    let mut result = json!({
        "status": status,
        "verdict": verdict,
        "links": links,
        "facts": facts,
        "objects": objects,
        "relation_status": relation_status,
        "receipt": receipt,
    });
    if identity == Identity::Semantic {
        result["identity"] = json!(Identity::Semantic);
        result["links"] = json!(graph.poles.len());
        result["classes"] = json!(links);
        result["fact_classes"] = json!(program.fact_labels());
    }
    Ok(result)
}

pub(super) fn run(req: &Map<String, Value>) -> Value {
    match execute(req) {
        Ok(mut result) => {
            result["ok"] = Value::Bool(true);
            result
        }
        Err(error) => outcome(&error),
    }
}

/// Compare variable binding positions while allowing a bijective renaming.
pub(super) fn pattern_equivalent(left: &str, right: &str) -> Result<bool, KernelError> {
    if left.len() > MAX_SOURCE || right.len() > MAX_SOURCE {
        return Err(invalid("RESOURCE_LIMIT: source bytes"));
    }
    let left = parse_term(left)?;
    let right = parse_term(right)?;
    let mut pending = vec![(&left, &right)];
    let mut forward = BTreeMap::new();
    let mut reverse = BTreeMap::new();
    while let Some((left, right)) = pending.pop() {
        match (left, right) {
            (Term::Name(a), Term::Name(b)) if left.is_variable() && right.is_variable() => {
                if forward.insert(a, b).is_some_and(|old| old != b)
                    || reverse.insert(b, a).is_some_and(|old| old != a)
                {
                    return Ok(false);
                }
            }
            (Term::Name(a), Term::Name(b)) if a == b => (),
            (Term::Pair(left_source, left_target), Term::Pair(right_source, right_target)) => {
                pending.extend([
                    (left_source.as_ref(), right_source.as_ref()),
                    (left_target.as_ref(), right_target.as_ref()),
                ]);
            }
            (Term::Link(left), Term::Link(right)) => {
                pending.extend([
                    (&left.id, &right.id),
                    (&left.source, &right.source),
                    (&left.target, &right.target),
                ]);
            }
            _ => return Ok(false),
        }
    }
    Ok(true)
}

#[cfg(test)]
#[path = "../../../tests/internal/kernel/grounded/mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../tests/internal/kernel/grounded/mod_semantic_tests.rs"]
mod semantic_tests;
