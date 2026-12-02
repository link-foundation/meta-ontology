//! `meta-ontology kernel ...` subcommands.
//!
//! Every subcommand is a thin layer over the kernel's JSON API
//! ([`meta_ontology::kernel::api::run_value`]): the CLI reads `.lino` files
//! into a request, runs it, and prints either the raw JSON (`--json`) or a
//! human rendering of the same response. Because the WASM build and the JS
//! runner go through the same entry point, whatever the CLI prints can be
//! checked against the other runtimes verbatim.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Subcommand};
use serde_json::{json, Value};

use meta_ontology::kernel::api::run_value;

/// The foundation a command reads and evaluates its networks under.
///
/// A foundation is the vocabulary the kernel recognises (`rule`, `not`,
/// `and`, `or`, ...), its resource bounds and the words its verdicts are
/// reported in. The default is `core`; another one is declared as links in
/// a `.lino` file and selected by name.
#[derive(Args, Debug, Clone, Default)]
pub struct FoundationArgs {
    /// Name of the foundation to use (default `core`).
    #[arg(long, value_name = "NAME")]
    pub foundation: Option<String>,
    /// `.lino` files or directories declaring foundations.
    #[arg(long = "foundations", value_name = "PATH", num_args = 1..)]
    pub foundations: Vec<String>,
}

/// Networks are given as `.lino` files, directories, or `name=path` pairs.
///
/// A file becomes one context named after its stem, a directory becomes one
/// context per file named after the relative path with dots
/// (`theories/zfc.lino` is `theories.zfc`), and `name=path` overrides the
/// context name of a file.
#[derive(Args, Debug, Clone, Default)]
pub struct NetworkArgs {
    /// `.lino` files, directories or `name=path` pairs to load.
    #[arg(long = "network", short = 'n', value_name = "PATH", num_args = 1..)]
    pub networks: Vec<String>,
    /// Print the JSON API response instead of a human rendering.
    #[arg(long)]
    pub json: bool,
    #[command(flatten)]
    pub foundation: FoundationArgs,
}

/// Resource bounds for rule saturation (default 10000 facts, 64 rounds,
/// depth 16).
#[derive(Args, Debug, Clone, Copy, Default)]
pub struct BoundsArgs {
    /// Maximum number of derived facts.
    #[arg(long = "max-facts")]
    pub facts: Option<u64>,
    /// Maximum number of rounds.
    #[arg(long = "max-rounds")]
    pub rounds: Option<u64>,
    /// Maximum nesting depth of a derived term.
    #[arg(long = "max-depth")]
    pub depth: Option<u64>,
}

