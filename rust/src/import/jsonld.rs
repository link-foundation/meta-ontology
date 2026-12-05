//! JSON-LD, the format Schema.org and most web APIs publish in.
//!
//! What is read: an inline `@context` (`@base`, `@vocab`, `@language`, term
//! definitions with `@id`, `@type`, `@container`, `@language` and
//! `@reverse`, keyword aliases, arrays of contexts, `null` to reset), node
//! objects (`@id`, `@type`, `@graph`, `@reverse`, `@included`, `@nest`,
//! nested nodes), value objects (`@value` with `@type` or `@language`),
//! `@list` and `@set`, language and index maps, and native JSON values
//! (`true` is `xsd:boolean`, `1` is `xsd:integer`, `1.5` is `xsd:double`).
//!
//! What is not: a context that is only a URL would have to be fetched, and
//! an importer fetches nothing; the URL is reported and the keys it would
//! have defined are counted as skipped. Contexts scoped to a term or a type
//! are reported and not applied.
//!
//! JSON object members have no order, so they are read in the order of
//! their keys: the same document gives the same links whichever JSON
//! library parsed it.

use std::collections::HashMap;

use serde_json::{Map, Number, Value};

use super::names::{is_absolute, resolve, Node, Sink, RDF, XSD};
use super::turtle;
use super::{ImportError, Options};

/// What a context says about one term.
#[derive(Debug, Clone, Default)]
struct Definition {
    /// The IRI (or keyword) the term stands for; `None` when it is mapped
    /// to nothing.
    iri: Option<String>,
    /// `@id`, `@vocab`, `@json`, `@none` or a datatype IRI.
    coercion: Option<String>,
    /// `@list`, `@set`, `@language` or `@index`.
    container: Option<&'static str>,
    /// The language of plain strings.
    language: Language,
    /// The property points from the value to the node.
    reverse: bool,
}

/// The language a term gives the plain strings of its values.
#[derive(Debug, Clone, Default)]
enum Language {
    /// The language of the context.
    #[default]
    Inherited,
    /// No language (`"@language": null`).
    Plain,
    /// This language.
    Tag(String),
}

/// The active context.
#[derive(Debug, Clone, Default)]
struct Context {
    base: Option<String>,
    vocab: Option<String>,
    language: Option<String>,
    terms: HashMap<String, Definition>,
}

/// `@word`: a keyword, or reserved to become one.
fn is_keyword(text: &str) -> bool {
    text.strip_prefix('@')
        .is_some_and(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_alphabetic()))
}

fn fail<T>(message: impl Into<String>) -> Result<T, ImportError> {
    Err(ImportError::at(0, message))
}

/// The members of an object in the order of their keys.
fn sorted(map: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut members: Vec<_> = map.iter().collect();
    members.sort_by(|a, b| a.0.cmp(b.0));
    members
}

/// A value as a list: an array is its items, anything else is one item.
fn items(value: &Value) -> &[Value] {
    match value {
        Value::Array(items) => items,
        other => std::slice::from_ref(other),
    }
}

/// The member of `map` that is `keyword`, under that name or an alias.
fn keyword<'v>(map: &'v Map<String, Value>, context: &Context, keyword: &str) -> Option<&'v Value> {
    map.get(keyword).or_else(|| {
        sorted(map)
            .into_iter()
            .find(|(key, _)| {
                context
                    .terms
                    .get(key.as_str())
                    .and_then(|definition| definition.iri.as_deref())
                    == Some(keyword)
            })
            .map(|(_, value)| value)
    })
}

/// The lexical form and the XSD type of a JSON number.
#[allow(clippy::float_cmp)]
fn number(n: &Number) -> (String, &'static str) {
    if let Some(i) = n.as_i64() {
        return (i.to_string(), "integer");
    }
    if let Some(u) = n.as_u64() {
        return (u.to_string(), "integer");
    }
    let f = n.as_f64().unwrap_or(f64::NAN);
    if f.fract() == 0.0 && f.abs() < 1e21 {
        return (format!("{f:.0}"), "integer");
    }
    // The canonical form of `xsd:double`: `1.5E0`, `1.0E21`.
    let text = format!("{f:E}");
    let text = match text.split_once('E') {
        Some((mantissa, exponent)) if !mantissa.contains('.') => {
            format!("{mantissa}.0E{exponent}")
        }
        _ => text,
    };
    (text, "double")
}

