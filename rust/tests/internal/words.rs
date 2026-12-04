use super::*;

#[test]
fn tokenize_basic_prose() {
    let toks = tokenize("Hello, world! It's fine.");
    // An accent written apart (U+0301) does not split its word.
    assert_eq!(
        tokenize("cafe\u{301} au lait"),
        ["cafe\u{301}", "au", "lait"]
    );
    assert_eq!(toks, vec!["Hello", "world", "It's", "fine"]);
}

#[test]
fn strip_code_spans_and_links() {
    let line = "Use `parse_lino` to read [the lino notation](https://example.com).";
    let cleaned = strip_inline_noise(line);
    assert!(!cleaned.contains("parse_lino"));
    assert!(!cleaned.contains("https"));
    assert!(cleaned.contains("the lino notation"));
}

#[test]
fn normalize_strips_possessive() {
    assert_eq!(normalize("App's"), "app");
}
