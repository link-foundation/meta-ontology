use super::super::{import, Format, Options};
use super::tokens;

#[test]
fn a_token_is_a_word_a_numeral_or_one_symbol() {
    assert_eq!(
        tokens("The cat's well-known: 3.14, (x+y)*2 — да!"),
        [
            "The",
            "cat's",
            "well-known",
            ":",
            "3.14",
            ",",
            "(",
            "x",
            "+",
            "y",
            ")",
            "*",
            "2",
            "—",
            "да",
            "!"
        ]
    );
    assert_eq!(tokens("  \t "), Vec::<&str>::new());
    assert_eq!(tokens("end. Next"), ["end", ".", "Next"]);
    assert_eq!(tokens("a-"), ["a", "-"]);
}

#[test]
fn a_line_is_tokens_between_positions() {
    let imported = import(
        Format::Text,
        "The cat sleeps.\n\n2+$x\n",
        &Options::named("doc"),
    )
    .unwrap();
    let links: Vec<String> = imported.links.iter().map(|(_, d)| d.to_string()).collect();
    assert_eq!(
        links,
        [
            "(doc.1 (begins doc.1.0))",
            "(doc.1 (ends doc.1.4))",
            "(doc.1.0 (token the doc.1.1))",
            "(doc.1.0 (surface The))",
            "(the (shape word))",
            "(doc.1.1 (token cat doc.1.2))",
            "(cat (shape word))",
            "(doc.1.2 (token sleeps doc.1.3))",
            "(sleeps (shape word))",
            "(doc.1.3 (token . doc.1.4))",
            "(. (shape symbol))",
            "(doc.3 (begins doc.3.0))",
            "(doc.3 (ends doc.3.4))",
            "(doc.3.0 (token 2 doc.3.1))",
            "(2 (shape numeral))",
            "(doc.3.1 (token + doc.3.2))",
            "(+ (shape symbol))",
            // `$` is not a letter: a token by itself, written `\$`.
            "(doc.3.2 (token \\$ doc.3.3))",
            "(\\$ (shape symbol))",
            "(doc.3.3 (token x doc.3.4))",
            "(x (shape word))",
        ]
    );
    let kept = import(
        Format::Text,
        "Да\n",
        &Options {
            keep_case: true,
            namespace: Some("t".to_owned()),
            ..Options::named("doc")
        },
    )
    .unwrap();
    let links: Vec<String> = kept.links.iter().map(|(_, d)| d.to_string()).collect();
    assert_eq!(
        links,
        [
            "(t.1 (begins t.1.0))",
            "(t.1 (ends t.1.1))",
            "(t.1.0 (token Да t.1.1))",
            "(Да (shape word))",
        ]
    );
}

#[test]
fn combining_marks_stay_in_their_word() {
    // `café` with the accent written apart (U+0301), Hindi with vowel
    // signs and a virama, and pointed Hebrew: every mark is a category M
    // character, which is not alphanumeric, and none may split a word.
    assert_eq!(
        tokens("Cafe\u{301} \u{939}\u{93f}\u{928}\u{94d}\u{926}\u{940} \u{5e9}\u{5c1}\u{5b8}\u{5dc}\u{5d5}\u{5b9}\u{5dd}."),
        [
            "Cafe\u{301}",
            "\u{939}\u{93f}\u{928}\u{94d}\u{926}\u{940}",
            "\u{5e9}\u{5c1}\u{5b8}\u{5dc}\u{5d5}\u{5b9}\u{5dd}",
            ".",
        ]
    );
    // A mark after an apostrophe, a hyphen or a digit is still inside.
    assert_eq!(
        tokens("l'e\u{301}te\u{301} well-e\u{301} 3.1\u{301}4"),
        ["l'e\u{301}te\u{301}", "well-e\u{301}", "3.1\u{301}4"]
    );
    // A mark with nothing before it is a symbol by itself.
    assert_eq!(tokens(" \u{301}a"), ["\u{301}", "a"]);
    let imported = import(
        Format::Text,
        "cafe\u{301} au lait\n",
        &Options::named("doc"),
    )
    .unwrap();
    let links: Vec<String> = imported.links.iter().map(|(_, d)| d.to_string()).collect();
    assert!(
        links.contains(&"(doc.1 (ends doc.1.3))".to_owned()),
        "{links:?}"
    );
}
