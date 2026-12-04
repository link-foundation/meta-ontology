//! Walk the repository, extract candidate human‑language words, and
//! report any that aren't covered by the ontology or the allow‑list.
//!
//! Used by the `meta-ontology check-words <path>` CLI command and by
//! the CI workflow step.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag};
use unicode_segmentation::UnicodeSegmentation;
use walkdir::WalkDir;

use crate::Ontology;

/// One unknown word reported back to the caller.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnknownWord {
    pub word: String,
    pub file: PathBuf,
    pub line: usize,
}

/// Default repo‑relative directories the scanner skips entirely.
const SKIP_DIRS: &[&str] = &[
    "target",
    "node_modules",
    "dist",
    "fixtures",
    "playwright-report",
    "test-results",
    "ci-logs",
];

/// File extensions whose prose content the scanner reads.
const SCAN_EXTS: &[&str] = &["md"];

/// Scan a path (file or directory) for words not covered by `ontology`
/// or `allowlist.lino`.
pub fn scan_path(root: &Path, ontology: &Ontology) -> Result<Vec<UnknownWord>, std::io::Error> {
    let mut unknown = BTreeSet::new();
    if root.is_file() {
        scan_file(root, ontology, &mut unknown)?;
        return Ok(unknown.into_iter().collect());
    }
    for entry in WalkDir::new(root).into_iter().filter_entry(|e| {
        // Skip listed directories and any dotfile dirs (.git, .github, etc.)
        if e.file_type().is_dir() {
            let name = e.file_name().to_string_lossy();
            e.depth() == 0 || (!name.starts_with('.') && !SKIP_DIRS.contains(&name.as_ref()))
        } else {
            true
        }
    }) {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let ext = entry
            .path()
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default();
        if !SCAN_EXTS.contains(&ext) {
            continue;
        }
        scan_file(entry.path(), ontology, &mut unknown)?;
    }
    Ok(unknown.into_iter().collect())
}

fn scan_file(
    path: &Path,
    ontology: &Ontology,
    unknown: &mut BTreeSet<UnknownWord>,
) -> Result<(), std::io::Error> {
    let text = std::fs::read_to_string(path)?;
    for (word, line) in markdown_words(&text) {
        let word = normalize(&word);
        // Ignore lone letters such as a bullet rendered as text.
        if word.chars().count() > 1
            && !ontology.covers(&word)
            && !try_lemmas(&word).any(|lemma| ontology.covers(&lemma))
        {
            unknown.insert(UnknownWord {
                word,
                file: path.to_path_buf(),
                line,
            });
        }
    }
    Ok(())
}

/// The parser reports byte ranges in the source, including for blocks
/// nested in lists and quotations. Keep prose and link labels, and skip
/// code, images, HTML and automatic address links.
fn markdown_words(text: &str) -> impl Iterator<Item = (String, usize)> + '_ {
    let line_breaks: Vec<usize> = text
        .bytes()
        .enumerate()
        .filter_map(|(offset, byte)| (byte == b'\n').then_some(offset))
        .collect();
    let mut skipped = Vec::new();
    Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_GFM)
        .into_offset_iter()
        .filter_map(move |(event, range)| match event {
            Event::Start(
                tag @ (Tag::CodeBlock(_)
                | Tag::Image { .. }
                | Tag::Link {
                    link_type: LinkType::Autolink | LinkType::Email,
                    ..
                }),
            ) => {
                skipped.push(tag.to_end());
                None
            }
            Event::End(tag) if skipped.last() == Some(&tag) => {
                skipped.pop();
                None
            }
            Event::Text(content) if skipped.is_empty() => {
                let line = line_breaks.partition_point(|&offset| offset < range.start) + 1;
                Some((content, line))
            }
            _ => None,
        })
        .flat_map(|(content, line)| {
            tokenize_markdown_text(&content)
                .into_iter()
                .map(move |word| (word, line))
        })
}

fn tokenize_markdown_text(content: &str) -> Vec<String> {
    content
        .split_whitespace()
        .filter(|token| {
            let tail = token.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '/');
            !looks_like_url_or_path(tail)
        })
        .flat_map(tokenize)
        .collect()
}

fn looks_like_url_or_path(token: &str) -> bool {
    if token.starts_with("http://")
        || token.starts_with("https://")
        || token.starts_with("www.")
        || token.starts_with("./")
        || token.starts_with("../")
        || token.starts_with('/')
    {
        return true;
    }
    // Treat `Schema.org`, `crates.io`, `docs.rs`, `nsm-approach.net`,
    // `learnthesewordsfirst.com` and similar host-like tokens as URLs
    // so the tokenizer doesn't split them into the LHS + a dangling
    // TLD ("org", "io", "rs", …).
    if token.contains('/') && token.contains('.') {
        return true;
    }
    if token.contains('.') {
        let last = token.rsplit('.').next().unwrap_or("");
        let known_tlds = [
            "com", "org", "net", "io", "rs", "co", "uk", "edu", "gov", "info", "dev", "app", "ai",
            "page", "pages", "github",
        ];
        if known_tlds.contains(&last.to_lowercase().as_str()) {
            return true;
        }
    }
    false
}

/// Split on anything that is not a letter or apostrophe. Hyphens
/// **separate** tokens — `cross-ontology` becomes `cross` and
/// `ontology` so that compound English coinages don't all need to be
/// allow-listed separately. The text is read in graphemes, so a
/// combining mark (an accent written apart) stays in its word.
fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for g in s.graphemes(true) {
        if g.chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '\'')
        {
            cur.push_str(g);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn normalize(word: &str) -> String {
    let lower = word.to_lowercase();
    // Trim leading/trailing apostrophes and hyphens.
    let trimmed = lower
        .trim_start_matches(['\'', '-'])
        .trim_end_matches(['\'', '-'])
        .to_string();
    // Strip possessive "'s".
    if let Some(stripped) = trimmed.strip_suffix("'s") {
        return stripped.to_string();
    }
    trimmed
}

fn try_lemmas(word: &str) -> impl Iterator<Item = String> + '_ {
    let candidates = [
        word.strip_suffix("ies").map(|w| format!("{w}y")),
        word.strip_suffix("es").map(str::to_string),
        word.strip_suffix('s').map(str::to_string),
        word.strip_suffix("ed").map(str::to_string),
        word.strip_suffix("ing").map(str::to_string),
        word.strip_suffix("ly").map(str::to_string),
    ];
    candidates.into_iter().flatten()
}

#[cfg(test)]
#[path = "../tests/internal/words.rs"]
mod tests;
