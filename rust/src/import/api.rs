//! The JSON command API of a host that can also read foreign formats.
//!
//! [`run_json`] is the kernel's own [`crate::kernel::api::run_json`] with
//! two additions, both made *before* the kernel is asked anything:
//!
//! * `{"command": "import", "text": ..., "format": "turtle"}` reads a
//!   foreign document into Links Notation. `format` is one of
//!   [`FORMATS`](super::FORMATS); without it the format is guessed from
//!   `file`, the document's file name. `context` names the import (default
//!   `import`), and `namespace`, `prefixes` (an object), `prefix_table`
//!   (Links Notation, see [`prefixes`](super::prefixes)),
//!   `declared_prefixes`, `base`, `languages` (an array), `rules` and
//!   `keep_case` are the fields of [`Options`](super::Options).
//! * wherever a kernel command takes documents as an array of
//!   `{name, text}` objects (the `inputs` of `merge`, the `network` of
//!   `prove`, `entails`, `hash` and the others, `a` and `b`, `base`,
//!   `lexicon`), a document may carry the same `format` or `file` (and the
//!   same options, its `name` being the context): it is imported first and
//!   the kernel is asked about the links. The response then also lists
//!   `imports`, what each import says about itself.
//!
//! `prefixes`, `prefix_table` and `declared_prefixes` may also be given once, beside the
//! command, for every document of the request; a document's own are used
//! over them. The name of an IRI depends on those `prefixes` and on nothing
//! a document says, so the documents of a request agree on every name. A
//! request can still ask for two namings (per document, or by adopting what
//! each document declares); if one prefix then stands for two namespaces,
//! names of different things would run together, and the request is refused
//! instead.
//!
//! `{"command": "export", "format": "turtle", "network": ...}` writes the
//! network (its documents may be foreign, and are imported first) in one
//! of the formats of [`export`](super::export): `context` names the
//! default graph, and `prefixes` and `prefix_table` name the namespaces as
//! in an import. The response has the `text`, the number of `triples` and
//! of `links` written whole, the `prefixes` used and `notes`.
//!
//! `{"command": "formats"}` lists the formats an import reads and, as
//! `exports`, those an export writes. A request with no foreign
//! document goes to the kernel unchanged, so a host that routes everything
//! through here answers kernel requests exactly as the kernel does.
//! `parse` reads text under the supplied grammar network, returning readings
//! and their proofs. `emit` writes the tokens of one concrete parse tree.
//!
//! The imported text is written with the words of the foundation the
//! request selects (`foundation` and `foundations`, as in every kernel
//! command), so the kernel reads back the links that were imported.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use super::{import, Format, Imported, Options, FORMATS};
use crate::kernel;

fn text_of<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field `{key}`"))
}

/// The format a request or a merge input asks for; `None` when it asks
/// for none (a merge input that is already Links Notation).
fn format_of(object: &Map<String, Value>, text: &str) -> Result<Option<Format>, String> {
    if let Some(value) = object.get("format") {
        let name = value
            .as_str()
            .ok_or_else(|| "`format` must be a string".to_owned())?;
        if name == "lino" {
            return Ok(None);
        }
        return Format::from_name(name).map(Some).ok_or_else(|| {
            let known: Vec<&str> = FORMATS.iter().map(|f| f.name()).collect();
            format!(
                "unknown format `{name}`; the formats are {} (and `lino`)",
                known.join(", ")
            )
        });
    }
    match object.get("file") {
        None => Ok(None),
        Some(Value::String(file)) => {
            if file.to_ascii_lowercase().ends_with(".lino") {
                return Ok(None);
            }
            Format::detect(file, text).map(Some).ok_or_else(|| {
                format!("the format of `{file}` cannot be told from its name; give `format`")
            })
        }
        Some(_) => Err("`file` must be a string".to_owned()),
    }
}

