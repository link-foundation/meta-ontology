#!/usr/bin/env rust-script
//! Check for files exceeding the maximum allowed line count
//! Exits with error code 1 if any files exceed the limit
//!
//! Usage: rustc scripts/check-file-size.rs -o /tmp/check-file-size
//! Run the resulting executable from the repository root.

use std::fs;
use std::path::Path;
use std::process::{exit, Command};

fn line_limit(path: &Path) -> Option<usize> {
    match path.extension()?.to_str()? {
        "rs" | "mjs" | "js" | "jsx" | "css" | "html" => Some(1_000),
        "md" if path != Path::new("CHANGELOG.md") => Some(2_500),
        // The release workflow appends generated entries to this file.
        _ => None,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("git").args(["ls-files", "-z"]).output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned().into());
    }
    let tracked = String::from_utf8(output.stdout)?;
    let mut violations = 0;
    for name in tracked.split_terminator('\0') {
        let path = Path::new(name);
        let Some(limit) = line_limit(path) else {
            continue;
        };
        let lines = fs::read_to_string(path)?.lines().count();
        if lines > limit {
            eprintln!("::error file={name}::{lines} lines (limit {limit})");
            violations += 1;
        }
    }
    if violations > 0 {
        exit(1);
    }
    println!("Tracked Rust, JavaScript, browser, and documentation files fit their line limits");
    Ok(())
}
