//! Publish the release commit before tagging its final, synchronized identity.

use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) -> Result<(), String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("Failed to execute git: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

pub fn push_release(root: &Path, branch: &str, tag: &str, message: &str) -> Result<(), String> {
    let branch_ref = format!("HEAD:refs/heads/{branch}");
    for attempt in 1..=3 {
        match git(root, &["push", "origin", &branch_ref]) {
            Ok(()) => break,
            Err(error) if attempt < 3 => {
                eprintln!("Release commit push failed (attempt {attempt}/3): {error}");
                // The version files are committed, so a retry never rebases a dirty index.
                if let Err(error) = git(root, &["pull", "--rebase", "origin", branch]) {
                    let _ = git(root, &["rebase", "--abort"]);
                    return Err(format!("Cannot synchronize the release commit: {error}"));
                }
            }
            Err(error) => {
                return Err(format!(
                    "Release commit push failed after 3 attempts: {error}"
                ))
            }
        }
    }

    // Rebasing can change the commit identity or reuse an identical upstream
    // release commit. Only tag the identity that was actually pushed.
    git(root, &["tag", "-a", tag, "-m", message])?;
    let tag_ref = format!("refs/tags/{tag}:refs/tags/{tag}");
    for attempt in 1..=3 {
        match git(root, &["push", "origin", &tag_ref]) {
            Ok(()) => return Ok(()),
            Err(error) if attempt < 3 => {
                eprintln!("Release tag push failed (attempt {attempt}/3): {error}");
            }
            Err(error) => {
                return Err(format!(
                    "Cannot publish release tag {tag} after 3 attempts: {error}. Check GitHub tag permissions and repository rules, then retry the release workflow on the latest main. Existing remote tags were not replaced."
                ));
            }
        }
    }
    unreachable!("the final push attempt always returns")
}
