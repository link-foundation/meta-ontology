//! Load `.lino` files from disk into an [`Ontology`].
//!
//! The loader walks a directory recursively, parses every `*.lino` file
//! with `links-notation`, and folds each top-level link into the
//! ontology. Cycles are allowed and never rejected.
//!
//! Two spellings are read, and a file may mix them:
//!
//! - **statements**, the spelling the kernel networks use and the one
//!   `data/` is written in. A name has one *definition*, the link it does
//!   not exist without, and any number of *descriptions*, the lines
//!   indented under it:
//!
//!   ```text
//!   thing: concept thing
//!     label Thing
//!     definition thing is something or someone
//!     mapping schema.Thing
//!   ru: lexicon ru
//!     label Russian
//!   ru.i: я i
//!   github: allowlist proper noun GitHub
//!   ```
//!
//!   A file that is not the one defining a name describes it under the
//!   bare name, which asserts nothing by itself:
//!
//!   ```text
//!   thing
//!     owner link_foundation
//!     defines concept
//!   ```
//!
//!   The field `definition` holds a definition *in words*, for a reader;
//!   `structural_definition` preserves ordered links for catalog validation;
//!   the definition the kernel checks is the link `thing: concept thing`.
//!   These are read by the kernel's own reader ([`crate::kernel::notation`]),
//!   so the dictionary is also a network the kernel can be asked about;
//! - **records**, the parenthesised spelling the dictionary was first
//!   written in (`(thing (label Thing) …)`, `(mapping thing ~ owl_Thing)`,
//!   `(exponent i ru ya)`), kept so that data written for earlier versions
//!   still loads.
//!
//! What is read about a name does not depend on the order of the files: a
//! statement about a concept may come before the file that declares it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use links_notation::{parse_lino_to_links, LiNo};
use thiserror::Error;
use walkdir::WalkDir;

use crate::catalog::{ConceptId, LifecycleState, Provenance, Relationship, ReviewState};
use crate::definitions::{structural_description, structural_field, StructuralDefinition};
use crate::kernel::notation::{parse_document, statements_of};
use crate::kernel::{Duplet, Foundation, Term};
use crate::ontology::{Concept, Definition, Mapping, Ontology};

/// Errors returned by [`load_from_dir`] and friends.
#[derive(Debug, Error)]
pub enum LoadError {
    #[error("io error reading {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("walk error: {0}")]
    Walk(#[from] walkdir::Error),
    #[error("parse error in {path}: {message}")]
    Parse { path: PathBuf, message: String },
}

/// Load the default catalog. Source checkouts use their `data/` folder.
/// A distributed binary can fall back to the catalog embedded at build time.
pub fn load_default() -> Result<Ontology, LoadError> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    match std::fs::metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => load_embedded(),
        _ => load_from_dir(path),
    }
}

/// Load every `*.lino` file under `dir` (recursively) into one ontology.
pub fn load_from_dir<P: AsRef<Path>>(dir: P) -> Result<Ontology, LoadError> {
    let mut paths = Vec::new();
    for entry in WalkDir::new(dir.as_ref()) {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("lino") {
            continue;
        }
        paths.push(path.to_path_buf());
    }
    paths.sort();
    load_sources(paths.iter().map(|path| read_source(path)))
}

fn load_embedded() -> Result<Ontology, LoadError> {
    static DATA: include_dir::Dir<'static> = include_dir::include_dir!("$CARGO_MANIFEST_DIR/data");

    fn lino_files<'a>(dir: &'a include_dir::Dir<'a>, files: &mut Vec<&'a include_dir::File<'a>>) {
        files.extend(
            dir.files()
                .filter(|file| file.path().extension().is_some_and(|ext| ext == "lino")),
        );
        for child in dir.dirs() {
            lino_files(child, files);
        }
    }

    let mut files = Vec::new();
    lino_files(&DATA, &mut files);
    files.sort_unstable_by_key(|file| file.path());
    load_sources(files.into_iter().map(|file| {
        // The archive uses `/` on every platform. Rebuild the path using
        // native separators, as the disk loader does for provenance.
        let mut path = PathBuf::from("data");
        path.extend(file.path().components());
        let text = file.contents_utf8().ok_or_else(|| LoadError::Parse {
            path: path.clone(),
            message: String::from("invalid UTF-8"),
        })?;
        parse_source(path, text.to_owned())
    }))
}

