use std::fs;

fn release_workflow() -> String {
    fs::read_to_string(format!(
        "{}/.github/workflows/release.yml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
    .replace("\r\n", "\n")
}

fn job_block<'a>(workflow: &'a str, job_name: &str) -> &'a str {
    let marker = format!("  {job_name}:\n");
    let start = workflow.find(&marker).unwrap();
    let body_start = start + marker.len();
    let rest = &workflow[body_start..];

    let next_job = rest
        .lines()
        .scan(0usize, |offset, line| {
            let current_offset = *offset;
            *offset += line.len() + 1;
            Some((current_offset, line))
        })
        .find_map(|(offset, line)| {
            let starts_at_job_indent = line.starts_with("  ") && !line.starts_with("    ");
            (starts_at_job_indent && line.trim_end().ends_with(':')).then_some(offset)
        });

    next_job.map_or_else(
        || &workflow[start..],
        |end| &workflow[start..body_start + end],
    )
}

#[test]
fn documentation_deploy_is_independent_from_release_publication() {
    let workflow = release_workflow();
    let pages_artifact = job_block(&workflow, "pages-artifact");
    let deploy_docs = job_block(&workflow, "deploy-docs");

    assert!(pages_artifact.contains("needs: [kernel-parity]"));
    assert!(pages_artifact.contains("needs.kernel-parity.result == 'success'"));
    assert!(pages_artifact.contains("github.ref == 'refs/heads/main'"));
    assert!(pages_artifact.contains("name: ontology-browser"));
    assert!(pages_artifact.contains("path: target/doc/app"));
    assert!(deploy_docs.contains("needs: [pages-artifact]"));
    assert!(deploy_docs.contains("needs.pages-artifact.result == 'success'"));
    assert!(deploy_docs.contains("uses: actions/deploy-pages@"));
    for job in [pages_artifact, deploy_docs] {
        assert!(!job.contains("needs: [auto-release, manual-release]"));
        assert!(!job.contains("needs.auto-release.result"));
        assert!(!job.contains("needs.manual-release.result"));
        assert!(!job.contains("needs.publish-npm.result"));
    }
}
