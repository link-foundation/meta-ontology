use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

#[path = "../../../../scripts/release-git.rs"]
mod release_helper;

fn run(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn configure(root: &Path) {
    run(root, &["config", "user.name", "Release test"]);
    run(root, &["config", "user.email", "release@example.com"]);
}

fn fixture(root: &Path, failures: usize) {
    run(root, &["init", "--bare", "-q", "remote"]);
    run(root, &["init", "-q", "--initial-branch=main", "local"]);
    let local = root.join("local");
    configure(&local);
    fs::write(local.join("version"), "0.1.0\n").unwrap();
    run(&local, &["add", "."]);
    run(&local, &["commit", "-qm", "Initial"]);
    run(&local, &["remote", "add", "origin", "../remote"]);
    run(&local, &["push", "-u", "origin", "main"]);
    let hook = root.join("remote/hooks/pre-receive");
    fs::write(
        &hook,
        format!(
            r#"#!/bin/sh
while read old new ref; do
  case "$ref" in refs/tags/*)
    count=0
    [ ! -f tag-attempts ] || count=$(cat tag-attempts)
    count=$((count + 1))
    echo "$count" > tag-attempts
    if [ "$count" -le {failures} ]; then
      echo 'simulated remote tag failure' >&2
      exit 1
    fi
  esac
done
"#
        ),
    )
    .unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
}

fn release_commit(root: &Path, message: &str) {
    fs::write(root.join("version"), "0.2.0\n").unwrap();
    run(root, &["add", "."]);
    run(root, &["commit", "-qm", message]);
}

#[test]
fn retry_reuses_the_pushed_release_commit_and_retries_only_its_tag() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path();
    fixture(root, 1);
    run(
        root,
        &["clone", "-q", "--branch", "main", "remote", "retry"],
    );
    let local = root.join("local");
    let retry = root.join("retry");
    configure(&retry);
    release_commit(&local, "Release version already pushed before tag failure");
    run(&local, &["push", "origin", "main"]);
    release_commit(&retry, "Retry prepares the same version files");
    run(&retry, &["tag", "unrelated-local-tag"]);

    release_helper::push_release(&retry, "main", "v0.2.0", "Release v0.2.0").unwrap();

    let remote = root.join("remote");
    assert_eq!(
        run(&remote, &["rev-parse", "refs/heads/main"]),
        run(&remote, &["rev-parse", "v0.2.0^{}"])
    );
    assert_eq!(run(&remote, &["tag", "--list"]), "v0.2.0");
    assert_eq!(
        fs::read_to_string(remote.join("tag-attempts"))
            .unwrap()
            .trim(),
        "2"
    );
    assert_eq!(run(&retry, &["status", "--porcelain"]), "");
}

#[test]
fn persistent_tag_failure_stops_after_three_attempts_with_recovery_guidance() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path();
    fixture(root, 3);
    let local = root.join("local");
    release_commit(&local, "Release version");
    let error =
        release_helper::push_release(&local, "main", "v0.2.0", "Release v0.2.0").unwrap_err();
    assert!(error.contains("after 3 attempts"));
    assert!(error.contains("Check GitHub tag permissions"));
    assert_eq!(
        fs::read_to_string(root.join("remote/tag-attempts"))
            .unwrap()
            .trim(),
        "3"
    );
    assert_eq!(run(&root.join("remote"), &["tag", "--list"]), "");
}
