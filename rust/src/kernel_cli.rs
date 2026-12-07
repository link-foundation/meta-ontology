//! `meta-ontology kernel ...` subcommands.
//!
//! Every subcommand is a thin layer over the kernel's JSON API as a host
//! that also reads foreign formats serves it
//! ([`meta_ontology::import::api::run_value`]): the CLI reads `.lino` files
//! (and Turtle, RDF/XML, KIF, ... files, which are imported first) into a
//! request, runs it, and prints either the raw JSON (`--json`) or a human
//! rendering of the same response. Because the WASM build and the JS runner
//! go through the same entry point, whatever the CLI prints can be checked
//! against the other runtimes verbatim.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{json, Value};

use meta_ontology::import::api::run_value;
use meta_ontology::import::{framenet, spill, Format};
use meta_ontology::kernel::api::conflict_json;
use meta_ontology::kernel::notation::lint;

mod args;

pub use args::KernelCmd;
use args::{BoundsArgs, FoundationArgs, NamingArgs, NetworkArgs};

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(1)
}

/// Extensions that are an ontology format and nothing else: files with
/// them are read out of a directory beside its `.lino` files. (`.json`,
/// `.csv`, `.tsv` and `.txt` are read when they are named, and so is `.xml`, except
/// that the `FrameNet` documents of a directory are read: that database is
/// published as one `.xml` file per frame.)
const ONTOLOGY_EXTENSIONS: [&str; 7] = ["nt", "nq", "ttl", "rdf", "owl", "jsonld", "kif"];

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

/// The files of `path` a network is read from: the file itself, or the
/// `.lino` and foreign ontology files of the directory.
fn network_files(path: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<_, _>>()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        entries.sort();
        for entry in entries {
            let known = entry.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                e == "lino" || ONTOLOGY_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str())
            });
            if entry.is_dir() || known || has_extension(&entry, "xml") {
                network_files(&entry, out)?;
            }
        }
    } else {
        out.push(path.to_path_buf());
    }
    Ok(())
}

fn lino_files(path: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<_, _>>()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        entries.sort();
        for entry in entries {
            if entry.is_dir() || entry.extension().is_some_and(|e| e == "lino") {
                lino_files(&entry, out)?;
            }
        }
    } else {
        out.push(path.to_path_buf());
    }
    Ok(())
}

/// One file of a network spec: where it is and the context it is read in.
struct SpecFile {
    file: PathBuf,
    context: String,
    /// The namespace the files of a named directory share.
    namespace: Option<String>,
    /// Whether it was found in a directory (where XML that is not
    /// `FrameNet` is skipped).
    in_dir: bool,
}

/// The files of `spec` (file, directory or `name=path`) and their contexts.
fn spec_files(spec: &str) -> Result<Vec<SpecFile>, String> {
    let (name, path) = match spec.split_once('=') {
        Some((n, p)) if !Path::new(spec).exists() => (Some(n), PathBuf::from(p)),
        _ => (None, PathBuf::from(spec)),
    };
    let mut files = Vec::new();
    network_files(&path, &mut files)?;
    if files.is_empty() {
        return Err(format!("{}: no .lino files", path.display()));
    }
    let in_dir = path.is_dir();
    Ok(files
        .into_iter()
        .map(|file| {
            let context = match name {
                Some(n) if !in_dir => n.to_owned(),
                _ if in_dir => {
                    let rel = file.strip_prefix(&path).unwrap_or(&file).with_extension("");
                    let parts: Vec<String> = rel
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned())
                        .collect();
                    name.map_or_else(|| parts.join("."), |n| format!("{n}.{}", parts.join(".")))
                }
                _ => file
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            };
            SpecFile {
                file,
                context,
                namespace: name.filter(|_| in_dir).map(str::to_owned),
                in_dir,
            }
        })
        .collect())
}