fn load_sources(
    sources: impl IntoIterator<Item = Result<Source, LoadError>>,
) -> Result<Ontology, LoadError> {
    let mut ontology = Ontology::default();
    absorb_sources(
        &sources.into_iter().collect::<Result<Vec<_>, _>>()?,
        &mut ontology,
    )?;
    ontology.refresh_catalog_state();
    ontology.rebuild_network();
    Ok(ontology)
}

/// Load a single `.lino` file into the ontology.
pub fn load_file(path: &Path, ontology: &mut Ontology) -> Result<(), LoadError> {
    absorb_sources(&[read_source(path)?], ontology)?;
    ontology.refresh_catalog_state();
    ontology.rebuild_network();
    Ok(())
}

/// The word a language has for a concept, as it was read.
struct Exponent {
    language: String,
    concept: String,
    form: String,
}

/// Give every concept the words that were read for it.
///
/// This happens once all files are read, so a table of exponents may be
/// read before the file that declares its concepts (`primes/exponents/`
/// sorts before `primes/nsm.lino`). A word for a name that no file declares
/// as a concept names nothing in the dictionary and is left out.
fn attach_exponents(exponents: Vec<Exponent>, ontology: &mut Ontology) {
    for exponent in exponents {
        if let Some(concept) = ontology.concepts.get_mut(&exponent.concept) {
            concept.exponents.insert(exponent.language, exponent.form);
        }
    }
}

/// A file as it was read: where it is, its text and its links.
struct Source {
    path: PathBuf,
    text: String,
    links: Vec<LiNo<String>>,
}

impl Source {
    fn parse_error(&self, message: String) -> LoadError {
        let path = self.path.clone();
        LoadError::Parse { path, message }
    }
}

fn read_source(path: &Path) -> Result<Source, LoadError> {
    let path = path.to_path_buf();
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(source) => return Err(LoadError::Io { path, source }),
    };
    parse_source(path, text)
}

fn parse_source(path: PathBuf, text: String) -> Result<Source, LoadError> {
    let mut source = Source {
        path,
        text,
        links: Vec::new(),
    };
    let text = &source.text;
    let mut links = parse_lino_to_links(text).map_err(|e| source.parse_error(format!("{e}")))?;
    if links.iter().any(is_statement) || text.lines().any(starts_a_statement) {
        // A document with statements goes through the kernel's reader, which
        // refuses what the parser would silently read as something else (a
        // definition indented with tabs).
        links = parse_document(&source.path.to_string_lossy(), text)
            .map_err(|e| source.parse_error(e.to_string()))?;
    }
    source.links = links;
    Ok(source)
}

/// Fold the files into the ontology, in the order given.
///
/// The languages are found first, in every file: what a line says depends
/// on them (`ru.i: я i` is a word of `ru` only when `ru` is a language, and
/// what describes a language is not a concept), and it must not depend on
/// whether `ru: lexicon ru` is written above that line or below it.
fn absorb_sources(sources: &[Source], ontology: &mut Ontology) -> Result<(), LoadError> {
    let foundation = Foundation::core();
    for source in sources {
        for link in source.links.iter().filter(|link| is_statement(link)) {
            let Some(name) = stated_name(link) else {
                continue;
            };
            let duplets =
                statements_of(link, &foundation).map_err(|e| source.parse_error(e.to_string()))?;
            let lexicon = [String::from("lexicon"), name.clone()];
            if duplets.iter().any(|d| term_words(&said_of(d)) == lexicon) {
                ontology.languages.insert(name);
            }
        }
    }
    let mut exponents = Vec::new();
    let mut defined = BTreeSet::new();
    for source in sources {
        absorb_file(
            source,
            &foundation,
            ontology,
            (&mut exponents, &mut defined),
        )?;
    }
    attach_exponents(exponents, ontology);
    Ok(())
}

