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
//! is a token by itself (`(`, `+`, `.`). The line is read in graphemes, so
//! the combining marks after a letter stay in its word: an accent written
//! apart (`e` and U+0301), the vowel signs and the virama of Devanagari, the
//! points of Hebrew and Arabic. A token is a `word` when it has a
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
use unicode_segmentation::UnicodeSegmentation;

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

/// True when the grapheme `g` starts with a letter or a digit: the marks
/// that follow its first character (an accent written apart, a vowel sign,
/// a virama, the points of Hebrew or Arabic) belong to it.
fn alphanumeric(g: &str) -> bool {
    g.chars().next().is_some_and(char::is_alphanumeric)
}

fn numeric(g: &str) -> bool {
    g.chars().next().is_some_and(char::is_numeric)
}

/// The tokens of one line, read one grapheme (a character with the marks
/// that combine with it) at a time, so that a word written with combining
/// marks is one token.
pub(super) fn tokens(line: &str) -> Vec<&str> {
    let graphemes: Vec<(usize, &str)> = line.grapheme_indices(true).collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < graphemes.len() {
        let (start, g) = graphemes[at];
        if let Some(space) = g.chars().next().filter(|c| c.is_whitespace()) {
            // Marks after a space combine with it: they are a symbol.
            let marks = &g[space.len_utf8()..];
            if !marks.trim_start().is_empty() {
                let skip = start + g.len() - marks.trim_start().len();
                out.push(&line[skip..start + g.len()]);
            }
            at += 1;
            continue;
        }
        let mut end = at + 1;
        if alphanumeric(g) {
            while end < graphemes.len() {
                let here = graphemes[end].1;
                let next = graphemes.get(end + 1).map(|(_, n)| *n);
                let inside =
                    matches!(here, "'" | "\u{2019}" | "-" | "_") && next.is_some_and(alphanumeric);
                let between_digits = matches!(here, "." | ",")
                    && numeric(graphemes[end - 1].1)
                    && next.is_some_and(numeric);
                if alphanumeric(here) || inside || between_digits {
                    end += 1;
                } else {
                    break;
                }
            }
        }
        let stop = graphemes.get(end).map_or(line.len(), |(i, _)| *i);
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
#[path = "../../tests/internal/import/text.rs"]
mod tests;