/// Add the `prefixes` of `object` to `prefixes`, over what is there.
fn prefixes_of(
    object: &Map<String, Value>,
    prefixes: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    match object.get("prefixes") {
        None | Some(Value::Null) => Ok(()),
        Some(Value::Object(given)) => {
            for (prefix, namespace) in given {
                let namespace = namespace.as_str().ok_or_else(|| {
                    format!("the namespace of prefix `{prefix}` must be a string")
                })?;
                prefixes.insert(prefix.clone(), namespace.to_owned());
            }
            Ok(())
        }
        Some(_) => Err("`prefixes` must be an object of prefix: namespace IRI".to_owned()),
    }
}

fn flag_of(object: &Map<String, Value>, key: &str) -> Result<Option<bool>, String> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(flag)) => Ok(Some(*flag)),
        Some(_) => Err(format!("`{key}` must be true or false")),
    }
}

/// The options of the document `object` of the request `req`: its own,
/// over the `prefixes` and `declared_prefixes` the request gives for all
/// its documents. (For `import` the document is the request.)
fn options_of(
    req: &Map<String, Value>,
    object: &Map<String, Value>,
    context: &str,
) -> Result<Options, String> {
    let mut options = Options::named(context);
    let string = |key: &str| match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("`{key}` must be a string")),
    };
    options.namespace = string("namespace")?;
    options.base = string("base")?;
    let mut prefixes = BTreeMap::new();
    prefixes_of(req, &mut prefixes)?;
    prefixes_of(object, &mut prefixes)?;
    options.prefixes = prefixes.into_iter().collect();
    let table = match object.get("prefix_table") {
        None | Some(Value::Null) => req.get("prefix_table"),
        own => own,
    };
    match table {
        None | Some(Value::Null) => {}
        Some(Value::String(text)) => {
            let table = super::prefixes::read(text).map_err(|e| format!("`prefix_table`: {e}"))?;
            options.prefix_table = Some(table);
        }
        Some(_) => return Err("`prefix_table` must be a string of Links Notation".to_owned()),
    }
    match object.get("languages") {
        None | Some(Value::Null) => {}
        Some(Value::Array(languages)) => {
            for language in languages {
                let language = language
                    .as_str()
                    .ok_or_else(|| "`languages` must be an array of strings".to_owned())?;
                options.languages.push(language.to_owned());
            }
        }
        Some(_) => return Err("`languages` must be an array of strings".to_owned()),
    }
    options.rules = flag_of(object, "rules")?.unwrap_or(false);
    options.keep_case = flag_of(object, "keep_case")?.unwrap_or(false);
    if options.rules {
        options.foundation = Some(kernel::api::reader(req).map_err(|e| e.to_string())?);
    }
    options.declared_prefixes = match flag_of(object, "declared_prefixes")? {
        Some(flag) => flag,
        None => flag_of(req, "declared_prefixes")?.unwrap_or(false),
    };
    Ok(options)
}

/// What an import says about itself, without its links.
fn summary(name: &str, format: Format, imported: &Imported) -> Value {
    json!({
        "name": name,
        "format": format.name(),
        "links": imported.links.len(),
        "statements": imported.statements,
        "prefixes": imported.prefixes,
        "declared": imported.declared,
        "notes": imported.notes,
    })
}

fn documents_json(documents: Vec<(String, String)>) -> Vec<Value> {
    documents
        .into_iter()
        .map(|(name, text)| json!({ "name": name, "text": text }))
        .collect()
}

fn run_import(req: &Map<String, Value>) -> Result<Value, String> {
    let text = text_of(req, "text")?;
    let format = format_of(req, text)?
        .ok_or_else(|| "give the `format` of the text, or its `file` name".to_owned())?;
    let context = match req.get("context") {
        None => "import",
        Some(Value::String(context)) if !context.is_empty() => context,
        Some(_) => return Err("`context` must be a non-empty string".to_owned()),
    };
    let options = options_of(req, req, context)?;
    let foundation = kernel::api::reader(req).map_err(|e| e.to_string())?;
    let imported = import(format, text, &options).map_err(|e| e.to_string())?;
    let mut response = summary(context, format, &imported);
    let documents = imported.documents_in(&foundation);
    // The text of the one context is the text of the import.
    let lino = match documents.as_slice() {
        [] => String::new(),
        [(_, text)] => text.clone(),
        _ => imported.to_lino_in(&foundation),
    };
    drop(imported);
    let map = response.as_object_mut().expect("a summary is an object");
    map.remove("name");
    map.insert("context".into(), json!(context));
    map.insert("lino".into(), Value::String(lino));
    map.insert("documents".into(), Value::Array(documents_json(documents)));
    Ok(response)
}