/// What is gathered while the files are read: the words the languages have
/// for the concepts, and the names a definition declared a concept.
type Gathered<'a> = (&'a mut Vec<Exponent>, &'a mut BTreeSet<String>);

fn absorb_file(
    source: &Source,
    foundation: &Foundation,
    ontology: &mut Ontology,
    (exponents, defined): Gathered,
) -> Result<(), LoadError> {
    let text = &source.text;
    let source_uri = source.path.to_string_lossy();
    let mut search_from = 0;
    let mut statement = 1;
    for link in &source.links {
        if let Some(name) = bare_name(link) {
            // A name alone at the margin asserts nothing: what is indented
            // under it describes it.
            statement = described_line(text, name, search_from);
            continue;
        }
        if let Some(name) = stated_name(link) {
            let duplets =
                statements_of(link, foundation).map_err(|e| source.parse_error(e.to_string()))?;
            if is_statement(link) {
                statement = statement_line(text, &name, &mut search_from);
            }
            let at = (source_uri.as_ref(), statement);
            // The kernel nests multi-child links into binary terms. Read the
            // original description here to keep its exact argument positions.
            if let Some(children) = structural_description(link) {
                let definition = StructuralDefinition::parse(children, &source_uri, statement)
                    .map_err(|message| source.parse_error(message))?;
                ontology
                    .concept_mut_or_insert(&name, &source_uri, statement)
                    .structural_definitions
                    .push(definition);
                continue;
            }
            if absorb_statement(&name, &duplets, ontology, exponents, at) {
                defined.insert(name);
            }
            continue;
        }
        let link = flatten_group(link.clone());
        let at = (
            source_uri.as_ref(),
            source_line(text, &link, &mut search_from),
        );
        absorb_top_level(link, ontology, exponents, defined, at)
            .map_err(|message| source.parse_error(message))?;
    }
    Ok(())
}

/// The name a statement is about: the name a definition defines, or the
/// name a description is indented under.
///
/// The parser returns an indented line as the pair of its parent and
/// itself. The parent is a definition (`thing: concept thing`) or a name
/// that stands alone on its line (`thing`); a record in parentheses,
/// `(thing (label Thing))`, is neither and keeps its own reading.
fn stated_name(node: &LiNo<String>) -> Option<String> {
    match node {
        LiNo::Link { id: Some(name), .. } => Some(name.clone()),
        LiNo::Link { id: None, values } => match values.as_slice() {
            [LiNo::Link { id: Some(name), .. }, _] => Some(name.clone()),
            [parent, _] => bare_name(parent).map(str::to_owned),
            _ => None,
        },
        LiNo::Ref(_) => None,
    }
}

/// The name of a line that holds one name and nothing else.
fn bare_name(node: &LiNo<String>) -> Option<&str> {
    match node {
        LiNo::Link { id: None, values } => match values.as_slice() {
            [LiNo::Ref(name)] => Some(name),
            _ => None,
        },
        _ => None,
    }
}

const fn is_statement(node: &LiNo<String>) -> bool {
    matches!(node, LiNo::Link { id: Some(_), .. })
}

/// True for a line that starts at the margin and does not open a record:
/// the first line of a statement, however the rest of it is indented.
fn starts_a_statement(line: &str) -> bool {
    !line.is_empty() && !line.starts_with(['(', ' ', '\t', '#'])
}