/// Read one file of a spec into a `{name, text}` entry. The entry of a
/// foreign file also carries its `file` name, which is what asks for it to
/// be imported. `None` for XML in a directory that is not `FrameNet`.
fn spec_entry(spec: SpecFile) -> Result<Option<Value>, String> {
    let file = &spec.file;
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    if spec.in_dir && has_extension(file, "xml") && !framenet::looks_like(&text) {
        return Ok(None);
    }
    let file_name = file.file_name().map(|n| n.to_string_lossy().into_owned());
    let foreign = file_name.filter(|n| Format::detect(n, &text).is_some());
    // The text is moved, not copied: an ontology can be large.
    let mut entry = json!({ "name": spec.context });
    entry["text"] = Value::String(text);
    if let Some(file_name) = foreign {
        entry["file"] = Value::String(file_name);
        // The files of a named directory share one vocabulary.
        if let Some(n) = spec.namespace {
            entry["namespace"] = Value::String(n);
        }
    }
    Ok(Some(entry))
}

/// Load `spec` (file, directory or `name=path`) into `{name, text}` entries.
fn load_spec(spec: &str, out: &mut Vec<Value>) -> Result<(), String> {
    for file in spec_files(spec)? {
        out.extend(spec_entry(file)?);
    }
    Ok(())
}

fn load_specs(specs: &[String]) -> Result<Value, String> {
    let mut out = Vec::new();
    for spec in specs {
        load_spec(spec, &mut out)?;
    }
    Ok(Value::Array(out))
}

fn with_bounds(req: &mut Value, bounds: BoundsArgs) {
    let map = req.as_object_mut().expect("request is an object");
    for (key, value) in [
        ("max_facts", bounds.facts),
        ("max_rounds", bounds.rounds),
        ("max_depth", bounds.depth),
    ] {
        if let Some(v) = value {
            map.insert(key.into(), json!(v));
        }
    }
}

/// Add the `foundation` / `foundations` fields a command was given.
fn with_foundation(req: &mut Value, foundation: &FoundationArgs) -> Result<(), String> {
    if let Some(name) = &foundation.foundation {
        req["foundation"] = Value::String(name.clone());
    }
    if !foundation.foundations.is_empty() {
        req["foundations"] = load_specs(&foundation.foundations)?;
    }
    Ok(())
}

/// Add the `prefixes`, `prefix_table` and `declared_prefixes` fields a
/// command was given.
fn with_naming(req: &mut Value, naming: &NamingArgs) -> Result<(), String> {
    let mut prefixes = serde_json::Map::new();
    for pair in &naming.prefixes {
        let Some((prefix, namespace)) = pair.split_once('=') else {
            return Err(format!("`--prefix {pair}` is not `prefix=IRI`"));
        };
        prefixes.insert(prefix.to_owned(), Value::String(namespace.to_owned()));
    }
    if !prefixes.is_empty() {
        req["prefixes"] = Value::Object(prefixes);
    }
    if !naming.prefix_tables.is_empty() {
        let mut table = String::new();
        for path in &naming.prefix_tables {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("--prefix-table {}: {e}", path.display()))?;
            table.push_str(&text);
            table.push('\n');
        }
        req["prefix_table"] = Value::String(table);
    }
    if naming.declared_prefixes {
        req["declared_prefixes"] = Value::Bool(true);
    }
    Ok(())
}

fn request(command: &str, net: &NetworkArgs) -> Result<Value, String> {
    if net.networks.is_empty() {
        return Err("at least one --network is required".into());
    }
    let mut req = json!({ "command": command, "network": load_specs(&net.networks)? });
    with_foundation(&mut req, &net.foundation)?;
    with_naming(&mut req, &net.naming)?;
    Ok(req)
}