/// The fields a kernel command takes documents in.
const DOCUMENT_FIELDS: [&str; 6] = ["inputs", "network", "a", "b", "base", "lexicon"];

/// One foreign document read into Links Notation.
pub struct ImportedDocument {
    /// What the import says about itself, without its links.
    pub summary: Value,
    /// The `{name, text}` documents it became, in the words of the
    /// request's foundation.
    pub documents: Vec<(String, String)>,
}

/// Import `document` (a `{name, text}` object of `req`) when it is foreign,
/// checking its prefixes against those `prefixes` already gave out.
/// `None` when it is Links Notation already.
///
/// # Errors
///
/// When the document cannot be imported, or gives a prefix another input
/// gave to another namespace.
pub fn import_document(
    req: &Map<String, Value>,
    document: &Map<String, Value>,
    prefixes: &mut BTreeMap<String, (String, String)>,
) -> Result<Option<ImportedDocument>, String> {
    let (Some(name), Some(text)) = (
        document.get("name").and_then(Value::as_str),
        document.get("text").and_then(Value::as_str),
    ) else {
        return Ok(None);
    };
    let Some(format) = format_of(document, text).map_err(|e| format!("input `{name}`: {e}"))?
    else {
        return Ok(None);
    };
    let options = options_of(req, document, name).map_err(|e| format!("input `{name}`: {e}"))?;
    let foundation = kernel::api::reader(req).map_err(|e| e.to_string())?;
    let imported = import(format, text, &options).map_err(|e| format!("input `{name}`: {e}"))?;
    for (prefix, namespace) in &imported.prefixes {
        let (known, by) = prefixes
            .entry(prefix.clone())
            .or_insert_with(|| (namespace.clone(), name.to_owned()));
        if known != namespace {
            return Err(format!(
                "prefix `{prefix}` is `{known}` in input `{by}` and `{namespace}` in input `{name}`: \
                 names of different things would run together; give one of them another prefix with `prefixes`"
            ));
        }
    }
    let summary = summary(name, format, &imported);
    let mut documents = imported.documents_in(&foundation);
    drop(imported);
    if documents.is_empty() {
        // An empty document is still an input of that name.
        documents.push((name.to_owned(), String::new()));
    }
    Ok(Some(ImportedDocument { summary, documents }))
}

/// Import the foreign documents among `documents` (an array of
/// `{name, text}` objects), summarising each in `imports`. `None` when
/// none of them is foreign.
fn import_documents(
    req: &Map<String, Value>,
    documents: &[Value],
    imports: &mut Vec<Value>,
    prefixes: &mut BTreeMap<String, (String, String)>,
) -> Result<Option<Value>, String> {
    let mut rewritten = Vec::new();
    let mut foreign = false;
    for document in documents {
        let imported = match document {
            Value::Object(object) => import_document(req, object, prefixes)?,
            _ => None,
        };
        let Some(imported) = imported else {
            rewritten.push(document.clone());
            continue;
        };
        imports.push(imported.summary);
        rewritten.extend(documents_json(imported.documents));
        foreign = true;
    }
    Ok(foreign.then_some(Value::Array(rewritten)))
}

/// Import the foreign documents of a kernel request. `None` when there are
/// none and the request can go to the kernel as it is.
fn import_request(req: &Map<String, Value>) -> Result<Option<(Value, Vec<Value>)>, String> {
    let mut imports = Vec::new();
    let mut prefixes = BTreeMap::new();
    let mut request = None;
    for field in DOCUMENT_FIELDS {
        let Some(Value::Array(documents)) = req.get(field) else {
            continue;
        };
        if let Some(rewritten) = import_documents(req, documents, &mut imports, &mut prefixes)? {
            request
                .get_or_insert_with(|| req.clone())
                .insert(field.to_owned(), rewritten);
        }
    }
    Ok(request.map(|request| (Value::Object(request), imports)))
}