/// Fold what one statement says about `name` into the ontology.
///
/// `duplets` are the links of the statement as the kernel reads them: the
/// definition `(name: source target)`, or a description `(name property)`
/// that was indented under the name. Each is read as the words it is
/// written with, the first being what it says:
///
/// | line | meaning |
/// |------|---------|
/// | `name: concept name` | `name` is a concept, declared here |
/// | `label …`, `origin …`, `category …`, `allolex …`, `alias …`, `definition …`, `id …` | fields of the concept |
/// | `mapping external` (or `mapping external kind`) | a cross-ontology mapping, `~` unless a kind is given |
/// | `owner …`, `classification …`, `tag …`, `lifecycle …` | governance |
/// | `source_uri …`, `agent …`, `license …`, `review_state …` | provenance |
/// | `name: allowlist reason…` | `name` is an allowed word, not a concept |
/// | `name: lexicon name` | `name` is a language; `name.concept: form concept` is then an exponent |
/// | `schema_version n` (on `dataset`) | version of the catalog contract |
/// | `kind other`, any other word | a relationship from `name` to `other` |
///
/// The first line of each kind is the definition, the link the name does
/// not exist without; every other line is a description indented under it.
/// A file written before that distinction, with all of them as members of
/// one `and` block, reads the same.
///
/// The answer is whether the statement declared `name` a concept.
fn absorb_statement(
    name: &str,
    duplets: &[Duplet],
    ontology: &mut Ontology,
    exponents: &mut Vec<Exponent>,
    (source_uri, source_line): (&str, usize),
) -> bool {
    let said: Vec<Term> = duplets.iter().map(said_of).collect();
    let members: Vec<Vec<String>> = said.iter().map(term_words).collect();
    let says = |key: &str| {
        members
            .iter()
            .any(|words| words.len() == 2 && words[0] == key && words[1] == name)
    };
    if ontology.languages.contains(name) {
        // A language was found before any line was read. What describes it
        // (its label, its coverage) is for the kernel network; the
        // dictionary keeps only its words.
        return false;
    }
    if let [duplet] = duplets {
        if let Some((language, concept)) = exponent_of(name, duplet, ontology) {
            let form = term_words(&duplet.source).join(" ");
            exponents.push(Exponent {
                language,
                concept,
                form,
            });
            return false;
        }
    }

    let declares = says("concept");
    let mut fields = Vec::new();
    for (said, mut words) in said.iter().zip(members) {
        let key = words.remove(0);
        match key.as_str() {
            "allowlist" => {
                ontology.allowlist.insert(name.to_string());
            }
            "schema_version" if name == "dataset" => {
                if let Some(Ok(version)) = words.first().map(|word| word.parse()) {
                    ontology.schema_version = version;
                }
            }
            "concept" if words == [name] => {}
            _ if is_field(&key) => fields.push((key, words)),
            _ => {
                let Term::Pair(kind, to) = said else { continue };
                if let (Term::Name(kind), Term::Name(to)) = (&**kind, &**to) {
                    if kind != to {
                        ontology.relationships.push(Relationship {
                            from: relation_identity(name),
                            kind: kind.to_string(),
                            to: relation_identity(to),
                            provenance: Provenance::for_source(source_uri, source_line),
                        });
                    }
                }
            }
        }
    }
    if !declares && fields.is_empty() {
        return false;
    }
    let concept = ontology.concept_mut_or_insert(name, source_uri, source_line);
    if declares {
        concept.provenance.source_uri = source_uri.to_string();
        concept.provenance.source_line = source_line;
    }
    for (key, words) in fields {
        if !absorb_provenance_field(&mut concept.provenance, &key, &words.join(" ")) {
            absorb_field(concept, &key, words);
        }
    }
    declares
}

/// What a link says about the name it is read for: the `source target` of
/// its definition, or the property of a description `(name property)`.
fn said_of(duplet: &Duplet) -> Term {
    if duplet.is_anonymous() {
        duplet.target.clone()
    } else {
        Term::pair(duplet.source.clone(), duplet.target.clone())
    }
}

/// The language and concept of a lexicon entry, `ru.i: я i`.
///
/// It is one only when `ru` has been declared a language (`ru: lexicon ru`),
/// the same condition under which the kernel reads it as a lexicon entry.
fn exponent_of(name: &str, duplet: &Duplet, ontology: &Ontology) -> Option<(String, String)> {
    if duplet.is_anonymous() {
        return None;
    }
    let (language, concept) = name.split_once('.')?;
    let target = duplet.target.as_name()?;
    (target == concept && ontology.languages.contains(language))
        .then(|| (language.to_string(), concept.to_string()))
}