fn lines(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// Say on stderr what an import read and what it left out.
fn report_import(import: &Value, name: &str) {
    eprintln!(
        "imported {name} ({}): {} links from {} statements",
        text(&import["format"]),
        import["links"],
        import["statements"]
    );
    for note in lines(&import["notes"]) {
        eprintln!("  {note}");
    }
    let declared = import["declared"].as_object();
    if let Some(declared) = declared.filter(|d| !d.is_empty()) {
        let pairs: Vec<String> = declared
            .iter()
            .map(|(prefix, namespace)| format!("{prefix}={}", text(namespace)))
            .collect();
        eprintln!(
            "  names in {} declared namespaces keep their full IRI; to shorten them: --prefix {} (or --declared-prefixes)",
            pairs.len(),
            pairs.join(" --prefix ")
        );
    }
}

/// Print `response` as JSON or as a human rendering; the exit code follows
/// `ok` (and the verdict/outcome where the command has one).
fn finish(response: &Value, as_json: bool, render: impl Fn(&Value)) -> ExitCode {
    if as_json {
        println!("{response}");
    } else if response["ok"] == true {
        for import in response["imports"].as_array().into_iter().flatten() {
            report_import(import, &text(&import["name"]));
        }
        render(response);
    } else {
        return fail(&text(&response["error"]));
    }
    if response["ok"] == true {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn run_api() -> ExitCode {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => return fail(&format!("reading stdin: {e}")),
        };
        if line.trim().is_empty() {
            continue;
        }
        let response = meta_ontology::surface::run_json(&line);
        if writeln!(stdout, "{response}").is_err() {
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

fn run_lint(paths: &[String], as_json: bool) -> ExitCode {
    let mut files = Vec::new();
    for path in paths {
        if let Err(e) = lino_files(Path::new(path), &mut files) {
            return fail(&e);
        }
    }
    if files.is_empty() {
        return fail("no .lino files given");
    }
    // The `lint` the API command runs, one file in memory at a time: a merge
    // of ten million lines does not fit three times over.
    let mut found = Vec::new();
    for file in &files {
        let name = file.display().to_string();
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => return fail(&format!("{name}: {e}")),
        };
        match lint(&name, &text) {
            Ok(redefinitions) => found.extend(redefinitions.into_iter().map(
                |r| json!({ "context": name, "parent": r.parent, "id": r.id, "count": r.count }),
            )),
            Err(e) => {
                return finish(
                    &json!({ "ok": false, "error": e.to_string() }),
                    as_json,
                    |_| {},
                )
            }
        }
    }
    let response = json!({ "ok": true, "clean": found.is_empty(), "redefinitions": found });
    let code = finish(&response, as_json, |r| {
        for found in r["redefinitions"].as_array().into_iter().flatten() {
            let parent = text(&found["parent"]);
            let place = if parent.is_empty() {
                String::new()
            } else {
                format!(" inside {parent}")
            };
            println!(
                "{}: `{}` is defined {} times{place}; define it once and indent what describes it under that line",
                text(&found["context"]),
                text(&found["id"]),
                found["count"]
            );
        }
        eprintln!(
            "{} files, {} names defined twice",
            files.len(),
            r["redefinitions"].as_array().map_or(0, Vec::len)
        );
    });
    if code == ExitCode::SUCCESS && response["clean"] != true && !as_json {
        return ExitCode::from(2);
    }
    code
}

/// What `kernel import` was asked on the command line.
struct ImportArgs {
    file: String,
    format: Option<String>,
    context: Option<String>,
    namespace: Option<String>,
    base: Option<String>,
    naming: NamingArgs,
    languages: Vec<String>,
    rules: bool,
    keep_case: bool,
}

fn run_import(args: ImportArgs, foundation: &FoundationArgs, as_json: bool) -> ExitCode {
    let path = Path::new(&args.file);
    let from_stdin = args.file == "-";
    if from_stdin && args.format.is_none() {
        return fail(
            "standard input has no file name to tell its format: give --format (`kernel formats` lists them)",
        );
    }
    let read = if from_stdin {
        std::io::read_to_string(std::io::stdin()).map_err(|e| format!("reading stdin: {e}"))
    } else {
        std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let document = match read {
        Ok(document) => document,
        Err(e) => return fail(&e),
    };
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned());
    let context = args
        .context
        .or_else(|| stem.filter(|_| !from_stdin))
        .unwrap_or_else(|| "import".to_owned());
    let mut req = json!({ "command": "import", "context": context });
    // The text is moved, not copied: an ontology can be large.
    req["text"] = Value::String(document);
    if let Some(format) = args.format {
        req["format"] = Value::String(format);
    } else if !from_stdin {
        req["file"] = Value::String(args.file.clone());
    }
    for (key, value) in [("namespace", args.namespace), ("base", args.base)] {
        if let Some(value) = value {
            req[key] = Value::String(value);
        }
    }
    if let Err(e) = with_naming(&mut req, &args.naming) {
        return fail(&e);
    }
    if !args.languages.is_empty() {
        req["languages"] = json!(args.languages);
    }
    if args.rules {
        req["rules"] = Value::Bool(true);
    }
    if args.keep_case {
        req["keep_case"] = Value::Bool(true);
    }
    if let Err(e) = with_foundation(&mut req, foundation) {
        return fail(&e);
    }
    finish(&run_value(&req), as_json, |r| {
        print!("{}", text(&r["lino"]));
        report_import(r, &text(&r["context"]));
        let graphs = r["documents"].as_array().map_or(0, Vec::len);
        if graphs > 1 {
            eprintln!(
                "  {graphs} contexts (named graphs) are written as one network here; give the file to `kernel merge` (or use --json) to keep them apart"
            );
        }
    })
}

fn run_export(format: String, context: Option<String>, net: &NetworkArgs) -> ExitCode {
    let mut req = match request("export", net) {
        Ok(req) => req,
        Err(e) => return fail(&e),
    };
    req["format"] = Value::String(format);
    if let Some(context) = context {
        req["context"] = Value::String(context);
    }
    finish(&run_value(&req), net.json, |r| {
        print!("{}", text(&r["text"]));
        eprintln!(
            "exported {} ({}): {} triples, {} of them links written whole",
            text(&r["context"]),
            text(&r["format"]),
            r["triples"],
            r["links"]
        );
        for note in lines(&r["notes"]) {
            eprintln!("  {note}");
        }
    })
}

fn run_foundation(
    networks: &[String],
    foundation: &FoundationArgs,
    as_lino: bool,
    as_json: bool,
) -> ExitCode {
    let mut req = json!({ "command": "foundation" });
    if !networks.is_empty() {
        req["network"] = match load_specs(networks) {
            Ok(v) => v,
            Err(e) => return fail(&e),
        };
    }
    if let Err(e) = with_foundation(&mut req, foundation) {
        return fail(&e);
    }
    finish(&run_value(&req), as_json, |r| {
        print!("{}", text(&r[if as_lino { "lino" } else { "report" }]));
    })
}

/// The policy text of `--policy`, read like a network.
fn policy_text(policy: &Path) -> Result<String, String> {
    let mut entries = Vec::new();
    load_spec(&policy.display().to_string(), &mut entries)?;
    Ok(entries.iter().map(|e| text(&e["text"])).collect())
}

fn report_conflicts(conflicts: &[Value]) {
    for c in conflicts {
        eprintln!(
            "conflict {}: {} [{}] vs {} [{}]",
            text(&c["kind"]),
            text(&c["left"]),
            text(&c["left_context"]),
            text(&c["right"]),
            text(&c["right_context"])
        );
    }
}

/// `kernel merge --spill DIR`: the merge of [`spill::merge_on_disk`],
/// reading one input file at a time and writing to stdout.
fn run_merge_on_disk(
    inputs: &[String],
    policy: Option<&Path>,
    (foundation, naming): (&FoundationArgs, &NamingArgs),
    dir: &Path,
    buckets: usize,
) -> ExitCode {
    let mut req = json!({});
    let settings = with_foundation(&mut req, foundation)
        .and_then(|()| with_naming(&mut req, naming))
        .and_then(|()| {
            if let Some(path) = policy {
                req["policy"] = Value::String(policy_text(path)?);
            }
            Ok(())
        });
    if let Err(e) = settings {
        return fail(&e);
    }
    let mut files = Vec::new();
    for spec in inputs {
        match spec_files(spec) {
            Ok(found) => files.extend(found),
            Err(e) => return fail(&e),
        }
    }
    let entries = files
        .into_iter()
        .filter_map(|file| spec_entry(file).transpose());
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    let req = req.as_object().cloned().unwrap_or_default();
    let summary = match spill::merge_on_disk(&req, entries, dir, buckets, &mut stdout) {
        Ok(summary) => summary,
        Err(e) => return fail(&e),
    };
    if let Err(e) = stdout.flush() {
        return fail(&format!("writing the merge: {e}"));
    }
    for import in &summary.imports {
        report_import(import, &text(&import["name"]));
    }
    eprintln!(
        "merged {} facts, {} conflicts, {} isolated ({} documents, {buckets} buckets)",
        summary.facts,
        summary.conflicts.len(),
        summary.isolated,
        summary.documents
    );
    let conflicts: Vec<Value> = summary.conflicts.iter().map(conflict_json).collect();
    report_conflicts(&conflicts);
    ExitCode::SUCCESS
}

fn run_merge(
    inputs: &[String],
    policy: Option<&Path>,
    (foundation, naming): (&FoundationArgs, &NamingArgs),
    as_json: bool,
) -> ExitCode {
    let inputs = match load_specs(inputs) {
        Ok(v) => v,
        Err(e) => return fail(&e),
    };
    let mut req = json!({ "command": "merge", "inputs": inputs });
    if let Err(e) =
        with_foundation(&mut req, foundation).and_then(|()| with_naming(&mut req, naming))
    {
        return fail(&e);
    }
    if let Some(path) = policy {
        match policy_text(path) {
            Ok(text) => req["policy"] = Value::String(text),
            Err(e) => return fail(&e),
        }
    }
    finish(&run_value(&req), as_json, |r| {
        print!("{}", text(&r["lino"]));
        let conflicts = r["conflicts"].as_array().map_or(0, Vec::len);
        let isolated = r["isolated"].as_array().map_or(0, Vec::len);
        eprintln!(
            "merged {} facts, {conflicts} conflicts, {isolated} isolated",
            r["facts"]
        );
        report_conflicts(r["conflicts"].as_array().map_or(&[], Vec::as_slice));
    })
}

fn run_conformance(suites: &[String], net: &NetworkArgs) -> ExitCode {
    let base = if net.networks.is_empty() {
        Value::Array(Vec::new())
    } else {
        match load_specs(&net.networks) {
            Ok(v) => v,
            Err(e) => return fail(&e),
        }
    };
    let mut files = Vec::new();
    for suite in suites {
        if let Err(e) = lino_files(Path::new(suite), &mut files) {
            return fail(&e);
        }
    }
    if files.is_empty() {
        return fail("no suite files given");
    }
    let mut all_ok = true;
    let mut responses = Vec::new();
    for file in files {
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) => return fail(&format!("{}: {e}", file.display())),
        };
        let name = file.display().to_string();
        let mut req =
            json!({ "command": "conformance", "name": name, "suite": text, "base": base });
        if let Err(e) = with_foundation(&mut req, &net.foundation)
            .and_then(|()| with_naming(&mut req, &net.naming))
        {
            return fail(&e);
        }
        let response = run_value(&req);
        let ok = response["ok"] == true;
        all_ok &= ok && response["all_passed"] == true;
        if net.json {
            responses.push(json!({ "suite": name, "response": response }));
        } else if ok {
            print!("{}", self::text(&response["summary"]));
        } else {
            eprintln!("{name}: {}", self::text(&response["error"]));
        }
    }
    if net.json {
        println!("{}", Value::Array(responses));
    }
    if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// Run a kernel subcommand. Kernel commands never touch the ontology data
/// directory: everything they need is in the networks they are given.
pub fn run(cmd: KernelCmd) -> ExitCode {
    match cmd {
        KernelCmd::Version => finish(&run_value(&json!({ "command": "version" })), false, |r| {
            println!(
                "kernel {} api {} host {}",
                text(&r["kernel"]),
                text(&r["api"]),
                text(&r["host"])
            );
        }),
        KernelCmd::Api => run_api(),
        KernelCmd::Parse {
            file,
            context,
            keep_case,
            net,
        } => {
            let mut req = match request("parse", &net) {
                Ok(req) => req,
                Err(error) => return fail(&error),
            };
            let source = if file == "-" {
                std::io::read_to_string(std::io::stdin())
            } else {
                std::fs::read_to_string(&file)
            };
            match source {
                Ok(source) => req["text"] = json!(source),
                Err(error) => return fail(&format!("{file}: {error}")),
            }
            if let Some(context) = context {
                req["context"] = json!(context);
            }
            req["keep_case"] = json!(keep_case);
            let response = run_value(&req);
            finish(&response, net.json, |r| {
                println!("{}", text(&r["verdict"]));
                if let Some(lines) = r["lines"].as_array() {
                    for line in lines {
                        println!("{} {}", text(&line["segment"]), text(&line["verdict"]));
                        if let Some(readings) = line["readings"].as_array() {
                            for reading in readings {
                                println!("  {}", text(&reading["tree"]));
                            }
                        }
                    }
                }
            })
        }
        KernelCmd::Emit { tree, json } => {
            let response = run_value(&json!({ "command": "emit", "tree": tree }));
            finish(&response, json, |r| println!("{}", text(&r["text"])))
        }
        KernelCmd::Import {
            file,
            format,
            context,
            namespace,
            base,
            naming,
            languages,
            rules,
            keep_case,
            json,
            foundation,
        } => run_import(
            ImportArgs {
                file,
                format,
                context,
                namespace,
                base,
                naming,
                languages,
                rules,
                keep_case,
            },
            &foundation,
            json,
        ),
        KernelCmd::Formats => finish(&run_value(&json!({ "command": "formats" })), false, |r| {
            for format in lines(&r["formats"]) {
                println!("{format}");
            }
            eprintln!("export writes: {}", lines(&r["exports"]).join(", "));
        }),
        KernelCmd::Export {
            format,
            context,
            net,
        } => run_export(format, context, &net),
        KernelCmd::Merge {
            inputs,
            policy,
            // `--json` conflicts with `--spill`: clap refuses the two.
            json: _,
            spill: Some(dir),
            buckets,
            foundation,
            naming,
        } => run_merge_on_disk(
            &inputs,
            policy.as_deref(),
            (&foundation, &naming),
            &dir,
            buckets.unwrap_or(spill::DEFAULT_BUCKETS),
        ),
        KernelCmd::Merge {
            inputs,
            policy,
            json,
            foundation,
            naming,
            ..
        } => run_merge(&inputs, policy.as_deref(), (&foundation, &naming), json),
        KernelCmd::Lint { paths, json } => run_lint(&paths, json),
        KernelCmd::Foundation {
            networks,
            lino,
            json,
            foundation,
        } => run_foundation(&networks, &foundation, lino, json),
        KernelCmd::Conformance { suites, net } => run_conformance(&suites, &net),
        KernelCmd::Prove { goal, net, bounds } => {
            let mut req = match request("prove", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            req["goal"] = Value::String(goal);
            with_bounds(&mut req, bounds);
            let response = run_value(&req);
            let code = finish(&response, net.json, |r| {
                println!("{} ({})", text(&r["verdict"]), text(&r["reason"]));
                for line in lines(&r["trace"]) {
                    println!("  {line}");
                }
            });
            if code == ExitCode::SUCCESS && response["verdict"] != "proven" && !net.json {
                return ExitCode::from(2);
            }
            code
        }
        KernelCmd::Entails {
            statement,
            marked,
            stated,
            listed,
            net,
            bounds,
        } => {
            let mut req = match request("entails", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            if let Some(statement) = statement {
                req["statement"] = Value::String(statement);
            }
            if let Some(marked) = marked {
                req["marked"] = Value::String(marked);
            }
            if stated {
                req["stated"] = Value::Bool(true);
            }
            if let Some(listed) = listed {
                req["listed"] = json!(listed);
            }
            with_bounds(&mut req, bounds);
            let response = run_value(&req);
            let code = finish(&response, net.json, |r| {
                let Some(statements) = r["statements"].as_array() else {
                    println!("{} ({})", text(&r["verdict"]), text(&r["reason"]));
                    for line in lines(&r["trace"]) {
                        println!("  {line}");
                    }
                    return;
                };
                println!(
                    "{} ({} of {} proven)",
                    text(&r["verdict"]),
                    r["proven"],
                    r["total"]
                );
                for s in statements {
                    println!(
                        "{}: {} ({})",
                        text(&s["name"]),
                        text(&s["verdict"]),
                        text(&s["reason"])
                    );
                    println!("  {}", text(&s["statement"]));
                    for line in lines(&s["trace"]) {
                        println!("  {line}");
                    }
                }
            });
            if code == ExitCode::SUCCESS && response["verdict"] != "proven" && !net.json {
                return ExitCode::from(2);
            }
            code
        }
        KernelCmd::Value {
            goal,
            contexts,
            net,
            bounds,
        } => {
            let mut req = match request("value", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            req["goal"] = Value::String(goal);
            if !contexts.is_empty() {
                req["contexts"] = json!(contexts);
            }
            with_bounds(&mut req, bounds);
            finish(&run_value(&req), net.json, |r| {
                println!(
                    "{} (for {}, against {}, derived {}, stop {})",
                    text(&r["value"]),
                    r["for"],
                    r["against"],
                    r["derived"],
                    text(&r["stop"])
                );
            })
        }
        KernelCmd::Equivalent { a, b, mode, net } => {
            let mut req = match request("equivalent", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            req["a"] = Value::String(a);
            req["b"] = Value::String(b);
            req["mode"] = Value::String(mode);
            let response = run_value(&req);
            let code = finish(&response, net.json, |r| {
                println!("{} ({})", text(&r["verdict"]), text(&r["reason"]));
                for line in lines(&r["trace"]) {
                    println!("  {line}");
                }
            });
            if code == ExitCode::SUCCESS && response["verdict"] != "proven" && !net.json {
                return ExitCode::from(2);
            }
            code
        }
        KernelCmd::Hash {
            mode,
            canonical,
            net,
        } => {
            let mut req = match request("hash", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            req["mode"] = Value::String(mode);
            finish(&run_value(&req), net.json, |r| {
                println!("{}", text(&r["hash"]));
                if canonical {
                    print!("{}", text(&r["canonical"]));
                }
            })
        }
        KernelCmd::Normalize { net } => {
            let req = match request("normalize", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            finish(&run_value(&req), net.json, |r| {
                print!("{}", text(&r["sorted"]));
            })
        }
        KernelCmd::Derive { net, bounds } => {
            let mut req = match request("derive", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            with_bounds(&mut req, bounds);
            finish(&run_value(&req), net.json, |r| {
                print!("{}", text(&r["lino"]));
                eprintln!(
                    "derived {} facts in {} rounds, stop {}",
                    r["derived"],
                    r["rounds"],
                    text(&r["stop"])
                );
            })
        }
        KernelCmd::Render {
            base,
            lexicons,
            net,
        } => {
            let mut req = match request("render", &net) {
                Ok(r) => r,
                Err(e) => return fail(&e),
            };
            req["base"] = Value::String(base);
            if !lexicons.is_empty() {
                req["lexicon"] = match load_specs(&lexicons) {
                    Ok(v) => v,
                    Err(e) => return fail(&e),
                };
            }
            let response = run_value(&req);
            let code = finish(&response, net.json, |r| {
                print!("{}", text(&r["lino"]));
                eprintln!(
                    "lossless {}, complete {}, renamed {}, missing {}, ambiguous {}",
                    r["lossless"],
                    r["complete"],
                    r["renamed"],
                    r["missing"].as_array().map_or(0, Vec::len),
                    r["ambiguous"].as_array().map_or(0, Vec::len)
                );
                for (label, key) in [("missing", "missing"), ("ambiguous", "ambiguous")] {
                    if let Some(items) = r[key].as_array().filter(|items| !items.is_empty()) {
                        let names: Vec<String> = items.iter().map(text).collect();
                        eprintln!("{label}: {}", names.join(" "));
                    }
                }
            });
            let partial = response["lossless"] == false || response["complete"] == false;
            if code == ExitCode::SUCCESS && partial && !net.json {
                return ExitCode::from(2);
            }
            code
        }
    }
}
