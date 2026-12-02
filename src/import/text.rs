//! Plain text: lines of words, read into the positions between them so that
//! a grammar written as rules can parse them.
//!
//! Every line that is not blank is one segment to parse: a sentence of a
//! natural language, a formula of a formal one. Line `n` of an import whose
//! namespace is `doc` is the name `doc.n`; the positions between its tokens
//! are `doc.n.0`, `doc.n.1`, ... and each token is one link from the
//! position before it to the position after it:
//!
//! ```text
//! doc.1
//!   begins doc.1.0
//!   ends doc.1.3
//! doc.1.0
//!   token the doc.1.1
//!   surface The
//! doc.1.1
//!   token cat doc.1.2
//! doc.1.2
//!   token sleeps doc.1.3
//! the
//!   shape word
//! ```
//!
//! A token is a run of letters and digits, with an apostrophe, a hyphen or
//! an underscore inside it (`don't`, `well-known`), or with a point or a
//! comma between digits (`3.14`); any other character that is not a space
//! is a token by itself (`(`, `+`, `.`). A token is a `word` when it has a
//! letter, a `numeral` when it has only digits, points and commas, and a
//! `symbol` otherwise: its shape is described once, so that a grammar can
//! give a category to every numeral at once. A word is written in lower
//! case, and the text as it was written is kept as the `surface` of its
//! position, unless the import keeps the case ([`super::Options::keep_case`]).
//! A token that starts with `$` or `\` is written with a leading `\`, as
//! every lexical form is (it would read as a pattern variable otherwise).
//!
//! The words `token`, `begins`, `ends`, `surface`, `shape`, `word`, `numeral`
//! and `symbol` are those the chart parser of `networks/grammar/parser.lino`
//! is written with; that parser is rules, so another one can read the same
//! links with other words.

use super::names::{lexical_name, Sink};
use super::Options;
use crate::kernel::Term;

/// The shape of a token.
fn shape(token: &str) -> &'static str {
    if token.chars().any(char::is_alphabetic) {
        "word"
    } else if token.chars().any(char::is_numeric) {
        "numeral"
    } else {
        "symbol"
    }
}

/// The tokens of one line.
fn tokens(line: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let (start, c) = chars[at];
        if c.is_whitespace() {
            at += 1;
            continue;
        }
        let mut end = at + 1;
        if c.is_alphanumeric() {
            while end < chars.len() {
                let here = chars[end].1;
                let next_alphanumeric =
                    chars.get(end + 1).is_some_and(|(_, n)| n.is_alphanumeric());
                let inside = matches!(here, '\'' | '\u{2019}' | '-' | '_') && next_alphanumeric;
                let between_digits = matches!(here, '.' | ',')
                    && chars[end - 1].1.is_numeric()
                    && chars.get(end + 1).is_some_and(|(_, n)| n.is_numeric());
                if here.is_alphanumeric() || inside || between_digits {
                    end += 1;
                } else {
                    break;
                }
            }
        }
        let stop = chars.get(end).map_or(line.len(), |(i, _)| *i);
        out.push(&line[start..stop]);
        at = end;
    }
    out
}

fn name(text: String) -> Term {
    Term::name(text)
}

fn describe(sink: &mut Sink, subject: Term, word: &str, object: Term) {
    sink.link(Term::pair(subject, Term::pair(Term::name(word), object)).to_duplet());
}

/// Read plain text into `sink`.
pub fn read(text: &str, options: &Options, sink: &mut Sink) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let prefix = options.namespace.as_deref().unwrap_or(&options.context);
    for (at, line) in text.lines().enumerate() {
        let written = tokens(line);
        if written.is_empty() {
            continue;
        }
        let segment = format!("{prefix}.{}", at + 1);
        let position = |i: usize| name(format!("{segment}.{i}"));
        describe(sink, name(segment.clone()), "begins", position(0));
        describe(sink, name(segment.clone()), "ends", position(written.len()));
        for (i, token) in written.into_iter().enumerate() {
            let word = if options.keep_case {
                token.to_owned()
            } else {
                token.to_lowercase()
            };
            let word_term = lexical_name(&word);
            // `(token w q)` is `((token w) q)`: n-ary links nest to the left.
            sink.link(
                Term::pair(
                    position(i),
                    Term::pair(
                        Term::pair(Term::name("token"), word_term.clone()),
                        position(i + 1),
                    ),
                )
                .to_duplet(),
            );
            if word != token {
                describe(sink, position(i), "surface", lexical_name(token));
            }
            describe(sink, word_term, "shape", Term::name(shape(&word)));
        }
    }
}

#[cfg(test)]
mod tests {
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
}
