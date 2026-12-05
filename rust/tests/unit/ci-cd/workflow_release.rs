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

    assert!(pages_artifact.contains("needs: [build, kernel-parity]"));
    assert!(pages_artifact.contains("needs.build.result == 'success'"));
    assert!(pages_artifact.contains("github.ref == 'refs/heads/main'"));
    assert!(pages_artifact.contains("name: browser-app"));
    assert!(pages_artifact.contains("path: target/doc/app"));
    assert!(pages_artifact.contains("node scripts/wait-for-pages-artifact.mjs"));
    assert!(pages_artifact.contains("steps.pages-artifact.outputs.artifact_id"));
    let artifact_name = "github-pages-${{ github.run_id }}-${{ github.run_attempt }}";
    assert!(pages_artifact.contains(&format!("name: {artifact_name}")));
    assert!(pages_artifact.contains(&format!("artifact-name: {artifact_name}")));
    assert!(pages_artifact.contains(&format!("PAGES_ARTIFACT_NAME: {artifact_name}")));
    assert!(pages_artifact.contains("actions: read"));
    assert!(deploy_docs.contains("needs: [pages-artifact]"));
    assert!(deploy_docs.contains("needs.pages-artifact.result == 'success'"));
    assert!(deploy_docs.contains("actions/deploy-pages@"));
    assert!(
        deploy_docs.contains("artifact_name: ${{ needs.pages-artifact.outputs.artifact-name }}")
    );
    for job in [pages_artifact, deploy_docs] {
        assert!(!job.contains("needs: [auto-release, manual-release]"));
        assert!(!job.contains("needs.auto-release.result"));
        assert!(!job.contains("needs.manual-release.result"));
        assert!(!job.contains("needs.publish-js.result"));
    }
}

#[test]
fn installed_package_checks_run_after_skipped_pull_request_gates() {
    let workflow = release_workflow();
    let installed_package = job_block(&workflow, "installed-package");
    assert!(installed_package.contains("needs: [kernel-parity]"));
    assert!(installed_package.contains("always() && !cancelled()"));
    assert!(installed_package.contains("needs.kernel-parity.result == 'success'"));
    assert!(installed_package.contains("node: ['22.11.0', '24']"));
    assert!(installed_package.contains("name: npm-package"));
    assert!(installed_package.contains("node js/tests/pack-check.mjs --tarball"));
}
