//! Shared catalog queries and Links Notation serialization for native and WASM hosts.

use crate::host_api;
use serde_json::{json, Value};

/// Maximum HTTP request body accepted by the kernel endpoint.
pub const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;

/// Maximum HTTP response body returned by the kernel endpoint.
pub const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

fn items(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn find<'a>(catalog: &'a Value, id: &str) -> Option<&'a Value> {
    items(&catalog["concepts"])
        .find(|concept| concept["id"] == id || concept["name"] == id)
        .or_else(|| {
            items(&catalog["concepts"])
                .find(|concept| items(&concept["aliases"]).any(|alias| alias == id))
        })
}

fn search(catalog: &Value, query: &str, limit: usize) -> Value {
    let query = query.trim().to_lowercase();
    let mut hits = Vec::new();
    if !query.is_empty() {
        for concept in items(&catalog["concepts"]) {
            let name = text(concept, "name").to_lowercase();
            let id = text(concept, "id").to_lowercase();
            let label = text(concept, "label").to_lowercase();
            let mut score = match (
                name == query || id == query,
                name.contains(&query) || id.contains(&query),
            ) {
                (true, _) => 100,
                (false, true) => 50,
                _ => 0,
            };
            score += if label == query {
                80
            } else if label.contains(&query) {
                40
            } else {
                0
            };
            if items(&concept["aliases"])
                .chain(items(&concept["allolexes"]))
                .any(|alias| {
                    alias
                        .as_str()
                        .unwrap_or_default()
                        .to_lowercase()
                        .contains(&query)
                })
            {
                score += 30;
            }
            if items(&concept["definitions"]).any(|definition| {
                items(&definition["words"])
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_lowercase()
                    .contains(&query)
            }) {
                score += 20;
            }
            if score > 0 {
                hits.push((score, concept));
            }
        }
    }
    hits.sort_unstable_by(|(a, left), (b, right)| {
        b.cmp(a)
            .then_with(|| text(left, "name").cmp(text(right, "name")))
    });
    json!(hits
        .into_iter()
        .take(limit)
        .map(|(score, concept)| json!({ "concept": concept, "score": score }))
        .collect::<Vec<_>>())
}

fn structural_references<'a>(children: &'a Value, names: &mut Vec<&'a str>) {
    for node in items(children) {
        if let Some(name) = node["reference"]["name"].as_str() {
            names.push(name);
        } else if let Some(link) = node.get("link") {
            structural_references(link, names);
        }
    }
}

fn neighbors(catalog: &Value, concept: &Value, direction: &str) -> Value {
    let mut result = Vec::new();
    let selected = &concept["id"];
    let mut add = |from: &Value, to: &Value, kind: &Value| {
        if from == selected || to == selected {
            result.push(json!({ "from": from, "to": to, "kind": kind }));
        }
    };
    for edge in items(&catalog["relationships"]) {
        add(&edge["from"], &edge["to"], &edge["kind"]);
    }
    let names = items(&catalog["concepts"])
        .map(|concept| (text(concept, "name"), &concept["id"]))
        .collect::<std::collections::BTreeMap<_, _>>();
    let definition = json!("definition-word");
    for source in items(&catalog["concepts"]) {
        let mut references = Vec::new();
        for link in items(&source["structural_definitions"]) {
            structural_references(&link["children"], &mut references);
        }
        for reference in references {
            if let Some(target) = names.get(reference) {
                add(&source["id"], target, &definition);
            }
        }
        for word in items(&source["definitions"]).flat_map(|definition| items(&definition["words"]))
        {
            if let Some(target) = word.as_str().and_then(|word| names.get(word)) {
                add(&source["id"], target, &definition);
            }
        }
    }
    result.sort_unstable_by(|a, b| {
        [text(a, "from"), text(a, "to"), text(a, "kind")].cmp(&[
            text(b, "from"),
            text(b, "to"),
            text(b, "kind"),
        ])
    });
    result.dedup();
    json!(items(&catalog["concepts"])
        .filter_map(|neighbor| {
            let incoming = result
                .iter()
                .any(|edge| edge["from"] == neighbor["id"] && edge["to"] == *selected);
            let outgoing = result
                .iter()
                .any(|edge| edge["to"] == neighbor["id"] && edge["from"] == *selected);
            ((incoming && direction != "out") || (outgoing && direction != "in"))
                .then(|| json!({ "concept": neighbor, "incoming": incoming, "outgoing": outgoing }))
        })
        .collect::<Vec<_>>())
}

fn limit(query: &Value, fallback: usize) -> Result<usize, (u16, &'static str)> {
    if query["limit"].is_null() {
        return Ok(fallback);
    }
    text(query, "limit")
        .parse::<usize>()
        .ok()
        .map(|n| n.min(250))
        .ok_or((400, "limit must be an unsigned integer"))
}

