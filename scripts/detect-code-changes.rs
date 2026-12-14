#!/usr/bin/env rust-script
//! Classify the checked-out Git tree for the CI jobs and changelog gate.
//! DIFF_BASE may point to a previously validated tree. PR_BASE is the base
//! of the synthetic merge commit and is always used to check the changelog.
//! With no comparable history, validate every tracked path.

use std::{env, fs::OpenOptions, io::Write, path::Path, process::Command};

fn git(args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        return Err(format!("git {args:?}: {}", String::from_utf8_lossy(&output.stderr)).into());
    }
    // Git paths need not be UTF-8. Preserve their ASCII prefixes and extensions.
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn optional_base(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn diff(base: &str) -> Result<String, Box<dyn std::error::Error>> {
    git(&[
        "diff",
        "--no-renames",
        "--name-only",
        "-z",
        base,
        "HEAD",
        "--",
    ])
}

fn is_code(file: &str) -> bool {
    if file.ends_with(".md")
        || [
            "changelog.d/",
            "docs/",
            "experiments/",
            "examples/",
            "dev/log/",
        ]
        .iter()
        .any(|prefix| file.starts_with(prefix))
    {
        return false;
    }
    file.starts_with(".github/")
        || file.starts_with("scripts/")
        || matches!(file, "Cargo.lock" | "Dockerfile" | ".dockerignore")
        || matches!(
            Path::new(file).extension().and_then(|ext| ext.to_str()),
            Some(
                "rs" | "toml"
                    | "mjs"
                    | "js"
                    | "jsx"
                    | "css"
                    | "html"
                    | "json"
                    | "lino"
                    | "yml"
                    | "yaml"
            )
        )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pr_base = optional_base("PR_BASE");
    let base = optional_base("DIFF_BASE").or_else(|| pr_base.clone());
    let changed = match base.as_deref() {
        Some(sha) => {
            println!("Comparing tested tree to {sha}");
            diff(sha)?
        }
        None => {
            println!("No verified comparison base, checking every tracked path");
            git(&["ls-tree", "--name-only", "-rz", "HEAD"])?
        }
    };
    let files: Vec<_> = changed.split_terminator('\0').collect();
    for file in &files {
        println!("  {file:?}");
    }
    let full_pr = match pr_base {
        Some(sha) if Some(&sha) != base.as_ref() => diff(&sha)?,
        _ => changed.clone(),
    };
    let workflow = files.iter().any(|f| f.starts_with(".github/"));
    let tooling = workflow
        || files.iter().any(|f| {
            f.starts_with("scripts/")
                || f.starts_with("experiments/test-")
                || *f == ".pre-commit-config.yaml"
        });
    let rust = files.iter().any(|f| {
        ["rust/", "data/", "networks/", "examples/"]
            .iter()
            .any(|prefix| f.starts_with(prefix))
            || f.ends_with(".rs")
            || matches!(*f, "Cargo.toml" | "Cargo.lock")
    });
    let runtime = tooling
        || rust
        || files.iter().any(|f| {
            f.starts_with("js/") || matches!(*f, "Dockerfile" | ".dockerignore" | "compose.yaml")
        });
    let words = tooling || rust || files.contains(&"README.md");
    let docs = files.iter().any(|f| f.ends_with(".md"));

    let mut output = env::var_os("GITHUB_OUTPUT")
        .map(|path| OpenOptions::new().create(true).append(true).open(path))
        .transpose()?;
    for (name, value) in [
        ("rust-changed", rust),
        ("docs-changed", docs),
        ("words-changed", words),
        ("tooling-changed", tooling),
        ("runtime-changed", runtime),
        (
            "any-code-changed",
            full_pr.split_terminator('\0').any(is_code),
        ),
    ] {
        if let Some(output) = &mut output {
            writeln!(output, "{name}={value}")?;
        }
        println!("{name}={value}");
    }
    Ok(())
}