/// Write the network of an `export` request, its foreign documents
/// imported first.
fn run_export(req: &Map<String, Value>) -> Result<Value, String> {
    let name = text_of(req, "format")?;
    let format = Format::from_name(name).ok_or_else(|| format!("unknown format `{name}`"))?;
    let (request, imports) = match import_request(req)? {
        Some((Value::Object(request), imports)) => (request, imports),
        _ => (req.clone(), Vec::new()),
    };
    let selection = kernel::api::Selection::of(&request).map_err(|e| e.to_string())?;
    let net = selection
        .network(&request, "network")
        .map_err(|e| e.to_string())?;
    let context = match req.get("context") {
        None | Some(Value::Null) => "",
        Some(Value::String(context)) => context.as_str(),
        Some(_) => return Err("`context` must be a string".to_owned()),
    };
    let exported = super::export::export(format, &net, &options_of(req, req, context)?)?;
    Ok(json!({
        "ok": true,
        "format": format.name(),
        "context": exported.context,
        "text": exported.text,
        "triples": exported.triples,
        "links": exported.links,
        "prefixes": exported.prefixes,
        "notes": exported.notes,
        "imports": imports,
    }))
}

fn failure(error: &str) -> Value {
    json!({ "ok": false, "error": error })
}

/// Run one JSON request (as a value) and return the response value.
#[must_use]
pub fn run_value(request: &Value) -> Value {
    let Some(req) = request.as_object() else {
        return kernel::api::run_value(request);
    };
    match req.get("command").and_then(Value::as_str) {
        Some("import") => match run_import(req) {
            Ok(mut response) => {
                if let Some(map) = response.as_object_mut() {
                    map.insert("ok".into(), Value::Bool(true));
                }
                response
            }
            Err(error) => failure(&error),
        },
        Some("formats") => json!({
            "ok": true,
            "formats": FORMATS.iter().map(|f| f.name()).collect::<Vec<_>>(),
            "exports": super::export::FORMATS.iter().map(|f| f.name()).collect::<Vec<_>>(),
        }),
        Some("export") => run_export(req).unwrap_or_else(|error| failure(&error)),
        Some("parse") => run_parse(req).unwrap_or_else(|error| failure(&error)),
        Some("emit") => text_of(req, "tree")
            .and_then(super::syntax::emit)
            .unwrap_or_else(|error| failure(&error)),
        _ => match import_request(req) {
            Ok(None) => kernel::api::run_value(request),
            Ok(Some((request, imports))) => {
                let mut response = kernel::api::run_value(&request);
                if let Some(map) = response.as_object_mut() {
                    map.insert("imports".into(), Value::Array(imports));
                }
                response
            }
            Err(error) => failure(&error),
        },
    }
}

fn run_parse(req: &Map<String, Value>) -> Result<Value, String> {
    let text = text_of(req, "text")?;
    let context = match req.get("context") {
        None => "text",
        Some(Value::String(context)) if !context.is_empty() => context,
        Some(_) => return Err("`context` must be a non-empty string".to_owned()),
    };
    let keep_case = flag_of(req, "keep_case")?.unwrap_or(false);
    let (request, imports) = match import_request(req)? {
        Some((Value::Object(request), imports)) => (request, imports),
        _ => (req.clone(), Vec::new()),
    };
    let selection = kernel::api::Selection::of(&request).map_err(|e| e.to_string())?;
    let network = selection
        .network(&request, "network")
        .map_err(|e| e.to_string())?;
    super::syntax::parse(network, context, text, keep_case, &imports)
}

/// Run one JSON request (as text) and return the response as text.
#[must_use]
pub fn run_json(request: &str) -> String {
    serde_json::from_str::<Value>(request).map_or_else(
        // The kernel words the error for a request that is not JSON.
        |_| kernel::api::run_json(request),
        |value| {
            let mut response = run_value(&value);
            response.sort_all_objects();
            response.to_string()
        },
    )
}

#[cfg(test)]
#[path = "../../tests/internal/import/api.rs"]
mod tests;