struct Reader<'a> {
    sink: &'a mut Sink,
    base: Option<String>,
}

impl Reader<'_> {
    // --- contexts ---------------------------------------------------------

    fn context(&mut self, active: &Context, local: &Value) -> Result<Context, ImportError> {
        let mut result = active.clone();
        for item in items(local) {
            match item {
                Value::Null => {
                    result = Context {
                        base: self.base.clone(),
                        ..Context::default()
                    };
                }
                Value::String(url) => self.sink.note(format!(
                    "the remote context `{url}` was not fetched: the terms it defines have no IRI here"
                )),
                Value::Object(map) => self.define_all(&mut result, map)?,
                _ => return fail("a context is an object, a string, null or an array of those"),
            }
        }
        Ok(result)
    }

    fn define_all(
        &mut self,
        context: &mut Context,
        map: &Map<String, Value>,
    ) -> Result<(), ImportError> {
        match map.get("@base") {
            None => {}
            Some(Value::Null) => context.base = None,
            Some(Value::String(base)) => {
                context.base = Some(resolve(context.base.as_deref(), base));
            }
            Some(_) => return fail("`@base` is a string or null"),
        }
        match map.get("@vocab") {
            None => {}
            Some(Value::Null) => context.vocab = None,
            Some(Value::String(vocab)) => {
                let mut state = HashMap::new();
                context.vocab = Some(
                    self.context_iri(context, map, vocab, &mut state)?
                        .filter(|iri| !is_keyword(iri))
                        .unwrap_or_else(|| resolve(context.base.as_deref(), vocab)),
                );
            }
            Some(_) => return fail("`@vocab` is a string or null"),
        }
        match map.get("@language") {
            None => {}
            Some(Value::Null) => context.language = None,
            Some(Value::String(language)) => context.language = Some(language.clone()),
            Some(_) => return fail("`@language` is a string or null"),
        }
        if map.contains_key("@import") {
            self.sink
                .note("`@import` in a context names a remote context, which was not fetched");
        }
        let mut state = HashMap::new();
        for (term, _) in sorted(map) {
            if !is_keyword(term) {
                self.define(context, map, term, &mut state)?;
            }
        }
        Ok(())
    }

    /// Define `term` from the local context `map`. `state` holds `false`
    /// for a term being defined and `true` for one that is done, so that a
    /// term may be defined through another one of the same context.
    fn define(
        &mut self,
        context: &mut Context,
        map: &Map<String, Value>,
        term: &str,
        state: &mut HashMap<String, bool>,
    ) -> Result<(), ImportError> {
        match state.get(term) {
            Some(true) => return Ok(()),
            Some(false) => return fail(format!("the term `{term}` is defined through itself")),
            None => {}
        }
        let Some(value) = map.get(term) else {
            return Ok(());
        };
        state.insert(term.to_owned(), false);
        let mut definition = Definition::default();
        match value {
            Value::Null => {}
            Value::String(iri) => {
                definition.iri = self.context_iri(context, map, iri, state)?;
                // A term that stands for a namespace is a prefix.
                if let Some(namespace) = &definition.iri {
                    if namespace.ends_with(['/', '#']) {
                        self.sink.namer.declare(term, namespace);
                    }
                }
            }
            Value::Object(object) => {
                match (object.get("@reverse"), object.get("@id")) {
                    (Some(Value::String(iri)), _) => {
                        definition.reverse = true;
                        definition.iri = self.context_iri(context, map, iri, state)?;
                    }
                    (Some(_), _) => return fail(format!("`@reverse` of `{term}` is a string")),
                    (None, Some(Value::Null)) => {}
                    (None, Some(Value::String(iri))) if iri != term => {
                        definition.iri = self.context_iri(context, map, iri, state)?;
                    }
                    (None, Some(Value::String(_)) | None) => {
                        definition.iri = self.compact(context, map, term, state)?;
                    }
                    (None, Some(_)) => return fail(format!("`@id` of `{term}` is a string")),
                }
                match object.get("@type") {
                    None | Some(Value::Null) => {}
                    Some(Value::String(kind)) => {
                        definition.coercion = if is_keyword(kind) {
                            Some(kind.clone())
                        } else {
                            Some(
                                self.context_iri(context, map, kind, state)?
                                    .unwrap_or_else(|| kind.clone()),
                            )
                        };
                    }
                    Some(_) => return fail(format!("`@type` of `{term}` is a string")),
                }
                if let Some(container) = object.get("@container") {
                    let named: Vec<&str> =
                        items(container).iter().filter_map(Value::as_str).collect();
                    definition.container = ["@list", "@language", "@index", "@set"]
                        .into_iter()
                        .find(|known| named.contains(known));
                    if named
                        .iter()
                        .any(|name| matches!(*name, "@graph" | "@id" | "@type"))
                    {
                        self.sink.note(format!(
                            "the container of `{term}` ({}) is not read as a map: its values are read as plain values",
                            named.join(" ")
                        ));
                    }
                }
                match object.get("@language") {
                    None => {}
                    Some(Value::Null) => definition.language = Language::Plain,
                    Some(Value::String(language)) => {
                        definition.language = Language::Tag(language.clone());
                    }
                    Some(_) => return fail(format!("`@language` of `{term}` is a string or null")),
                }
                if object.contains_key("@context") {
                    self.sink.note(format!(
                        "the context scoped to the term `{term}` was not applied"
                    ));
                }
            }
            _ => {
                return fail(format!(
                    "the definition of `{term}` is a string, an object or null"
                ))
            }
        }
        context.terms.insert(term.to_owned(), definition);
        state.insert(term.to_owned(), true);
        Ok(())
    }

    /// The IRI a string of a context stands for.
    fn context_iri(
        &mut self,
        context: &mut Context,
        map: &Map<String, Value>,
        value: &str,
        state: &mut HashMap<String, bool>,
    ) -> Result<Option<String>, ImportError> {
        if is_keyword(value) {
            return Ok(Some(value.to_owned()));
        }
        if map.contains_key(value) {
            self.define(context, map, value, state)?;
        }
        if let Some(definition) = context.terms.get(value) {
            return Ok(definition.iri.clone());
        }
        self.compact(context, map, value, state)
    }

    /// `prefix:suffix` or a word of the vocabulary, inside a context.
    fn compact(
        &mut self,
        context: &mut Context,
        map: &Map<String, Value>,
        value: &str,
        state: &mut HashMap<String, bool>,
    ) -> Result<Option<String>, ImportError> {
        if let Some((prefix, suffix)) = value.split_once(':') {
            if prefix == "_" || suffix.starts_with("//") {
                return Ok(Some(value.to_owned()));
            }
            if map.contains_key(prefix) {
                self.define(context, map, prefix, state)?;
            }
            if let Some(namespace) = context.terms.get(prefix).and_then(|d| d.iri.as_deref()) {
                if !is_keyword(namespace) {
                    return Ok(Some(format!("{namespace}{suffix}")));
                }
            }
            return Ok(Some(value.to_owned()));
        }
        Ok(context
            .vocab
            .as_ref()
            .map(|vocab| format!("{vocab}{value}")))
    }

    // --- expansion --------------------------------------------------------

    /// The IRI (or keyword, or `_:label`) `value` stands for. With `vocab`
    /// terms and the vocabulary apply; with `relative` what is left is
    /// resolved against the base.
    fn expand(context: &Context, value: &str, vocab: bool, relative: bool) -> Option<String> {
        if is_keyword(value) {
            return Some(value.to_owned());
        }
        if vocab {
            if let Some(definition) = context.terms.get(value) {
                return definition.iri.clone();
            }
        }
        if let Some((prefix, suffix)) = value.split_once(':') {
            if prefix == "_" || suffix.starts_with("//") {
                return Some(value.to_owned());
            }
            if let Some(namespace) = context.terms.get(prefix).and_then(|d| d.iri.as_deref()) {
                if !is_keyword(namespace) {
                    return Some(format!("{namespace}{suffix}"));
                }
            }
            if is_absolute(value) {
                return Some(value.to_owned());
            }
        }
        if vocab {
            if let Some(vocabulary) = &context.vocab {
                return Some(format!("{vocabulary}{value}"));
            }
        }
        relative.then(|| resolve(context.base.as_deref(), value))
    }

    /// The node a reference names.
    fn reference(&mut self, context: &Context, value: &str, vocab: bool) -> Node {
        let iri = Self::expand(context, value, vocab, true).unwrap_or_else(|| value.to_owned());
        if let Some(label) = iri.strip_prefix("_:") {
            return Node::Blank(label.to_owned());
        }
        if !is_absolute(&iri) {
            self.sink
                .note("relative IRIs were kept as written: no base IRI is known");
        }
        Node::Iri(iri)
    }

    // --- nodes ------------------------------------------------------------

    /// A value of the document: the default graph when it only holds
    /// `@graph`, a node otherwise.
    fn top(&mut self, value: &Value, outer: &Context) -> Result<(), ImportError> {
        let Value::Object(object) = value else {
            return fail("a JSON-LD document is a node object or an array of node objects");
        };
        let own;
        let context = match object.get("@context") {
            Some(local) => {
                own = self.context(outer, local)?;
                &own
            }
            None => outer,
        };
        let members = keyword(object, context, "@graph");
        let only_a_graph = object.iter().all(|(key, value)| {
            key == "@context" || members.is_some_and(|members| std::ptr::eq(members, value))
        });
        if only_a_graph {
            for member in members.map_or(&[][..], items) {
                self.top(member, context)?;
            }
            return Ok(());
        }
        self.node(object, outer, None).map(|_| ())
    }

    fn node(
        &mut self,
        object: &Map<String, Value>,
        outer: &Context,
        graph: Option<&Node>,
    ) -> Result<Node, ImportError> {
        let own;
        let context = match object.get("@context") {
            Some(local) => {
                own = self.context(outer, local)?;
                &own
            }
            None => outer,
        };
        let subject = match keyword(object, context, "@id") {
            Some(Value::String(id)) => self.reference(context, id, false),
            Some(_) => return fail("`@id` is a string"),
            None => self.sink.fresh(),
        };
        if let Some(members) = keyword(object, context, "@graph") {
            for member in items(members) {
                let Value::Object(member) = member else {
                    return fail("the members of `@graph` are node objects");
                };
                self.node(member, context, Some(&subject))?;
            }
        }
        self.properties(object, &subject, context, graph)?;
        Ok(subject)
    }

    fn properties(
        &mut self,
        object: &Map<String, Value>,
        subject: &Node,
        context: &Context,
        graph: Option<&Node>,
    ) -> Result<(), ImportError> {
        for (key, value) in sorted(object) {
            let Some(expanded) = Self::expand(context, key, true, false) else {
                self.sink
                    .count("keys that have no IRI in the context and were skipped");
                continue;
            };
            match expanded.as_str() {
                "@context" | "@id" | "@graph" | "@index" | "@version" | "@direction" => {}
                "@type" => {
                    for kind in items(value) {
                        let Value::String(kind) = kind else {
                            return fail("`@type` is a string or an array of strings");
                        };
                        let class = self.reference(context, kind, true);
                        self.sink
                            .triple(subject, &format!("{RDF}type"), &class, graph);
                    }
                }
                "@reverse" => {
                    let Value::Object(reverse) = value else {
                        return fail("`@reverse` is an object");
                    };
                    for (key, value) in sorted(reverse) {
                        let Some(predicate) =
                            Self::expand(context, key, true, false).filter(|p| is_absolute(p))
                        else {
                            self.sink
                                .count("keys that have no IRI in the context and were skipped");
                            continue;
                        };
                        let definition = Definition {
                            reverse: true,
                            ..context.terms.get(key.as_str()).cloned().unwrap_or_default()
                        };
                        self.values(subject, &predicate, value, &definition, context, graph)?;
                    }
                }
                "@included" => {
                    for included in items(value) {
                        let Value::Object(included) = included else {
                            return fail("the members of `@included` are node objects");
                        };
                        self.node(included, context, graph)?;
                    }
                }
                "@nest" => {
                    for nested in items(value) {
                        let Value::Object(nested) = nested else {
                            return fail("the members of `@nest` are objects");
                        };
                        self.properties(nested, subject, context, graph)?;
                    }
                }
                other if is_keyword(other) => {
                    self.sink.count("keyword members that were not read");
                }
                predicate => {
                    if !is_absolute(predicate) {
                        self.sink
                            .count("keys that have no IRI in the context and were skipped");
                        continue;
                    }
                    let definition = context.terms.get(key.as_str()).cloned().unwrap_or_default();
                    self.values(subject, predicate, value, &definition, context, graph)?;
                }
            }
        }
        Ok(())
    }

    fn emit(
        &mut self,
        subject: &Node,
        predicate: &str,
        object: &Node,
        definition: &Definition,
        graph: Option<&Node>,
    ) {
        if !definition.reverse {
            self.sink.triple(subject, predicate, object, graph);
        } else if matches!(object, Node::Literal { .. }) {
            self.sink
                .count("reverse properties with a literal value, which were skipped");
        } else {
            self.sink.triple(object, predicate, subject, graph);
        }
    }

    /// The values of one property of one node.
    fn values(
        &mut self,
        subject: &Node,
        predicate: &str,
        value: &Value,
        definition: &Definition,
        context: &Context,
        graph: Option<&Node>,
    ) -> Result<(), ImportError> {
        match (value, definition.container) {
            (Value::Null, _) => {}
            (Value::Array(members), Some("@list")) => {
                let list = self.list(members, definition, context, graph)?;
                self.emit(subject, predicate, &list, definition, graph);
            }
            (Value::Array(members), _) => {
                for member in members {
                    self.values(subject, predicate, member, definition, context, graph)?;
                }
            }
            (Value::Object(by_language), Some("@language")) => {
                for (language, texts) in sorted(by_language) {
                    for text in items(texts) {
                        let Value::String(text) = text else {
                            return fail("the values of a language map are strings");
                        };
                        let object = if language == "@none" {
                            Node::string(text.clone())
                        } else {
                            Node::tagged(text.clone(), language.clone())
                        };
                        self.emit(subject, predicate, &object, definition, graph);
                    }
                }
            }
            (Value::Object(by_index), Some("@index")) => {
                let plain = Definition {
                    container: None,
                    ..definition.clone()
                };
                for (_, indexed) in sorted(by_index) {
                    self.values(subject, predicate, indexed, &plain, context, graph)?;
                }
            }
            (_, Some("@list")) => {
                let list = self.list(std::slice::from_ref(value), definition, context, graph)?;
                self.emit(subject, predicate, &list, definition, graph);
            }
            (Value::Object(object), _) if keyword(object, context, "@set").is_some() => {
                if let Some(set) = keyword(object, context, "@set") {
                    self.values(subject, predicate, set, definition, context, graph)?;
                }
            }
            _ => {
                if let Some(object) = self.object(value, definition, context, graph)? {
                    self.emit(subject, predicate, &object, definition, graph);
                }
            }
        }
        Ok(())
    }

    fn list(
        &mut self,
        members: &[Value],
        definition: &Definition,
        context: &Context,
        graph: Option<&Node>,
    ) -> Result<Node, ImportError> {
        let mut nodes = Vec::with_capacity(members.len());
        for member in members {
            match member {
                Value::Null => {}
                Value::Array(inner) => nodes.push(self.list(inner, definition, context, graph)?),
                _ => nodes.extend(self.object(member, definition, context, graph)?),
            }
        }
        Ok(turtle::list(self.sink, &nodes, graph))
    }

    /// A literal of a native JSON value, with the type the term asks for.
    fn typed(lexical: String, natural: &str, coercion: Option<&str>) -> Node {
        match coercion {
            Some(datatype) if !is_keyword(datatype) => Node::typed(lexical, datatype),
            _ => Node::typed(lexical, format!("{XSD}{natural}")),
        }
    }

    /// One value as a node; `None` for `null`.
    fn object(
        &mut self,
        value: &Value,
        definition: &Definition,
        context: &Context,
        graph: Option<&Node>,
    ) -> Result<Option<Node>, ImportError> {
        let coercion = definition.coercion.as_deref();
        Ok(Some(match value {
            Value::Null => return Ok(None),
            Value::String(text) => match coercion {
                Some("@id") => self.reference(context, text, false),
                Some("@vocab") => self.reference(context, text, true),
                Some("@json") => Node::typed(value.to_string(), format!("{RDF}JSON")),
                Some(datatype) if !is_keyword(datatype) => Node::typed(text.clone(), datatype),
                _ => {
                    let language = match &definition.language {
                        Language::Inherited => context.language.as_ref(),
                        Language::Plain => None,
                        Language::Tag(language) => Some(language),
                    };
                    language.map_or_else(
                        || Node::string(text.clone()),
                        |language| Node::tagged(text.clone(), language.clone()),
                    )
                }
            },
            Value::Bool(truth) => Self::typed(truth.to_string(), "boolean", coercion),
            Value::Number(n) => {
                let (lexical, natural) = number(n);
                Self::typed(lexical, natural, coercion)
            }
            Value::Array(members) => self.list(members, definition, context, graph)?,
            Value::Object(object) => {
                if let Some(inner) = keyword(object, context, "@value") {
                    let datatype = match keyword(object, context, "@type") {
                        None | Some(Value::Null) => None,
                        Some(Value::String(kind)) if kind == "@json" => Some(format!("{RDF}JSON")),
                        Some(Value::String(kind)) => Some(
                            Self::expand(context, kind, true, true).unwrap_or_else(|| kind.clone()),
                        ),
                        Some(_) => return fail("`@type` of a value is a string"),
                    };
                    let language = match keyword(object, context, "@language") {
                        None | Some(Value::Null) => None,
                        Some(Value::String(language)) => Some(language.clone()),
                        Some(_) => return fail("`@language` of a value is a string"),
                    };
                    let json = datatype.as_deref() == Some(&format!("{RDF}JSON"));
                    match inner {
                        _ if json => Node::typed(inner.to_string(), format!("{RDF}JSON")),
                        Value::Null => return Ok(None),
                        Value::String(text) => match (datatype, language) {
                            (Some(datatype), _) => Node::typed(text.clone(), datatype),
                            (None, Some(language)) => Node::tagged(text.clone(), language),
                            (None, None) => Node::string(text.clone()),
                        },
                        Value::Bool(truth) => {
                            Self::typed(truth.to_string(), "boolean", datatype.as_deref())
                        }
                        Value::Number(n) => {
                            let (lexical, natural) = number(n);
                            Self::typed(lexical, natural, datatype.as_deref())
                        }
                        _ => return fail("`@value` is a string, a number, a boolean or null"),
                    }
                } else if let Some(members) = keyword(object, context, "@list") {
                    self.list(items(members), definition, context, graph)?
                } else {
                    self.node(object, context, graph)?
                }
            }
        }))
    }
}

/// Read a JSON-LD document into `sink`.
pub fn read(text: &str, options: &Options, sink: &mut Sink) -> Result<(), ImportError> {
    let mut value: Value = serde_json::from_str(text)
        .map_err(|e| ImportError::at(e.line(), format!("not JSON: {e}")))?;
    // RDF JSON literals need stable lexical forms across serde_json map backends.
    value.sort_all_objects();
    let mut reader = Reader {
        sink,
        base: options.base.clone(),
    };
    let context = Context {
        base: options.base.clone(),
        ..Context::default()
    };
    match &value {
        Value::Array(nodes) => {
            for node in nodes {
                reader.top(node, &context)?;
            }
        }
        other => reader.top(other, &context)?,
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/internal/import/jsonld/tests.rs"]
mod tests;