/// The words of a mentioned link, in the order they are written.
fn member_words(duplet: &Duplet) -> Vec<String> {
    let mut words = term_words(&duplet.source);
    words.extend(term_words(&duplet.target));
    words
}

fn term_words(term: &Term) -> Vec<String> {
    match term {
        Term::Name(name) => vec![name.to_string()],
        Term::Pair(source, target) => {
            let mut words = term_words(source);
            words.extend(term_words(target));
            words
        }
        Term::Link(duplet) => {
            let mut words = term_words(&duplet.id);
            words.extend(member_words(duplet));
            words
        }
    }
}

fn is_field(key: &str) -> bool {
    matches!(
        key,
        "id" | "label"
            | "origin"
            | "category"
            | "allolex"
            | "alias"
            | "definition"
            | "mapping"
            | "owner"
            | "classification"
            | "tag"
            | "lifecycle"
            | "source_uri"
            | "agent"
            | "license"
            | "review_state"
    )
}

fn absorb_top_level(
    node: LiNo<String>,
    ontology: &mut Ontology,
    exponents: &mut Vec<Exponent>,
    defined: &BTreeSet<String>,
    (source_uri, source_line): (&str, usize),
) -> Result<(), String> {
    match node {
        LiNo::Ref(_) => {
            // bare ref at top level — ignore (informational tokens like
            // `(language en)` get matched below via the Link arm)
        }
        LiNo::Link { values, .. } => {
            // Top level entries take one of these shapes:
            //   (concept_name (label …) (origin …) (definition …) …)
            //   (mapping a ~ b)
            //   (exponent <concept> <lang> <token...>)
            //   (allowlist <word> (reason …))
            //   (language <code>)
            //   (dataset (schema_version 1))
            //   (relation <from> <kind> <to>)
            //   (governance <concept> ...)
            //   (language_label <name>)
            //   (coverage full|provisional)
            let head = first_ref(&values).map(String::as_str);
            let metadata_form = values
                .get(1)
                .is_some_and(|value| matches!(value, LiNo::Ref(_)));
            let dataset_form = values.get(1).is_some_and(|value| {
                matches!(
                    value,
                    LiNo::Link { values: fields, .. }
                        if first_ref(fields).map(String::as_str) == Some("schema_version")
                )
            });
            match head {
                Some("mapping") if metadata_form => absorb_mapping(&values, ontology),
                Some("exponent") if metadata_form => {
                    absorb_exponent(&values, ontology, exponents);
                }
                Some("allowlist") if metadata_form => absorb_allowlist(&values, ontology),
                Some("language") if metadata_form => absorb_language(&values, ontology),
                Some("dataset") if dataset_form => absorb_dataset(&values, ontology),
                Some("relation") if metadata_form => {
                    absorb_relation(&values, ontology, source_uri, source_line);
                }
                Some("governance") if metadata_form => {
                    absorb_governance(&values, ontology, source_uri, source_line);
                }
                Some("language_label" | "coverage") | None => {} // metadata only for now
                Some(name) => {
                    // A record declares its concept where it stands; written
                    // for a name that has a definition, it describes it.
                    let declares = !defined.contains(name);
                    absorb_concept(values, ontology, (source_uri, source_line), declares)?;
                }
            }
        }
    }
    Ok(())
}

fn absorb_concept(
    values: Vec<LiNo<String>>,
    ontology: &mut Ontology,
    (source_uri, source_line): (&str, usize),
    declares: bool,
) -> Result<(), String> {
    let mut iter = values.into_iter();
    let Some(LiNo::Ref(name)) = iter.next() else {
        return Ok(());
    };
    let concept = ontology.concept_mut_or_insert(&name, source_uri, source_line);
    if declares {
        concept.provenance.source_uri = source_uri.to_string();
        concept.provenance.source_line = source_line;
    }
    for child in iter {
        if let Some(children) = structural_field(&child) {
            concept
                .structural_definitions
                .push(StructuralDefinition::parse(
                    children,
                    source_uri,
                    source_line,
                )?);
            continue;
        }
        if let LiNo::Link { values: kids, .. } = child {
            let key = first_ref(&kids).cloned().unwrap_or_default();
            if key == "provenance" {
                absorb_provenance(&kids, &mut concept.provenance);
                continue;
            }
            let rest: Vec<String> = kids.iter().skip(1).flat_map(flatten_words).collect();
            absorb_field(concept, &key, rest);
        }
    }
    Ok(())
}

