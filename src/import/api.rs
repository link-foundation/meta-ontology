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

/// Run one JSON request (as text) and return the response as text.
#[must_use]
pub fn run_json(request: &str) -> String {
    serde_json::from_str::<Value>(request).map_or_else(
        // The kernel words the error for a request that is not JSON.
        |_| kernel::api::run_json(request),
        |value| run_value(&value).to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TURTLE: &str = "@prefix ex: <http://example.org/> .\n\
        @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
        ex:Cat rdfs:subClassOf ex:Animal ; rdfs:label \"cat\"@en .\n";

    fn run(request: &Value) -> Value {
        let response = run_value(request);
        // Text in, text out gives the same answer.
        let text: Value = serde_json::from_str(&run_json(&request.to_string())).unwrap();
        assert_eq!(text, response);
        response
    }

    #[test]
    fn rdfs_entailment_survives_a_dataset_round_trip_with_scoped_blank_nodes() {
        let network = json!([
            { "name": "course", "format": "turtle", "text": concat!(
                "@prefix ex: <https://example.org/class/> .\n",
                "@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n",
                "ex:Student rdfs:subClassOf ex:Person .\n",
                "ex:Person rdfs:subClassOf ex:Thing .\n",
                "_:learner a ex:Student .\n",
            ) },
            { "name": "catalog", "format": "turtle", "text": concat!(
                "@prefix ex: <https://example.org/class/> .\n",
                "_:learner a ex:Document .\n",
            ) },
        ]);
        let exported = run(&json!({"command":"export","format":"nquads",
            "context":"course","network":network}));
        assert_eq!(exported["ok"], true, "{exported}");
        let imported = json!([{"name":"course","format":"nquads","text":exported["text"]}]);
        let hash = |network| {
            let result = run(&json!({"command":"hash","mode":"named","network":network}));
            assert_eq!(result["ok"], true, "{result}");
            result["hash"].clone()
        };
        assert_eq!(hash(&network), hash(&imported));

        let mut documents = imported.as_array().unwrap().clone();
        documents.push(json!({"name":"theories.rdf",
            "text":include_str!("../../networks/theories/rdf.lino")}));
        let prove = |goal| {
            let result = run(&json!({"command":"prove","network":documents,"goal":goal}));
            assert_eq!(result["ok"], true, "{result}");
            result["verdict"].clone()
        };
        assert_eq!(prove("('https://example.org/class/Student' (rdfs.subClassOf 'https://example.org/class/Thing'))"), "proven");
        assert_eq!(
            prove("(_.course.b.learner (rdf.type 'https://example.org/class/Thing'))"),
            "proven"
        );
        assert_eq!(
            prove("(_.catalog.b.learner (rdf.type 'https://example.org/class/Document'))"),
            "proven"
        );
        assert_eq!(
            prove("(_.catalog.b.learner (rdf.type 'https://example.org/class/Thing'))"),
            "unknown"
        );
    }

    #[test]
    fn a_document_is_imported_by_format_or_by_file_name() {
        let by_format = run(&json!({
            "command": "import", "format": "turtle", "text": TURTLE, "context": "zoo",
        }));
        assert_eq!(by_format["ok"], true, "{by_format}");
        assert_eq!(by_format["format"], "turtle");
        assert_eq!(by_format["context"], "zoo");
        assert_eq!(by_format["statements"], 2);
        assert_eq!(by_format["links"], 3);
        assert_eq!(by_format["notes"], json!([]));
        assert_eq!(by_format["documents"][0]["name"], "zoo");
        assert_eq!(by_format["documents"][0]["text"], by_format["lino"]);
        // What the document calls `ex` is its own abbreviation: the name is
        // the IRI, and the abbreviation is handed back.
        let lino = by_format["lino"].as_str().unwrap();
        assert!(
            lino.contains("rdfs.subClassOf 'http://example.org/Animal'"),
            "{lino}"
        );
        assert_eq!(
            by_format["prefixes"],
            json!({ "rdfs": "http://www.w3.org/2000/01/rdf-schema#" })
        );
        assert_eq!(
            by_format["declared"],
            json!({ "ex": "http://example.org/" })
        );
        // The caller can pass it on, or ask for whatever is declared.
        let passed = run(&json!({
            "command": "import", "format": "turtle", "text": TURTLE, "context": "zoo",
            "prefixes": by_format["declared"],
        }));
        let adopted = run(&json!({
            "command": "import", "format": "turtle", "text": TURTLE, "context": "zoo",
            "declared_prefixes": true,
        }));
        assert_eq!(passed, adopted);
        assert_eq!(adopted["links"], 4);
        assert_eq!(adopted["prefixes"]["ex"], "http://example.org/");
        assert_eq!(adopted["declared"], json!({}));
        let lino = adopted["lino"].as_str().unwrap();
        assert!(lino.contains("rdfs.subClassOf ex.Animal"), "{lino}");

        let mut by_file = run(&json!({
            "command": "import", "file": "data/zoo.TTL", "text": TURTLE, "context": "zoo",
        }));
        assert_eq!(by_file, by_format);
        by_file = run(&json!({ "command": "import", "file": "zoo.doc", "text": TURTLE }));
        assert_eq!(
            by_file["error"],
            "the format of `zoo.doc` cannot be told from its name; give `format`"
        );
    }

    #[test]
    fn what_is_imported_reads_back_as_the_same_links() {
        let imported = run(&json!({ "command": "import", "format": "turtle", "text": TURTLE }));
        let lino = imported["lino"].as_str().unwrap();
        let hash = |text: &str| run(&json!({ "command": "hash", "network": text }))["hash"].clone();
        let again = kernel::Network::from_lino("import", lino)
            .unwrap()
            .to_lino();
        assert_eq!(again, lino);
        assert_eq!(hash(&again), hash(lino));
        let checked = run(&json!({ "command": "lint", "network": lino }));
        assert_eq!(checked["redefinitions"], json!([]), "{checked}");
    }

    #[test]
    fn an_import_is_written_with_the_words_of_the_selected_foundation() {
        let foundations = "de: foundation de\n  conjunction und\n  rule regel\n";
        let kif = "(subclass Human Animal)\n(instance Socrates Human)\n\
                   (=> (and (subclass ?C ?D) (instance ?X ?C)) (instance ?X ?D))\n";
        let document = json!({
            "name": "sumo", "format": "kif", "namespace": "sumo", "rules": true, "text": kif,
        });
        let mut request = document.clone();
        request["command"] = json!("import");
        request["foundation"] = json!("de");
        request["foundations"] = json!(foundations);
        let imported = run(&request);
        let lino = imported["lino"].as_str().unwrap();
        // The rule is one link, written with the foundation's words for
        // `rule` and for the conjunction of its premises.
        assert!(
            lino.contains(
                ": regel (und ($C (sumo.subclass $D)) ($X (sumo.instance $C))) ($X (sumo.instance $D))\n"
            ),
            "{lino}"
        );
        // Under that foundation the kernel derives with it; under the core,
        // whose word for a rule is `rule`, the same text holds no rule.
        let goal = "(sumo.Socrates (sumo.instance sumo.Animal))";
        let proven = run(&json!({
            "command": "prove", "goal": goal, "foundation": "de", "foundations": foundations,
            "network": [document],
        }));
        assert_eq!(proven["verdict"], "proven", "{proven}");
        assert_eq!(proven["imports"][0]["links"], imported["links"]);
        let core = run(&json!({ "command": "prove", "goal": goal, "network": lino }));
        assert_eq!(core["verdict"], "unknown", "{core}");
    }

    #[test]
    fn options_are_read_from_the_request() {
        let response = run(&json!({
            "command": "import", "format": "kif", "context": "merge", "namespace": "sumo",
            "text": "(subclass Human Hominid)\n(=> (instance ?X Human) (instance ?X Hominid))\n",
            "rules": true,
        }));
        assert_eq!(response["ok"], true, "{response}");
        let lino = response["lino"].as_str().unwrap();
        assert!(
            lino.starts_with("sumo.Human\n  sumo.subclass sumo.Hominid\n"),
            "{lino}"
        );
        assert!(lino.contains("sumo.rule."), "{lino}");

        let response = run(&json!({
            "command": "import", "format": "turtle",
            "prefixes": { "zoo": "http://example.org/" }, "base": "http://example.org/",
            "text": "<Cat> a <Animal> .",
        }));
        assert_eq!(response["lino"], "zoo.Cat\n  rdf.type zoo.Animal\nrdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'\nzoo: namespace 'http://example.org/'\n");

        for (field, value, error) in [
            ("namespace", json!(1), "`namespace` must be a string"),
            ("base", json!([]), "`base` must be a string"),
            (
                "prefixes",
                json!("x"),
                "`prefixes` must be an object of prefix: namespace IRI",
            ),
            (
                "prefixes",
                json!({"x": 1}),
                "the namespace of prefix `x` must be a string",
            ),
            (
                "languages",
                json!("en"),
                "`languages` must be an array of strings",
            ),
            (
                "languages",
                json!([1]),
                "`languages` must be an array of strings",
            ),
            ("rules", json!("yes"), "`rules` must be true or false"),
            (
                "declared_prefixes",
                json!(1),
                "`declared_prefixes` must be true or false",
            ),
            ("context", json!(""), "`context` must be a non-empty string"),
            ("format", json!(7), "`format` must be a string"),
            ("file", json!(7), "`file` must be a string"),
        ] {
            let mut request = json!({ "command": "import", "format": "turtle", "text": "" });
            if field == "file" {
                request.as_object_mut().unwrap().remove("format");
            }
            request[field] = value;
            let response = run(&request);
            assert_eq!(response["ok"], false, "{field}");
            assert_eq!(response["error"], error, "{field}");
        }
    }

    #[test]
    fn mistakes_are_answers_and_never_panics() {
        let error = |request: Value| {
            let response = run(&request);
            assert_eq!(response["ok"], false, "{request} -> {response}");
            response["error"].as_str().unwrap().to_owned()
        };
        assert_eq!(
            error(json!({ "command": "import", "format": "turtle" })),
            "missing string field `text`"
        );
        assert_eq!(
            error(json!({ "command": "import", "text": "" })),
            "give the `format` of the text, or its `file` name"
        );
        assert_eq!(
            error(json!({ "command": "import", "text": "", "format": "lino" })),
            "give the `format` of the text, or its `file` name"
        );
        assert_eq!(
            error(json!({ "command": "import", "text": "", "format": "docx" })),
            "unknown format `docx`; the formats are ntriples, nquads, turtle, rdfxml, jsonld, kif, wikidata, conceptnet, framenet, text (and `lino`)"
        );
        assert_eq!(
            error(json!({ "command": "import", "format": "turtle", "text": "ex:a ex:b" })),
            "line 1: the prefix `ex:` is not declared"
        );
        assert_eq!(
            error(
                json!({ "command": "import", "format": "turtle", "text": "", "foundation": "nope" })
            ),
            error(json!({ "command": "hash", "network": "", "foundation": "nope" })),
        );
        assert_eq!(
            error(
                json!({ "command": "merge", "inputs": [{ "name": "a", "format": "kif", "text": "(" }] })
            ),
            "input `a`: line 1: the list that starts here is never closed"
        );
        // Not JSON, not an object, no command: the kernel's own answers.
        assert_eq!(run_json("{"), kernel::api::run_json("{"));
        assert_eq!(run_value(&json!(3)), kernel::api::run_value(&json!(3)));
        assert_eq!(run_value(&json!({})), kernel::api::run_value(&json!({})));
    }

    #[test]
    fn the_formats_are_listed_and_kernel_requests_pass_through() {
        let formats = run(&json!({ "command": "formats" }));
        assert_eq!(
            formats["formats"],
            json!([
                "ntriples",
                "nquads",
                "turtle",
                "rdfxml",
                "jsonld",
                "kif",
                "wikidata",
                "conceptnet",
                "framenet",
                "text"
            ])
        );
        for request in [
            json!({ "command": "version" }),
            json!({ "command": "hash", "network": "a: b c" }),
            json!({ "command": "merge", "inputs": [{ "name": "a", "text": "a: b c" }] }),
            json!({ "command": "merge", "inputs": "a: b c" }),
            json!({ "command": "merge", "inputs": [3, { "name": "a" }] }),
            json!({ "command": "nonsense" }),
        ] {
            assert_eq!(run(&request), kernel::api::run_value(&request), "{request}");
        }
    }

    #[test]
    fn every_kernel_command_reads_foreign_documents() {
        // SUMO's `subclass` is aligned with `rdfs.subClassOf` by a rule.
        let rule = "transitive: rule (and ($x (rdfs.subClassOf $y)) ($y (rdfs.subClassOf $z))) ($x (rdfs.subClassOf $z))\n\
            aligned: rule ($x (ex.subclass $y)) ($x (rdfs.subClassOf $y))\n";
        let network = json!([
            { "name": "zoo", "format": "turtle", "text": TURTLE },
            { "name": "sumo", "file": "zoo.kif", "namespace": "ex",
              "text": "(subclass Animal Being)" },
            { "name": "rules", "text": rule },
        ]);
        // One `prefixes` beside the command names every document's IRIs.
        let ex = json!({ "ex": "http://example.org/" });
        let proved = run(&json!({
            "command": "prove", "network": network, "prefixes": ex,
            "goal": "(ex.Cat (rdfs.subClassOf ex.Being))",
        }));
        assert_eq!(proved["verdict"], "proven", "{proved}");
        assert_eq!(proved["imports"].as_array().unwrap().len(), 2);
        assert_eq!(proved["imports"][1]["format"], "kif");

        // The same links, imported beforehand, hash the same.
        let lino = |format: &str, namespace: &str, text: &str| {
            run(&json!({
                "command": "import", "format": format, "namespace": namespace, "text": text,
                "prefixes": ex,
            }))["lino"]
                .clone()
        };
        let hash = |network: Value| {
            run(&json!({
                "command": "hash", "mode": "named", "network": network, "prefixes": ex,
            }))["hash"]
                .clone()
        };
        assert_eq!(
            hash(network),
            hash(json!([
                { "name": "zoo", "text": lino("turtle", "zoo", TURTLE) },
                { "name": "sumo", "text": lino("kif", "ex", "(subclass Animal Being)") },
                { "name": "rules", "text": rule },
            ]))
        );
        let bisimilar = run(&json!({
            "command": "bisimilar",
            "a": [{ "name": "a", "format": "turtle", "text": TURTLE, "prefixes": ex }],
            "b": [{ "name": "b", "text": lino("turtle", "b", TURTLE) }],
        }));
        assert_eq!(bisimilar["ok"], true, "{bisimilar}");
        assert_eq!(bisimilar["bisimilar"], true, "{bisimilar}");
        assert_eq!(bisimilar["imports"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn a_resource_has_one_name_whatever_its_document_calls_it() {
        // The same statement three times: under the prefix `ex`, under the
        // prefix `e`, and with no prefix at all.
        let triples = "<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://example.org/Animal> .\n";
        let other = "@prefix e: <http://example.org/> .\n\
            @prefix s: <http://www.w3.org/2000/01/rdf-schema#> .\n\
            e:Cat s:subClassOf e:Animal ; s:label \"cat\"@en .\n";
        let hash = |format: &str, text: &str, options: Value| {
            let mut request = json!({
                // Names count: the structural hash is blind to them.
                "command": "hash", "mode": "named",
                "network": [{ "name": "zoo", "format": format, "text": text }],
            });
            for (key, value) in options.as_object().unwrap() {
                request[key] = value.clone();
            }
            let response = run(&request);
            assert_eq!(response["ok"], true, "{response}");
            response["hash"].clone()
        };
        assert_eq!(
            hash("turtle", TURTLE, json!({})),
            hash("turtle", other, json!({}))
        );
        let ex = json!({ "prefixes": { "ex": "http://example.org/" } });
        assert_eq!(
            hash("turtle", TURTLE, ex.clone()),
            hash("turtle", other, ex.clone())
        );
        assert_ne!(
            hash("turtle", TURTLE, json!({})),
            hash("turtle", TURTLE, ex)
        );
        let merged = run(&json!({
            "command": "merge",
            "inputs": [
                { "name": "zoo", "format": "turtle", "text": TURTLE },
                { "name": "other", "format": "turtle", "text": other },
                { "name": "plain", "format": "ntriples", "text": triples },
            ],
        }));
        let lino = merged["lino"].as_str().unwrap();
        assert_eq!(lino.matches("rdfs.subClassOf").count(), 1, "{lino}");
        // One fact, and under it every document that states it.
        assert!(
            lino.contains(concat!(
                "  rdfs.subClassOf 'http://example.org/Animal'\n",
                "    provenance zoo\n",
                "    provenance other\n",
                "    provenance plain\n",
            )),
            "{lino}"
        );

        // Adopting what each document declares is asking for two namings.
        // Here they agree on the namespace of every prefix they share...
        let adopted = run(&json!({
            "command": "merge", "declared_prefixes": true,
            "inputs": [
                { "name": "zoo", "format": "turtle", "text": TURTLE },
                { "name": "other", "format": "turtle", "text": other },
            ],
        }));
        assert_eq!(adopted["ok"], true, "{adopted}");
        // ... and here they do not: `ex.Cat` would be two different things.
        let clash = TURTLE.replace("http://example.org/", "http://example.com/");
        let refused = run(&json!({
            "command": "merge", "declared_prefixes": true,
            "inputs": [
                { "name": "zoo", "format": "turtle", "text": TURTLE },
                { "name": "com", "format": "turtle", "text": clash },
            ],
        }));
        assert_eq!(refused["ok"], false, "{refused}");
        assert_eq!(
            refused["error"],
            "prefix `ex` is `http://example.org/` in input `zoo` and `http://example.com/` in input `com`: names of different things would run together; give one of them another prefix with `prefixes`"
        );
        // A document's own option wins over the request's.
        let settled = run(&json!({
            "command": "merge", "declared_prefixes": true,
            "inputs": [
                { "name": "zoo", "format": "turtle", "text": TURTLE },
                { "name": "com", "format": "turtle", "text": clash, "declared_prefixes": false },
            ],
        }));
        assert_eq!(settled["ok"], true, "{settled}");
        assert_eq!(
            settled["imports"][1]["declared"],
            json!({ "ex": "http://example.com/" })
        );
    }

    #[test]
    fn foreign_documents_merge_with_each_other_and_with_links() {
        let kif = "(subclass Cat Animal)\n";
        let quads = "<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#seeAlso> <http://example.org/Felis> <http://example.org/graph> .\n\
                     <http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://example.org/Animal> .\n";
        let merged = run(&json!({
            "command": "merge",
            "prefixes": { "ex": "http://example.org/" },
            "inputs": [
                { "name": "zoo", "format": "turtle", "text": TURTLE },
                { "name": "more", "file": "more.nq", "text": quads },
                { "name": "sumo", "format": "kif", "namespace": "ex", "text": kif },
                { "name": "empty", "format": "ntriples", "text": "" },
                { "name": "own", "format": "lino", "text": "ex.Felis\n  rdfs.subClassOf ex.Animal" },
                { "name": "plain", "text": "ex.Tiger\n  rdfs.subClassOf ex.Felis" },
            ],
        }));
        assert_eq!(merged["ok"], true, "{merged}");
        let imports = merged["imports"].as_array().unwrap();
        let names: Vec<&str> = imports
            .iter()
            .map(|i| i["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["zoo", "more", "sumo", "empty"]);
        assert_eq!(imports[1]["format"], "nquads");
        assert_eq!(imports[3]["links"], 0);
        let lino = merged["lino"].as_str().unwrap();
        // The statement both RDF documents make is one link of the merge,
        // and what says so is indented under it.
        assert!(
            lino.contains(concat!(
                "ex.Cat\n",
                "  rdfs.subClassOf ex.Animal\n",
                "    provenance zoo\n",
                "    provenance more\n",
            )),
            "{lino}"
        );
        // A named graph is the context of what it holds.
        assert!(
            lino.contains("  rdfs.seeAlso ex.Felis\n    provenance ex.graph\n"),
            "{lino}"
        );
        assert!(
            lino.contains("  ex.subclass ex.Animal\n    provenance sumo\n"),
            "{lino}"
        );
        // Links Notation inputs describe their names the same way.
        assert!(
            lino.contains("ex.Felis\n  rdfs.subClassOf ex.Animal\n    provenance own\n"),
            "{lino}"
        );
        assert!(
            lino.contains("ex.Tiger\n  rdfs.subClassOf ex.Felis\n    provenance plain\n"),
            "{lino}"
        );
        assert_eq!(merged["conflicts"], json!([]));
    }
}
