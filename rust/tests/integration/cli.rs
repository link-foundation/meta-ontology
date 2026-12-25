use std::path::PathBuf;
use std::process::Command;

/// The binary Cargo built for this test run (never a stale cached copy).
fn ensure_built() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_meta-ontology"))
}

#[test]
fn list_prints_concepts() {
    let output = Command::new(ensure_built())
        .arg("list")
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("thing"));
    assert!(stdout.contains("concept"));
}

#[test]
fn show_prints_concept_detail() {
    let output = Command::new(ensure_built())
        .args(["show", "thing"])
        .output()
        .expect("run");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("name:"));
    assert!(stdout.contains("definitions:"));
}

#[test]
fn graph_and_mapping_commands_keep_the_directed_seed_cycle() {
    let graph = Command::new(ensure_built())
        .args(["graph", "--json"])
        .output()
        .expect("graph");
    assert!(graph.status.success());
    let graph: serde_json::Value = serde_json::from_slice(&graph.stdout).expect("graph JSON");
    let edges = graph["edges"].as_array().expect("edges");
    assert!(edges.contains(&serde_json::json!({"source": "thing", "target": "concept"})));
    assert!(edges.contains(&serde_json::json!({"source": "concept", "target": "thing"})));

    let dot = Command::new(ensure_built())
        .arg("dot")
        .output()
        .expect("DOT");
    assert!(dot.status.success());
    assert!(String::from_utf8_lossy(&dot.stdout).contains(r#""thing" -> "concept";"#));

    let mappings = Command::new(ensure_built())
        .args(["mappings", "thing"])
        .output()
        .expect("mappings");
    assert!(mappings.status.success());
    let mappings: serde_json::Value =
        serde_json::from_slice(&mappings.stdout).expect("mapping JSON");
    assert!(mappings
        .as_array()
        .expect("mappings list")
        .iter()
        .any(|mapping| mapping["external"] == "schema.Thing"));
}

#[test]
fn check_words_passes_on_known_word() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("good.md"), "thing concept link").unwrap();
    let output = Command::new(ensure_built())
        .args(["check-words", dir.path().to_str().unwrap()])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr: {}\nstdout: {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn check_words_fails_on_unknown_word() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("bad.md"), "totallyimaginarywordxyz").unwrap();
    let output = Command::new(ensure_built())
        .args(["check-words", dir.path().to_str().unwrap()])
        .output()
        .expect("run");
    assert!(!output.status.success(), "expected failure");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown"));
}

#[test]
fn validate_reports_catalog_contract_summary() {
    let output = Command::new(ensure_built())
        .arg("validate")
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("valid: schema v1"));
    assert!(stdout.contains("relationships"));
}

#[test]
fn export_json_emits_versioned_entities_and_relationships() {
    let output = Command::new(ensure_built())
        .arg("export-json")
        .output()
        .expect("run");
    assert!(output.status.success());
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("valid JSON output");
    assert_eq!(document["schema_version"], 1);
    assert!(document["concepts"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));
    assert!(document["relationships"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));
}

#[test]
fn json_schema_command_emits_a_compilable_schema() {
    let output = Command::new(ensure_built())
        .arg("json-schema")
        .output()
        .expect("run");
    assert!(output.status.success());
    let schema: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("valid JSON Schema output");
    jsonschema::validator_for(&schema).expect("compilable JSON Schema");
}

#[test]
fn plan_import_emits_deterministic_ndjson_without_applying_changes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let export = Command::new(ensure_built())
        .arg("export-json")
        .output()
        .expect("export");
    assert!(export.status.success());
    let path = dir.path().join("candidate.json");
    std::fs::write(&path, export.stdout).expect("write candidate");

    let output = Command::new(ensure_built())
        .args([
            "plan-import",
            path.to_str().expect("UTF-8 fixture path"),
            "--format",
            "ndjson",
        ])
        .output()
        .expect("plan");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let change: serde_json::Value = serde_json::from_str(line).expect("NDJSON change");
        assert_eq!(change["kind"], "unchanged");
    }
}

#[test]
fn search_prints_ranked_stable_identity() {
    let output = Command::new(ensure_built())
        .args(["search", "body or not a body", "--limit", "1"])
        .output()
        .expect("run");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("meta-ontology:thing"));
}

#[test]
fn validate_reports_the_file_and_path_of_each_missing_definition_edge() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("bad.lino");
    std::fs::write(
        &file,
        "link: concept link\n  structural_definition (literal missing) (link missing)\n",
    )
    .unwrap();
    let output = Command::new(ensure_built())
        .arg("--data")
        .arg(dir.path())
        .args(["validate", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let errors = report["diagnostics"].as_array().unwrap();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["code"], "MO010");
    assert_eq!(errors[0]["source_uri"], file.to_str().unwrap());
    assert_eq!(
        errors[0]["definition_edge"],
        serde_json::json!({
            "concept": "link", "definition_index": 0, "target": "missing", "child_path": [1, 1]
        })
    );
}