/// Apply one field, `key words…`, to a concept. Unknown keys are ignored.
fn absorb_field(concept: &mut Concept, key: &str, rest: Vec<String>) {
    match key {
        "id" => {
            if let Some(id) = rest.first() {
                concept.id = ConceptId::new(id);
            }
        }
        "label" => concept.label = rest.join(" "),
        "origin" => {
            if let Some(o) = rest.first() {
                concept.origin.clone_from(o);
            }
        }
        "category" => {
            if let Some(c) = rest.first() {
                concept.category.clone_from(c);
            }
        }
        "allolex" => concept.allolexes.extend(rest.into_iter().take(1)),
        "alias" => concept.aliases.extend(rest.into_iter().take(1)),
        "definition" => concept.definitions.push(Definition { words: rest }),
        "mapping" => {
            // `mapping external` or `mapping external kind`
            let mut words = rest.into_iter();
            if let Some(external) = words.next() {
                let kind = words.next().unwrap_or_else(|| "~".to_string());
                push_mapping(concept, Mapping { external, kind });
            }
        }
        "owner" => concept.governance.owners.extend(rest),
        "classification" => concept.governance.classifications.extend(rest),
        "tag" => concept.governance.tags.extend(rest),
        "lifecycle" => {
            if let Some(state) = rest.first() {
                concept.governance.lifecycle = parse_lifecycle(state);
            }
        }
        _ => {}
    }
}

/// Record a mapping once: the same mapping stated in two places (a concept's
/// own definition and a mapping table) is one mapping.
fn push_mapping(concept: &mut Concept, mapping: Mapping) {
    if !concept.mappings.contains(&mapping) {
        concept.mappings.push(mapping);
    }
}

fn absorb_dataset(values: &[LiNo<String>], ontology: &mut Ontology) {
    for value in values.iter().skip(1) {
        let LiNo::Link { values: fields, .. } = value else {
            continue;
        };
        if first_ref(fields).map(String::as_str) != Some("schema_version") {
            continue;
        }
        if let Some(version) = fields.iter().skip(1).find_map(as_ref) {
            if let Ok(version) = version.parse() {
                ontology.schema_version = version;
            }
        }
    }
}

fn absorb_relation(
    values: &[LiNo<String>],
    ontology: &mut Ontology,
    source_uri: &str,
    source_line: usize,
) {
    let parts = values.iter().filter_map(as_ref).collect::<Vec<_>>();
    if parts.len() < 4 {
        return;
    }
    ontology.relationships.push(Relationship {
        from: relation_identity(parts[1]),
        kind: parts[2].to_string(),
        to: relation_identity(parts[3]),
        provenance: Provenance::for_source(source_uri, source_line),
    });
}

fn absorb_governance(
    values: &[LiNo<String>],
    ontology: &mut Ontology,
    source_uri: &str,
    source_line: usize,
) {
    let Some(name) = values.iter().skip(1).find_map(as_ref) else {
        return;
    };
    let concept = ontology.concept_mut_or_insert(name, source_uri, source_line);
    for value in values.iter().skip(2) {
        let LiNo::Link { values: fields, .. } = value else {
            continue;
        };
        let key = first_ref(fields).map(String::as_str);
        let rest = fields
            .iter()
            .skip(1)
            .flat_map(flatten_words)
            .collect::<Vec<_>>();
        match key {
            Some("owner") => concept.governance.owners.extend(rest),
            Some("classification") => {
                concept.governance.classifications.extend(rest);
            }
            Some("tag") => concept.governance.tags.extend(rest),
            Some("lifecycle") => {
                if let Some(state) = rest.first() {
                    concept.governance.lifecycle = parse_lifecycle(state);
                }
            }
            Some("provenance") => absorb_provenance(fields, &mut concept.provenance),
            _ => {}
        }
    }
}

