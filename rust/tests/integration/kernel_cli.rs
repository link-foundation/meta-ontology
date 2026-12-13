//! `meta-ontology kernel ...` subcommands drive the kernel through the same
//! JSON API as the WASM build, so the CLI output is checked here against the
//! values the conformance corpus pins down.

use std::path::PathBuf;
use std::process::{Command, Output};

/// The binary Cargo built for this test run (never a stale cached copy).
fn ensure_built() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_meta-ontology"))
}

pub fn kernel(args: &[&str]) -> Output {
    Command::new(ensure_built())
        .arg("kernel")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run kernel command")
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn write_temp(name: &str, text: &str) -> PathBuf {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join(name);
    std::fs::write(&path, text).expect("write temp lino");
    // Keep the directory alive for the duration of the test binary.
    std::mem::forget(dir);
    path
}

#[test]
fn version_reports_kernel_and_api() {
    let out = kernel(&["version"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).starts_with("kernel "));
    assert!(stdout(&out).contains(" api 1 host "));
    assert!(stdout(&out).starts_with("kernel 1.0.0 "));
}

#[test]
fn hash_of_bootstrap_is_content_addressed() {
    let out = kernel(&["hash", "-n", "networks/kernel/bootstrap.lino"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let hash = stdout(&out);
    assert_eq!(hash.trim().len(), 64);
    let again = kernel(&["hash", "-n", "networks/kernel/bootstrap.lino"]);
    assert_eq!(hash, stdout(&again));
    let named = kernel(&[
        "hash",
        "--mode",
        "named",
        "-n",
        "networks/kernel/bootstrap.lino",
    ]);
    assert_ne!(hash, stdout(&named));
    let json: serde_json::Value = serde_json::from_str(&stdout(&kernel(&[
        "hash",
        "--json",
        "-n",
        "networks/kernel/bootstrap.lino",
    ])))
    .expect("json");
    assert_eq!(json["ok"], true);
    assert_eq!(json["hash"].as_str().unwrap(), hash.trim());
}

#[test]
fn prove_prints_trace_and_distinguishes_unknown() {
    let net = write_temp(
        "t.lino",
        "rdfs9: rule (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n",
    );
    let net = net.to_str().unwrap();
    let proven = kernel(&["prove", "a: c a", "-n", net]);
    assert!(proven.status.success(), "{}", stderr(&proven));
    assert!(stdout(&proven).starts_with("proven (derived)"));
    assert!(stdout(&proven).contains("by rdfs9"));
    let unknown = kernel(&["prove", "c: a c", "-n", net]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(stdout(&unknown).contains("unknown (not-derivable-within-axioms)"));
    let bounded = kernel(&["prove", "c: a c", "-n", net, "--max-facts", "0", "--json"]);
    assert!(bounded.status.success());
    let json: serde_json::Value = serde_json::from_str(&stdout(&bounded)).expect("json");
    assert_eq!(json["reason"], "resource-bound");
}

#[test]
fn value_is_context_relative() {
    let zfc = write_temp("zfc.lino", "foundation: axiom foundation\n");
    let afa = write_temp("afa.lino", "(not (foundation: axiom foundation))\n");
    let (zfc, afa) = (zfc.to_str().unwrap(), afa.to_str().unwrap());
    let both = kernel(&["value", "foundation: axiom foundation", "-n", zfc, afa]);
    assert!(both.status.success(), "{}", stderr(&both));
    assert!(stdout(&both).starts_with("both"));
    let only_zfc = kernel(&[
        "value",
        "foundation: axiom foundation",
        "-c",
        "zfc",
        "-n",
        zfc,
        afa,
    ]);
    assert!(stdout(&only_zfc).starts_with("true"));
    let only_afa = kernel(&[
        "value",
        "foundation: axiom foundation",
        "-c",
        "afa",
        "-n",
        zfc,
        afa,
    ]);
    assert!(stdout(&only_afa).starts_with("false"));
}

#[test]
fn merge_isolates_conflicts_with_provenance() {
    let policy = write_temp(
        "policy.lino",
        "exclusive\n  zfc.regularity afa.anti-foundation\n",
    );
    let out = kernel(&[
        "merge",
        "theories.zfc=networks/theories/zfc.lino",
        "theories.afa=networks/theories/afa.lino",
        "--policy",
        policy.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let merged = stdout(&out);
    // One definition per name; what describes a name is indented under it,
    // and what records a description is indented under that.
    assert!(merged.contains(
        "\ntheories.zfc.zfc.regularity: axiom theories.zfc.zfc.regularity\n  formula (forall x "
    ));
    assert!(merged.contains("))))))))\n    provenance theories.zfc\n  isolated theories.zfc\n"));
    assert!(merged.contains("\n  isolated theories.afa\n  conflict theories.zfc.zfc.regularity\n"));
    // Which context stated a definition is a record about that very link.
    assert!(merged.contains("\n((zfc.pairing: axiom zfc.pairing)) (provenance theories.zfc)\n"));
    // A policy written as a definition of its word would be read as no
    // policy at all, so it is refused.
    let defined = write_temp(
        "policy-defined.lino",
        "exclusive: zfc.regularity afa.anti-foundation\n",
    );
    let refused = kernel(&[
        "merge",
        "theories.zfc=networks/theories/zfc.lino",
        "theories.afa=networks/theories/afa.lino",
        "--policy",
        defined.to_str().unwrap(),
    ]);
    assert_eq!(refused.status.code(), Some(1));
    assert!(stderr(&refused).contains("defines the policy word `exclusive`"));
    let reread = write_temp("merged.lino", &merged);
    let lint = kernel(&["lint", reread.to_str().unwrap()]);
    assert!(lint.status.success(), "{}{}", stdout(&lint), stderr(&lint));
    assert!(stderr(&out).contains("1 conflicts, 4 isolated"));
    let json: serde_json::Value = serde_json::from_str(&stdout(&kernel(&[
        "merge",
        "theories.zfc=networks/theories/zfc.lino",
        "theories.afa=networks/theories/afa.lino",
        "--policy",
        policy.to_str().unwrap(),
        "--json",
    ])))
    .expect("json");
    assert_eq!(json["conflicts"].as_array().unwrap().len(), 1);
    assert_eq!(json["isolated"].as_array().unwrap().len(), 4);
}

#[test]
fn merge_on_disk_writes_the_links_of_the_merge_in_memory() {
    let policy = write_temp(
        "policy.lino",
        "exclusive\n  zfc.regularity afa.anti-foundation\n",
    );
    let inputs = [
        "theories.zfc=networks/theories/zfc.lino",
        "theories.afa=networks/theories/afa.lino",
        "rust/tests/fixtures/ontologies/schema.ttl",
        "rust/tests/fixtures/ontologies/sumo.kif",
        "rust/tests/fixtures/ontologies/Q42.json",
    ];
    let mut args = vec!["merge", "--policy", policy.to_str().unwrap()];
    args.extend(inputs);
    let in_memory = kernel(&args);
    assert!(in_memory.status.success(), "{}", stderr(&in_memory));
    let dir = tempfile::tempdir().expect("tempdir");
    let spill = dir.path().join("spill");
    args.extend(["--spill", spill.to_str().unwrap(), "--buckets", "3"]);
    let on_disk = kernel(&args);
    assert!(on_disk.status.success(), "{}", stderr(&on_disk));
    assert!(stderr(&on_disk).contains("1 conflicts, 4 isolated (5 documents, 3 buckets)"));
    // The same links, in another order: one hash, and one definition per name.
    let hash = |text: &str| {
        let file = write_temp("merged.lino", text);
        let out = kernel(&["hash", "-n", file.to_str().unwrap()]);
        assert!(out.status.success(), "{}", stderr(&out));
        let lint = kernel(&["lint", file.to_str().unwrap()]);
        assert!(lint.status.success(), "{}{}", stdout(&lint), stderr(&lint));
        stdout(&out)
    };
    assert_eq!(hash(&stdout(&in_memory)), hash(&stdout(&on_disk)));
    let sorted = |out: &Output| {
        let mut lines: Vec<String> = stdout(out).lines().map(str::to_owned).collect();
        lines.sort();
        lines
    };
    assert_eq!(sorted(&in_memory), sorted(&on_disk));
    assert_eq!(std::fs::read_dir(&spill).expect("spill dir").count(), 0);
    // A bad input is an error, and leaves nothing behind either.
    let bad = write_temp("bad.lino", "(\n");
    let refused = kernel(&[
        "merge",
        "rust/tests/fixtures/ontologies/schema.ttl",
        bad.to_str().unwrap(),
        "--spill",
        spill.to_str().unwrap(),
    ]);
    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(std::fs::read_dir(&spill).expect("spill dir").count(), 0);
    // The JSON response holds the merge in memory, so it is not asked for
    // with a spill directory.
    let both = kernel(&["merge", "--json", "--spill", spill.to_str().unwrap()]);
    assert_eq!(both.status.code(), Some(2));
    assert!(stderr(&both).contains("cannot be used with"));
}

#[test]
fn render_rewrites_into_another_language_base_losslessly() {
    let out = kernel(&[
        "render",
        "--base",
        "ru",
        "-l",
        "networks/lexicon/ru.lino",
        "-n",
        "networks/kernel/bootstrap.lino",
    ]);
    assert!(stdout(&out).contains("тип: тип тип"));
    // The Russian lexicon covers the whole bootstrap, including its English
    // lexicon entries and kernel operations: lossless and complete.
    assert!(stderr(&out).starts_with("lossless true, complete true"));
    assert_eq!(out.status.code(), Some(0));
    // A name without a word is reported and makes the rendering incomplete.
    let partial = write_temp("partial.lino", "type: type type\nwidget: type widget\n");
    let out = kernel(&[
        "render",
        "--base",
        "ru",
        "-l",
        "networks/lexicon/ru.lino",
        "-n",
        partial.to_str().unwrap(),
    ]);
    assert!(stderr(&out).starts_with("lossless true, complete false"));
    assert!(stderr(&out).contains("widget"));
    assert_eq!(out.status.code(), Some(2));
    let small = write_temp(
        "small.lino",
        "link: link link\ntype: type type\nclass: type class\nmerge: rule ($x: type $x) ($x: link $x)\n",
    );
    let complete = kernel(&[
        "render",
        "--base",
        "es",
        "-l",
        "networks/lexicon/es.lino",
        "-n",
        small.to_str().unwrap(),
    ]);
    assert!(complete.status.success(), "{}", stderr(&complete));
    assert!(stderr(&complete).starts_with("lossless true, complete true"));
    assert!(stdout(&complete).contains("clase: tipo clase"));
    assert!(stdout(&complete).contains("($x: tipo $x)"));
    // The lexicons cover the theories too: set theory reads in Russian.
    let theory = kernel(&[
        "render",
        "--base",
        "ru",
        "-l",
        "networks/lexicon/ru.lino",
        "-n",
        "networks/theories/zfc.lino",
    ]);
    assert!(theory.status.success(), "{}", stderr(&theory));
    assert!(stderr(&theory).starts_with("lossless true, complete true"));
    assert!(stdout(&theory).contains("цфс.пустое: цфс.Множество цфс.пустое"));
    // The identifiers of a published standard have no word and stay as
    // they are, which the report says without calling the rendering lossy.
    let partial = kernel(&[
        "render",
        "--base",
        "ru",
        "-l",
        "networks/lexicon/ru.lino",
        "-n",
        "networks/theories/rdf.lino",
    ]);
    assert_eq!(partial.status.code(), Some(2));
    assert!(stderr(&partial).starts_with("lossless true, complete false"));
    assert!(stdout(&partial).contains("rdf.type"));
}

#[test]
fn conformance_runs_suites_against_a_base_network() {
    let out = kernel(&[
        "conformance",
        "networks/conformance/bootstrap.lino",
        "-n",
        "networks",
    ]);
    assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));
    assert!(stdout(&out).contains("0 failed"));
    let failing = write_temp(
        "fail.lino",
        "case c\n  given k\n    a: a a\n  expect (count) 2\n",
    );
    let out = kernel(&["conformance", failing.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).contains("FAIL"));
}

#[test]
fn redaction_composition_uses_the_shipped_catalog_ontology() {
    let out = kernel(&[
        "conformance",
        "js/examples/redaction.lino",
        "-n",
        "networks",
        "-n",
        "data.concepts.redaction=data/concepts/redaction.lino",
    ]);
    assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));
    assert!(stdout(&out).contains("ok sensitivity-and-decisions-are-contextual"));
}

#[test]
fn api_answers_one_json_response_per_request_line() {
    use std::io::Write as _;
    use std::process::Stdio;
    let mut child = Command::new(ensure_built())
        .args(["kernel", "api"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn api");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"{\"command\":\"version\"}\n\nnot json\n{\"command\":\"hash\",\"network\":\"a: a a\\n\"}\n")
        .unwrap();
    let out = child.wait_with_output().expect("api output");
    assert!(out.status.success());
    let lines: Vec<serde_json::Value> = stdout(&out)
        .lines()
        .map(|l| serde_json::from_str(l).expect("json line"))
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["ok"], true);
    assert_eq!(lines[1]["ok"], false);
    assert_eq!(
        lines[2]["hash"],
        "132b74a1b6d10aad729311638617222252b2e011746b549f2fdb4cfb3b2f243a"
    );
}

const SELF: [&str; 4] = [
    "networks/kernel",
    "networks/semantics",
    "networks/foundations",
    "networks/theorems",
];

#[test]
fn lint_reports_a_name_defined_twice_and_accepts_the_networks() {
    let twice = write_temp(
        "twice.lino",
        "owl.DataRange: rdfs.Class owl.DataRange\nowl.DataRange: rdfs.subClassOf rdfs.Datatype\n",
    );
    let out = kernel(&["lint", twice.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stdout(&out).contains("`owl.DataRange` is defined 2 times; define it once and indent"));
    // Defined once, and described under that definition: nothing to report.
    let once = write_temp(
        "once.lino",
        "owl.DataRange: rdfs.Class owl.DataRange\n  rdfs.subClassOf rdfs.Datatype\n",
    );
    let out = kernel(&["lint", once.to_str().unwrap()]);
    assert!(out.status.success(), "{}{}", stdout(&out), stderr(&out));
    let all = kernel(&["lint", "networks"]);
    assert!(all.status.success(), "{}{}", stdout(&all), stderr(&all));
    assert!(stderr(&all).contains(" 0 names defined twice"));
    let json: serde_json::Value = serde_json::from_str(&stdout(&kernel(&[
        "lint",
        "--json",
        twice.to_str().unwrap(),
    ])))
    .expect("json");
    assert_eq!(json["clean"], false);
    assert_eq!(json["redefinitions"][0]["id"], "owl.DataRange");
}

#[test]
fn every_spelling_of_a_conjunction_normalises_to_the_indented_one() {
    let indented = "square:\n  and\n    rectangle square\n    rhombus square\n";
    for spelling in [
        indented,
        "square: and ((rectangle square) (rhombus square))\n",
        "square: and (rectangle square) (rhombus square)\n",
        "square: (rectangle square) and (rhombus square)\n",
    ] {
        let file = write_temp("spelling.lino", spelling);
        let out = kernel(&["normalize", "-n", file.to_str().unwrap()]);
        assert!(out.status.success(), "{}", stderr(&out));
        assert_eq!(stdout(&out), indented, "{spelling}");
    }
}

#[test]
fn every_layout_of_a_description_normalises_to_the_indented_one() {
    let indented = "owl.DataRange: rdfs.Class owl.DataRange\n  rdfs.subClassOf rdfs.Datatype\n";
    for layout in [
        indented,
        "owl.DataRange:\n  rdfs.Class owl.DataRange\nowl.DataRange\n  rdfs.subClassOf rdfs.Datatype\n",
        "owl.DataRange: rdfs.Class owl.DataRange\nowl.DataRange (rdfs.subClassOf rdfs.Datatype)\n",
        "(owl.DataRange: rdfs.Class owl.DataRange)\n(owl.DataRange (rdfs.subClassOf rdfs.Datatype))\n",
    ] {
        let file = write_temp("layout.lino", layout);
        let out = kernel(&["normalize", "-n", file.to_str().unwrap()]);
        assert!(out.status.success(), "{}", stderr(&out));
        assert_eq!(stdout(&out), indented, "{layout}");
    }
    // A description without its definition is still a description.
    let alone = write_temp(
        "alone.lino",
        "owl.DataRange (rdfs.subClassOf rdfs.Datatype)\n",
    );
    let out = kernel(&["normalize", "-n", alone.to_str().unwrap()]);
    assert_eq!(
        stdout(&out),
        "owl.DataRange\n  rdfs.subClassOf rdfs.Datatype\n"
    );
}

#[test]
fn foundation_reports_the_default_and_a_redefinition() {
    let core = kernel(&["foundation"]);
    assert!(core.status.success(), "{}", stderr(&core));
    let report = stdout(&core);
    assert!(report.starts_with("foundation core\nlineage core\n"));
    assert!(report.contains("role conjunction notation and host-seed host\n"));
    let carried = kernel(&["foundation", "-n", "networks/kernel/foundation.lino"]);
    assert!(stdout(&carried).contains("role conjunction notation and links-defined core\n"));
    assert!(!stdout(&carried).contains("host-seed"));
    let registry = ["networks/kernel/foundation.lino", "networks/foundations"];
    let closed = kernel(&[
        "foundation",
        "--foundation",
        "closed-world",
        "--foundations",
        registry[0],
        registry[1],
    ]);
    assert!(closed.status.success(), "{}", stderr(&closed));
    assert!(stdout(&closed).starts_with("foundation closed-world\nlineage closed-world core\n"));
    assert!(stdout(&closed)
        .contains("role verdict-none verdict refuted user-overridden closed-world\n"));
    // The declaration it prints is itself a foundation the kernel reads.
    let lino = kernel(&[
        "foundation",
        "--lino",
        "--foundation",
        "closed-world",
        "--foundations",
        registry[0],
        registry[1],
    ]);
    let declared = write_temp("closed.lino", &stdout(&lino));
    let again = kernel(&[
        "foundation",
        "--lino",
        "--foundation",
        "closed-world",
        "--foundations",
        declared.to_str().unwrap(),
    ]);
    assert_eq!(stdout(&again), stdout(&lino));
    // The same goal under the default and under the redefinition.
    let facts = write_temp("p.lino", "p: true p\n");
    let open = kernel(&["prove", "q: true q", "-n", facts.to_str().unwrap()]);
    assert!(stdout(&open).starts_with("unknown (not-derivable-within-axioms)"));
    let shut = kernel(&[
        "prove",
        "q: true q",
        "-n",
        facts.to_str().unwrap(),
        "--foundation",
        "closed-world",
        "--foundations",
        registry[0],
        registry[1],
    ]);
    assert!(stdout(&shut).starts_with("refuted (not-derivable-within-axioms)"));
    let unknown = kernel(&["foundation", "--foundation", "nope"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(stderr(&unknown).contains("foundation `nope` is not declared"));
}

#[test]
fn entails_proves_the_theorems_the_ontology_states_about_itself() {
    let mut args = vec!["entails", "--marked", "theorem", "-n"];
    args.extend(SELF);
    let all = kernel(&args);
    assert!(all.status.success(), "{}{}", stdout(&all), stderr(&all));
    let text = stdout(&all);
    assert!(text.starts_with("proven (11 of 11 proven)\n"));
    assert!(
        text.contains("everything-used-is-defined: proven (derived)\n  (used $x) (defined $x)\n")
    );
    assert!(text.contains("nothing-is-both-stated-and-denied: proven (derived)\n"));
    assert!(text.contains("  holds vacuously\n"));

    // One undefined word: the statement is no longer proven, the trace names
    // the counterexample and the exit code says so.
    let broken = write_temp("broken.lino", "widget: gadget widget\n");
    let mut args = vec!["entails", "(used $x) (defined $x)", "--listed", "2", "-n"];
    args.extend(SELF);
    args.push(broken.to_str().unwrap());
    let open = kernel(&args);
    assert_eq!(open.status.code(), Some(2));
    assert!(stdout(&open).starts_with("unknown (not-derivable-within-axioms)\n"));
    assert!(stdout(&open).contains("(used gadget) but (defined gadget) is not derivable"));

    let mut args = vec!["entails", "--marked", "theorem", "--json", "-n"];
    args.extend(SELF);
    args.push(broken.to_str().unwrap());
    let json: serde_json::Value = serde_json::from_str(&stdout(&kernel(&args))).expect("json");
    assert_eq!(json["verdict"], "unknown");
    assert_eq!(json["total"], 11);
    assert_eq!(json["proven"], 8);
}

#[test]
fn entails_refutes_by_counterexample_and_reads_what_is_written() {
    let birds = write_temp(
        "birds.lino",
        "bird: type bird\na: bird a\nb: bird b\n(flies a)\n(not (flies b))\n",
    );
    let birds = birds.to_str().unwrap();
    let refuted = kernel(&["entails", "($x: bird $x) (flies $x)", "-n", birds]);
    assert_eq!(refuted.status.code(), Some(2));
    assert!(stdout(&refuted).starts_with("refuted (negation-derived)\n"));
    assert!(stdout(&refuted).contains("(b: bird b) but (not (flies b)) holds"));
    // Over ZFC the closure never ends (omega has a successor for every
    // member), so a statement about everything stays open...
    let zfc = "networks/theories/zfc.lino";
    let statement = "($a: axiom $a) ($a (formula $f))";
    let open = kernel(&["entails", statement, "-n", zfc]);
    assert_eq!(open.status.code(), Some(2));
    assert!(stdout(&open).starts_with("unknown (resource-bound)\n"));
    // ...while what the theory states is decided.
    let stated = kernel(&["entails", statement, "--stated", "-n", zfc]);
    assert!(
        stated.status.success(),
        "{}{}",
        stdout(&stated),
        stderr(&stated)
    );
    assert!(stdout(&stated).starts_with("proven (derived)\n"));
    let neither = kernel(&["entails", "-n", zfc]);
    assert!(!neither.status.success());
    let malformed = kernel(&["entails", "just-a-name", "-n", zfc]);
    assert_eq!(malformed.status.code(), Some(1));
    assert!(stderr(&malformed).contains("a statement has the shape"));
}