#[derive(Subcommand, Debug)]
pub enum KernelCmd {
    /// Print kernel and API version.
    Version,
    /// Merge networks deterministically with a policy, keeping provenance.
    Merge {
        /// Input networks (files, directories or `name=path`), in order.
        inputs: Vec<String>,
        /// Policy network (`exclusive: a b`, `functional: p`).
        #[arg(long, value_name = "PATH")]
        policy: Option<PathBuf>,
        /// Print the JSON API response instead of the merged `.lino`.
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        foundation: FoundationArgs,
    },
    /// Check that no name is defined twice among sibling statements.
    ///
    /// A name with several statements is written once, as an `and` block;
    /// repeating `name:` on a following line reads as a mistake. Exit code 2
    /// when a file defines a name twice.
    Lint {
        /// `.lino` files or directories to check.
        paths: Vec<String>,
        /// Print the JSON API response instead of one line per finding.
        #[arg(long)]
        json: bool,
    },
    /// Report the active foundation: every role, its word and who defined it.
    ///
    /// The report is byte-identical across the Rust and JS runtimes.
    Foundation {
        /// Networks that may declare foundations of their own.
        #[arg(long = "network", short = 'n', value_name = "PATH", num_args = 1..)]
        networks: Vec<String>,
        /// Print the foundation as a `.lino` declaration instead.
        #[arg(long)]
        lino: bool,
        /// Print the JSON API response instead of the report.
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        foundation: FoundationArgs,
    },
    /// Prove a goal from the network's axioms and rules.
    ///
    /// Exit code 2 when the verdict is not `proven` (refuted or unknown).
    Prove {
        /// Goal duplet, e.g. `a: c a` or `(in x y)`.
        goal: String,
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Prove a statement about every matching link of the network.
    ///
    /// The statement has the shape of a rule, `(premises) (conclusions)`:
    /// whenever the premises match, the conclusions hold. Variables that
    /// occur only in the conclusions are existential, so
    /// `($x: $t $x) ($t: $u $t)` reads "every type in use is defined".
    /// Exit code 2 when the verdict is not `proven`; the trace then lists
    /// the counterexamples.
    Entails {
        /// Statement, e.g. `($x: $t $x) ($t: $u $t)`.
        #[arg(required_unless_present = "marked")]
        statement: Option<String>,
        /// Check every statement stored as data under this marker word
        /// (`t: theorem t` with a shape `t: (premises) (conclusions)`).
        #[arg(long, value_name = "WORD", conflicts_with = "statement")]
        marked: Option<String>,
        /// Ask about the links as written: apply no rule.
        #[arg(long)]
        stated: bool,
        /// List up to this many instances in the trace (default 8).
        #[arg(long, value_name = "N")]
        listed: Option<u64>,
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Four-valued (Belnap) value of a goal, optionally within contexts.
    Value {
        /// Goal duplet.
        goal: String,
        /// Restrict evaluation to these contexts.
        #[arg(long = "context", short = 'c', value_name = "NAME")]
        contexts: Vec<String>,
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Coinductive equivalence proof between two terms.
    ///
    /// Exit code 2 when the verdict is not `proven`.
    Equivalent {
        /// First term.
        a: String,
        /// Second term.
        b: String,
        /// `structural` (bisimulation) or `named` (names matter).
        #[arg(long, default_value = "structural")]
        mode: String,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Content-addressed canonical hash of a network.
    Hash {
        /// `structural` or `named`.
        #[arg(long, default_value = "structural")]
        mode: String,
        /// Also print the canonical serialisation.
        #[arg(long)]
        canonical: bool,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Canonical serialisation (insertion order and sorted) of a network.
    Normalize {
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Run the network's rules to a fixed point and print the result.
    Derive {
        #[command(flatten)]
        net: NetworkArgs,
        #[command(flatten)]
        bounds: BoundsArgs,
    },
    /// Rewrite a network into another language base with a lexicon.
    ///
    /// Exit code 2 when the rewriting is not lossless or the lexicon does
    /// not cover every name (`complete false`).
    Render {
        /// Lexicon base, e.g. `ru` or `es`.
        #[arg(long)]
        base: String,
        /// Lexicon networks; defaults to the network itself.
        #[arg(long = "lexicon", short = 'l', value_name = "PATH")]
        lexicons: Vec<String>,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Run `.lino` conformance suites against a base network.
    ///
    /// Exit code 1 when any check fails.
    Conformance {
        /// Suite files or directories.
        suites: Vec<String>,
        #[command(flatten)]
        net: NetworkArgs,
    },
    /// Serve the JSON API: one request per stdin line, one response per line.
    Api,
}

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(1)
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

/// Load `spec` (file, directory or `name=path`) into `{name, text}` entries.
fn load_spec(spec: &str, out: &mut Vec<Value>) -> Result<(), String> {
    let (name, path) = match spec.split_once('=') {
        Some((n, p)) if !Path::new(spec).exists() => (Some(n), PathBuf::from(p)),
        _ => (None, PathBuf::from(spec)),
    };
    let mut files = Vec::new();
    lino_files(&path, &mut files)?;
    if files.is_empty() {
        return Err(format!("{}: no .lino files", path.display()));
    }
    for file in files {
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let context = match name {
            Some(n) if !path.is_dir() => n.to_owned(),
            _ if path.is_dir() => {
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
        out.push(json!({ "name": context, "text": text }));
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

fn request(command: &str, net: &NetworkArgs) -> Result<Value, String> {
    if net.networks.is_empty() {
        return Err("at least one --network is required".into());
    }
    let mut req = json!({ "command": command, "network": load_specs(&net.networks)? });
    with_foundation(&mut req, &net.foundation)?;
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

/// Print `response` as JSON or as a human rendering; the exit code follows
/// `ok` (and the verdict/outcome where the command has one).
fn finish(response: &Value, as_json: bool, render: impl Fn(&Value)) -> ExitCode {
    if as_json {
        println!("{response}");
    } else if response["ok"] == true {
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
        let response = meta_ontology::kernel::api::run_json(&line);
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
    let mut documents = Vec::new();
    for file in &files {
        match std::fs::read_to_string(file) {
            Ok(text) => documents.push(json!({ "name": file.display().to_string(), "text": text })),
            Err(e) => return fail(&format!("{}: {e}", file.display())),
        }
    }
    let response = run_value(&json!({ "command": "lint", "network": documents }));
    let code = finish(&response, as_json, |r| {
        for found in r["redefinitions"].as_array().into_iter().flatten() {
            let parent = text(&found["parent"]);
            let place = if parent.is_empty() {
                String::new()
            } else {
                format!(" inside {parent}")
            };
            println!(
                "{}: `{}` is defined {} times{place}; state it once, as an `and` block",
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

fn run_merge(
    inputs: &[String],
    policy: Option<&Path>,
    foundation: &FoundationArgs,
    as_json: bool,
) -> ExitCode {
    let inputs = match load_specs(inputs) {
        Ok(v) => v,
        Err(e) => return fail(&e),
    };
    let mut req = json!({ "command": "merge", "inputs": inputs });
    if let Err(e) = with_foundation(&mut req, foundation) {
        return fail(&e);
    }
    if let Some(path) = policy {
        let mut entries = Vec::new();
        if let Err(e) = load_spec(&path.display().to_string(), &mut entries) {
            return fail(&e);
        }
        let text: String = entries.iter().map(|e| text(&e["text"])).collect();
        req["policy"] = Value::String(text);
    }
    finish(&run_value(&req), as_json, |r| {
        print!("{}", text(&r["lino"]));
        let conflicts = r["conflicts"].as_array().map_or(0, Vec::len);
        let isolated = r["isolated"].as_array().map_or(0, Vec::len);
        eprintln!(
            "merged {} facts, {conflicts} conflicts, {isolated} isolated",
            r["facts"]
        );
        for c in r["conflicts"].as_array().into_iter().flatten() {
            eprintln!(
                "conflict {}: {} [{}] vs {} [{}]",
                text(&c["kind"]),
                text(&c["left"]),
                text(&c["left_context"]),
                text(&c["right"]),
                text(&c["right_context"])
            );
        }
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
        if let Err(e) = with_foundation(&mut req, &net.foundation) {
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
        KernelCmd::Merge {
            inputs,
            policy,
            json,
            foundation,
        } => run_merge(&inputs, policy.as_deref(), &foundation, json),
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