fn absorb_provenance(values: &[LiNo<String>], provenance: &mut Provenance) {
    for value in values.iter().skip(1) {
        let LiNo::Link { values: fields, .. } = value else {
            continue;
        };
        let Some(key) = first_ref(fields) else {
            continue;
        };
        let rest = fields
            .iter()
            .skip(1)
            .flat_map(flatten_words)
            .collect::<Vec<_>>()
            .join(" ");
        absorb_provenance_field(provenance, key, &rest);
    }
}

/// Apply one provenance field; false when `key` is not one.
fn absorb_provenance_field(provenance: &mut Provenance, key: &str, rest: &str) -> bool {
    match key {
        "source_uri" => provenance.source_uri = rest.to_string(),
        "agent" => provenance.agent = rest.to_string(),
        "license" => provenance.license = rest.to_string(),
        "review_state" => {
            provenance.review_state = match rest {
                "draft" => ReviewState::Draft,
                "rejected" => ReviewState::Rejected,
                _ => ReviewState::Reviewed,
            };
        }
        _ => return false,
    }
    true
}

fn absorb_mapping(values: &[LiNo<String>], ontology: &mut Ontology) {
    // (mapping <local> <kind> <external>)
    let parts: Vec<&str> = values.iter().filter_map(as_ref).collect();
    if parts.len() < 4 {
        return;
    }
    let (local, kind, external) = (parts[1], parts[2], parts[3]);
    if let Some(c) = ontology.concepts.get_mut(local) {
        push_mapping(
            c,
            Mapping {
                external: external.to_string(),
                kind: kind.to_string(),
            },
        );
    }
}

fn absorb_exponent(
    values: &[LiNo<String>],
    ontology: &mut Ontology,
    exponents: &mut Vec<Exponent>,
) {
    // (exponent <concept> <lang> <word> ... [(coverage ...)])
    let mut parts = values.iter();
    let _ = parts.next(); // skip `exponent`
    let Some(LiNo::Ref(concept_name)) = parts.next() else {
        return;
    };
    let Some(LiNo::Ref(lang)) = parts.next() else {
        return;
    };
    let mut tokens = Vec::new();
    for v in parts {
        match v {
            LiNo::Ref(s) => tokens.push(s.clone()),
            LiNo::Link { values: inner, .. } => {
                // Skip metadata sub-links like (coverage full); use
                // grouped sub-links as the multi-word token.
                if first_ref(inner).map(String::as_str) == Some("coverage") {
                    continue;
                }
                let words: Vec<String> = inner.iter().flat_map(flatten_words).collect();
                tokens.push(words.join(" "));
            }
        }
    }
    ontology.languages.insert(lang.clone());
    exponents.push(Exponent {
        language: lang.clone(),
        concept: concept_name.clone(),
        form: tokens.join(" "),
    });
}

fn absorb_allowlist(values: &[LiNo<String>], ontology: &mut Ontology) {
    // (allowlist <word> (reason ...))
    let parts: Vec<&str> = values.iter().filter_map(as_ref).collect();
    if let Some(word) = parts.get(1) {
        ontology.allowlist.insert((*word).to_string());
    }
}

fn absorb_language(values: &[LiNo<String>], ontology: &mut Ontology) {
    // (language <code>)
    let parts: Vec<&str> = values.iter().filter_map(as_ref).collect();
    if let Some(code) = parts.get(1) {
        ontology.languages.insert((*code).to_string());
    }
}

// --- helpers ---------------------------------------------------------