fn query_catalog(
    catalog: &Value,
    path: &[&str],
    query: &Value,
) -> Result<Value, (u16, &'static str)> {
    Ok(match path {
        ["healthz"] => json!({ "status": "ok" }),
        ["catalog"] => catalog.clone(),
        ["concepts"] => {
            let limit = limit(query, 50)?.max(1);
            let after = text(query, "after");
            let mut concepts = items(&catalog["concepts"])
                .filter(|concept| text(concept, "name") > after)
                .take(limit + 1)
                .collect::<Vec<_>>();
            let next = if concepts.len() > limit {
                concepts.pop();
                concepts.last().map(|concept| text(concept, "name"))
            } else {
                None
            };
            json!({ "items": concepts, "next": next })
        }
        ["search"] => {
            if query["q"].is_null() {
                return Err((400, "missing query parameter q"));
            }
            search(catalog, text(query, "q"), limit(query, 20)?)
        }
        ["concepts" | "neighbors" | "mappings" | "exponents", id]
        | ["concepts", id, "neighbors"] => {
            let concept = find(catalog, id).ok_or((404, "concept not found"))?;
            match path {
                ["mappings", _] => concept["mappings"].clone(),
                ["exponents", _] => {
                    let language = text(query, "lang");
                    if language.is_empty() {
                        concept["exponents"].clone()
                    } else {
                        let mut exponents = serde_json::Map::new();
                        if let Some(exponent) = concept["exponents"].get(language) {
                            exponents.insert(language.to_owned(), exponent.clone());
                        }
                        json!(exponents)
                    }
                }
                ["concepts", _] => concept.clone(),
                _ => {
                    let direction = query["dir"].as_str().unwrap_or("both");
                    if !matches!(direction, "in" | "out" | "both") {
                        return Err((400, "dir must be in, out, or both"));
                    }
                    neighbors(catalog, concept, direction)
                }
            }
        }
        _ => return Err((404, "route not found")),
    })
}

/// Serialize a response using the shared Links Notation object codec.
#[must_use]
#[cfg(feature = "codec")]
pub fn lino(value: &Value) -> String {
    lino_objects_codec::encode(&lino_objects_codec::LinoValue::from(value.clone()))
}

/// Query the catalog. All path segments and query values are URL-decoded by the host.
#[must_use]
pub fn catalog_response(
    catalog: &Value,
    path: &[&str],
    query: &Value,
    as_lino: bool,
) -> (u16, &'static str, String) {
    match query_catalog(catalog, path, query) {
        #[cfg(feature = "codec")]
        Ok(value) if as_lino => (
            200,
            "text/lino; charset=utf-8",
            format!("{}\n", lino(&value)),
        ),
        Ok(_) if as_lino => (
            406,
            "application/json",
            json!({ "ok": false, "error": "Links Notation codec is disabled" }).to_string(),
        ),
        Ok(value) => (200, "application/json", value.to_string()),
        Err((status, error)) => (
            status,
            "application/json",
            json!({ "ok": false, "error": error }).to_string(),
        ),
    }
}

fn inspect(request: &serde_json::Map<String, Value>) -> Result<Value, crate::kernel::KernelError> {
    let selection = crate::kernel::api::Selection::of(request)?;
    let network = selection.network(request, "network")?;
    let facts = network
        .facts()
        .iter()
        .map(|fact| {
            let link = &fact.duplet;
            json!({
                "id": link.id.to_string(),
                "source": link.source.to_string(),
                "target": link.target.to_string(),
                "context": &*fact.context,
                "anonymous": link.is_anonymous(),
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({ "ok": true, "facts": facts, "foundation": network.foundation().name() }))
}

/// Run the host JSON API, including interchange-catalog queries.
#[must_use]
pub fn run_json(request: &str) -> String {
    if let Ok(value) = serde_json::from_str::<Value>(request) {
        if value["command"] == "inspect" {
            return inspect(value.as_object().expect("command is an object field"))
                .unwrap_or_else(|error| json!({ "ok": false, "error": error.to_string() }))
                .to_string();
        }
        if value["command"] == "catalog" {
            if !value["catalog"]["concepts"].is_array() || !value["path"].is_array() {
                return json!({ "ok": false, "error": "catalog snapshot and path array are required" }).to_string();
            }
            let path = items(&value["path"])
                .map(|part| part.as_str().unwrap_or_default())
                .collect::<Vec<_>>();
            let (status, content_type, body) = catalog_response(
                &value["catalog"],
                &path,
                &value["query"],
                value["lino"] == true,
            );
            return json!({ "ok": status == 200, "status": status, "content_type": content_type, "body": body }).to_string();
        }
        return host_api::run_value(&value).to_string();
    }
    host_api::run_json(request)
}
