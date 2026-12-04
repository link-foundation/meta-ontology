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
fn normalize_strips_possessive() {
    assert_eq!(normalize("App's"), "app");
    assert_eq!(normalize("CAFÉ"), "café");
}