/// Read a multi-line parenthesised record as one flat list.
///
/// Since `links-notation` 0.21 a parenthesised group that spans several
/// lines is a *nested document*: `(link\n  (label Link)\n  (origin lino))`
/// parses to `((link) ((link) (label Link)) ((link) (origin lino)))`, the
/// same parent/child pairs an indented block produces at the top level.
/// The seed catalog under `data/` stores each concept as such a record, so
/// the pairs are folded back into `(link (label Link) (origin lino))`; a
/// first line with several words, `(governance thing\n  (owner x))`, folds
/// into `(governance thing (owner x))`. Single-line groups are untouched,
/// and the function is the identity on the shape older parser versions
/// produced.
fn flatten_group(node: LiNo<String>) -> LiNo<String> {
    // Repeated argument links inside a definition are never record syntax.
    if structural_field(&node).is_some() {
        return node;
    }
    let LiNo::Link { id, values } = node else {
        return node;
    };
    let values: Vec<LiNo<String>> = values.into_iter().map(flatten_group).collect();
    let is_child = |value: &LiNo<String>| {
        matches!(
            value,
            LiNo::Link { id: None, values: pair } if pair.len() == 2 && pair[0] == values[0]
        )
    };
    let folds = id.is_none()
        && values.len() > 1
        && matches!(&values[0], LiNo::Link { id: None, .. })
        && values[1..].iter().all(is_child);
    if !folds {
        return LiNo::Link { id, values };
    }
    let mut rest = values.into_iter();
    let mut flat = match rest.next() {
        Some(LiNo::Link { values: head, .. }) => head,
        _ => Vec::new(),
    };
    for value in rest {
        if let LiNo::Link {
            values: mut pair, ..
        } = value
        {
            flat.extend(pair.pop());
        }
    }
    LiNo::Link {
        id: None,
        values: flat,
    }
}

fn source_line(text: &str, node: &LiNo<String>, search_from: &mut usize) -> usize {
    let Some(head) = (match node {
        LiNo::Link { values, .. } => first_ref(values),
        LiNo::Ref(_) => None,
    }) else {
        return 1;
    };
    let marker = format!("({head}");
    let offset = text[*search_from..]
        .find(&marker)
        .map_or(*search_from, |relative| *search_from + relative);
    *search_from = offset.saturating_add(marker.len());
    text[..offset].bytes().filter(|byte| *byte == b'\n').count() + 1
}

/// The line on which `name` stands alone at the margin, searching forward
/// from the last definition; the line of that definition when it does not.
fn described_line(text: &str, name: &str, search_from: usize) -> usize {
    let before = text[..search_from].bytes().filter(|b| *b == b'\n').count();
    text[search_from..]
        .lines()
        .position(|line| line == name)
        .map_or_else(|| before.max(1), |at| before + at + 1)
}

/// The line on which the definition of `name` starts, searching forward.
fn statement_line(text: &str, name: &str, search_from: &mut usize) -> usize {
    let mut offset = *search_from;
    let mut found = *search_from;
    for line in text[*search_from..].split_inclusive('\n') {
        let head = line.strip_prefix(['\'', '"']).unwrap_or(line);
        let defines = head
            .strip_prefix(name)
            .is_some_and(|rest| rest.trim_start_matches(['\'', '"']).starts_with(':'));
        if defines {
            found = offset;
            *search_from = offset + line.len();
            break;
        }
        offset += line.len();
    }
    text[..found].bytes().filter(|byte| *byte == b'\n').count() + 1
}

fn relation_identity(value: &str) -> ConceptId {
    if value.contains(':') {
        ConceptId::new(value)
    } else {
        ConceptId::from_name(value)
    }
}

fn parse_lifecycle(value: &str) -> LifecycleState {
    match value {
        "deprecated" => LifecycleState::Deprecated,
        "deleted" => LifecycleState::Deleted,
        _ => LifecycleState::Active,
    }
}

fn first_ref(values: &[LiNo<String>]) -> Option<&String> {
    values.iter().find_map(|v| match v {
        LiNo::Ref(s) => Some(s),
        LiNo::Link { .. } => None,
    })
}

const fn as_ref(v: &LiNo<String>) -> Option<&str> {
    match v {
        LiNo::Ref(s) => Some(s.as_str()),
        LiNo::Link { .. } => None,
    }
}

fn flatten_words(v: &LiNo<String>) -> Vec<String> {
    match v {
        LiNo::Ref(s) => vec![s.clone()],
        LiNo::Link { values, .. } => values.iter().flat_map(flatten_words).collect(),
    }
}

#[cfg(test)]
#[path = "../tests/internal/loader_tests.rs"]
mod tests;
