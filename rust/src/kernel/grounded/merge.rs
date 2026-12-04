//! Namespace-preserving union with explicitly supplied alignment claims.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Deserialize;
use serde_json::{json, Map, Value};

use super::graph::Graph;
use super::{flag, invalid, MAX_LINKS, MAX_SOURCE};
use crate::kernel::network::KernelError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source<'a> {
    name: &'a str,
    text: &'a str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Alignment<'a> {
    name: &'a str,
    #[serde(borrow)]
    role: [&'a str; 2],
    #[serde(borrow)]
    left: [&'a str; 2],
    #[serde(borrow)]
    right: [&'a str; 2],
}

fn escape(name: &str) -> String {
    name.replace('\\', "\\\\").replace(':', "\\:")
}

fn scoped(namespace: &str, name: &str) -> String {
    format!("{}::{}", escape(namespace), escape(name))
}

type Links = BTreeMap<String, [String; 2]>;

fn add(
    links: &mut Links,
    by_poles: &mut BTreeMap<[String; 2], String>,
    name: String,
    poles: [String; 2],
) -> Result<String, KernelError> {
    if let Some(known) = by_poles.get(&poles) {
        return Ok(known.clone());
    }
    if links.len() == MAX_LINKS {
        return Err(invalid("RESOURCE_LIMIT: merged links"));
    }
    by_poles.insert(poles.clone(), name.clone());
    links.insert(name.clone(), poles);
    Ok(name)
}

pub(super) fn run(req: &Map<String, Value>) -> Result<Value, KernelError> {
    let materialize = flag(req, "materialize")?;
    let inputs = req
        .get("inputs")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("`inputs` needs an array of named documents"))?;
    if inputs.len() > MAX_LINKS {
        return Err(invalid("RESOURCE_LIMIT: merge inputs"));
    }
    let mut total_source = 0;
    let mut graphs = BTreeMap::new();
    let mut links = Links::new();
    let mut provenance = Vec::new();
    for input in inputs {
        let input = Source::deserialize(input).map_err(|error| invalid(error.to_string()))?;
        if input.name.is_empty() || input.name.len() > 256 || graphs.contains_key(input.name) {
            return Err(invalid(
                "merge sources need unique nonempty names of at most 256 bytes",
            ));
        }
        total_source += input.text.len();
        if total_source > MAX_SOURCE {
            return Err(invalid("RESOURCE_LIMIT: merge source bytes"));
        }
        let graph = Graph::read(input.text, materialize)?;
        if links.len() + graph.poles.len() > MAX_LINKS {
            return Err(invalid("RESOURCE_LIMIT: merged links"));
        }
        let names: Vec<_> = graph
            .names
            .iter()
            .map(|name| scoped(input.name, name))
            .collect();
        for (i, label) in names.iter().enumerate() {
            links.insert(label.clone(), graph.poles[i].map(|id| names[id].clone()));
            provenance.push((
                input.name,
                graph.ordinals[i],
                label.clone(),
                graph.names[i].clone(),
            ));
        }
        graphs.insert(input.name, graph);
    }

    let mut claims = BTreeMap::new();
    if let Some(items) = req.get("alignments") {
        let items = items
            .as_array()
            .ok_or_else(|| invalid("`alignments` must be an array"))?;
        if items.len() > MAX_LINKS {
            return Err(invalid("RESOURCE_LIMIT: alignments"));
        }
        let mut by_poles: BTreeMap<_, _> = links
            .iter()
            .map(|(name, parts)| (parts.clone(), name.clone()))
            .collect();
        let resolve = |[context, name]: [&str; 2]| -> Result<String, KernelError> {
            graphs
                .get(context)
                .ok_or_else(|| invalid(format!("unknown merge source `{context}`")))?
                .id(name)?;
            Ok(scoped(context, name))
        };
        let mut alignments = BTreeMap::new();
        for item in items {
            let item = Alignment::deserialize(item).map_err(|error| invalid(error.to_string()))?;
            if item.name.is_empty()
                || item.name.len() > 256
                || alignments.insert(item.name, item).is_some()
            {
                return Err(invalid(
                    "alignments need unique nonempty names of at most 256 bytes",
                ));
            }
        }
        for (name, alignment) in alignments {
            let payload = add(
                &mut links,
                &mut by_poles,
                format!("alignment-poles:{}", escape(name)),
                [resolve(alignment.left)?, resolve(alignment.right)?],
            )?;
            let fact = add(
                &mut links,
                &mut by_poles,
                format!("alignment-fact:{}", escape(name)),
                [resolve(alignment.role)?, payload],
            )?;
            claims.insert(name, fact);
        }
    }

    let mut output = String::new();
    for (name, [a, b]) in &links {
        let quote = links_notation::quote_reference;
        let _ = writeln!(output, "{}: {} {}", quote(name), quote(a), quote(b));
        if output.len() > MAX_SOURCE {
            return Err(invalid("RESOURCE_LIMIT: merged output bytes"));
        }
    }
    provenance.sort_unstable();
    Ok(json!({
        "network": output, "links": links.len(), "alignments": claims,
        "provenance": provenance.into_iter().map(|(source, ordinal, name, original)| {
            json!({"source": source, "ordinal": ordinal, "name": name, "original": original})
        }).collect::<Vec<_>>(),
    }))
}
