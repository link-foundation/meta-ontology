//! `meta-ontology kernel ...` subcommands drive the kernel through the same
//! JSON API as the WASM build, so the CLI output is checked here against the
//! values the conformance corpus pins down.

use std::path::PathBuf;
use std::process::{Command, Output};

/// The binary Cargo built for this test run (never a stale cached copy).
fn ensure_built() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_meta-ontology"))
}

fn kernel(args: &[&str]) -> Output {
    Command::new(ensure_built())
        .arg("kernel")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run kernel command")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn write_temp(name: &str, text: &str) -> PathBuf {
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
        "rdfs9:\n  and\n    rule rdfs9\n    (and ($x: $c $x) ($c: $d $c)) ($x: $d $x)\na: b a\nb: c b\n",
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
        "exclusive: zfc.regularity afa.anti-foundation\n",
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
    // One definition per name: what a name carries is listed under it.
    assert!(merged
        .contains("theories.zfc.zfc.regularity:\n  and\n    axiom theories.zfc.zfc.regularity\n"));
    assert!(merged.contains("isolated:\n  and\n    theories.zfc.zfc.regularity theories.zfc\n"));
    assert!(merged.contains("\n    (zfc.pairing: axiom zfc.pairing) theories.zfc\n"));
    let reread = write_temp("merged.lino", &merged);
    let lint = kernel(&["lint", reread.to_str().unwrap()]);
    assert!(lint.status.success(), "{}{}", stdout(&lint), stderr(&lint));
    assert!(stderr(&out).contains("4 conflicts, 4 isolated"));
    let json: serde_json::Value = serde_json::from_str(&stdout(&kernel(&[
        "merge",
        "theories.zfc=networks/theories/zfc.lino",
        "theories.afa=networks/theories/afa.lino",
        "--policy",
        policy.to_str().unwrap(),
        "--json",
    ])))
    .expect("json");
    assert_eq!(json["conflicts"].as_array().unwrap().len(), 4);
    assert_eq!(json["isolated"].as_array().unwrap().len(), 4);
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
        "link: link link\ntype: type type\nclass: type class\nmerge:\n  and\n    rule merge\n    ($x: type $x) ($x: link $x)\n",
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
    let partial = kernel(&[
        "render",
        "--base",
        "ru",
        "-l",
        "networks/lexicon/ru.lino",
        "-n",
        "networks/theories/zfc.lino",
    ]);
    assert_eq!(partial.status.code(), Some(2));
    assert!(stderr(&partial).starts_with("lossless true, complete false"));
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
