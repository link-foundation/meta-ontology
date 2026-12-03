//! Experiment for issue 11: which of the limits the ecosystem audit records
//! for `links-notation` hold for the version this crate builds with?
//!
//! Each case is a short document and the claim it tests. The output says
//! what the parser returned, so the audit and the kernel's comments can
//! quote a measurement instead of a memory.
//!
//! Run with `cargo run --example lino_parser_limits`.

use std::fmt::Write as _;

use links_notation::{parse_lino_to_links, LiNo};

fn show(node: &LiNo<String>, out: &mut String) {
    match node {
        LiNo::Ref(r) => {
            let _ = write!(out, "{r:?}");
        }
        LiNo::Link { id, values } => {
            out.push('(');
            if let Some(id) = id {
                let _ = write!(out, "{id:?}: ");
            }
            for (k, v) in values.iter().enumerate() {
                if k > 0 {
                    out.push(' ');
                }
                show(v, out);
            }
            out.push(')');
        }
    }
}

fn main() {
    let cases: &[(&str, &str)] = &[
        ("two statements", "a: b a\nc: d c\n"),
        ("a blank line between statements", "a: b a\n\nc: d c\n"),
        ("two blank lines between statements", "a: b a\n\n\nc: d c\n"),
        ("a blank line with spaces", "a: b a\n  \nc: d c\n"),
        ("a blank line at the start", "\na: b a\n"),
        ("blank lines at the end", "a: b a\n\n\n"),
        (
            "a blank line inside an indented definition",
            "x:\n  and\n    a x\n\n    b x\n",
        ),
        (
            "a colon inside a reference",
            "owl:Class: rdfs:Class owl:Class\n",
        ),
        ("a colon inside a reference, as a value", "a: owl:Class a\n"),
        (
            "a quoted reference with a colon",
            "'owl:Class': b 'owl:Class'\n",
        ),
        ("a line that starts with a hash", "# a comment\na: b a\n"),
        (
            "a line that starts with two slashes",
            "// a comment\na: b a\n",
        ),
        ("a hash after a statement", "a: b a # a comment\n"),
        ("a hash inside a reference", "a: b#c a\n"),
        ("a hash at the start of a reference", "a: #b a\n"),
        ("a hash at the start of a quoted reference", "a: '#b' a\n"),
        ("a hash inside a quoted reference", "a: 'b # c' a\n"),
        ("a hash at the start of an id", "#x: b #x\n"),
        ("a hash inside an id", "a#b: c a#b\n"),
        ("a hash in parentheses", "a: (# y) z\n"),
        (
            "comments inside an indented definition",
            "x:\n  and\n    a x # why\n    # a whole line\n    b x\n",
        ),
        ("a compound id", "(a b): c d\n"),
        ("a compound id in parentheses", "((a b): c d)\n"),
        ("a quoted id with a space", "'a b': c d\n"),
        ("an id with nothing after it", "a:\n"),
        ("an empty link", "()\n"),
        ("a multi-line parenthesised group", "a: (b\n  c)\n"),
        ("windows line ends", "a: b a\r\nc: d c\r\n"),
        ("a tab as indentation", "x:\n\tand\n\t\ta x\n\t\tb x\n"),
    ];
    let mut out = String::new();
    for (claim, text) in cases {
        let _ = writeln!(out, "## {claim}\n  text: {text:?}");
        match parse_lino_to_links(text) {
            Ok(nodes) => {
                let _ = write!(out, "  ok, {} top-level:", nodes.len());
                for node in &nodes {
                    out.push(' ');
                    show(node, &mut out);
                }
                out.push('\n');
            }
            Err(e) => {
                let _ = writeln!(out, "  error: {e}");
            }
        }
    }
    print!("{out}");
}
