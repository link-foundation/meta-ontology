//! Experiment for issue 11 (review of pull request 12): what does the Links
//! Notation parser return for a *definition* (`link: ...`) and for a
//! *description* (a name with indented properties and no colon)?
//!
//! The answer decides how the kernel keeps the two apart, so it is measured
//! here instead of being assumed.
//!
//! Run with `cargo run --example lino_definition_and_description`.

use std::fmt::Write as _;

use links_notation::{parse_lino_to_links, LiNo};

fn show(node: &LiNo<String>, out: &mut String) {
    match node {
        LiNo::Ref(r) => {
            let _ = write!(out, "{r}");
        }
        LiNo::Link { id, values } => {
            out.push('(');
            if let Some(id) = id {
                let _ = write!(out, "{id}: ");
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
        ("a definition on one line", "link: source target\n"),
        ("a definition with nothing after the colon", "link:\n"),
        ("a definition with nothing in its parentheses", "(link:)\n"),
        (
            "a definition with its body indented",
            "link:\n  source target\n",
        ),
        (
            "a definition with each end on its own line",
            "link:\n  source\n  target\n",
        ),
        (
            "a description: a name with properties",
            "link\n  property-1\n  property-2\n",
        ),
        (
            "a description whose properties are pairs",
            "link\n  colour red\n  size small\n",
        ),
        (
            "a description whose property has three words",
            "link\n  label a long time\n",
        ),
        (
            "a description nested twice",
            "link\n  colour\n    red\n    dark\n",
        ),
        (
            "a definition, then a separate description",
            "link: source target\nlink\n  colour red\n",
        ),
        (
            "a definition with properties indented under it",
            "link: source target\n  colour red\n  size small\n",
        ),
        (
            "an empty definition with a body and then deeper lines",
            "link:\n  source target\n    colour red\n",
        ),
        ("a name alone", "link\n"),
        ("a description of a compound", "(a b)\n  colour red\n"),
        (
            "a description whose property is a quoted text",
            "link\n  label 'a long time'\n",
        ),
        (
            "a description whose property is a definition",
            "link\n  part: source target\n",
        ),
        ("a description written on one line", "link (colour red)\n"),
        (
            "two descriptions on one line",
            "link (colour red) (size small)\n",
        ),
        (
            "a group under a bare name, its colon forgotten",
            "link\n  and\n    a link\n    b link\n",
        ),
        (
            "the keyword in parentheses under a bare name",
            "link\n  (and)\n",
        ),
        ("a union type on one line", "shape: circle or square\n"),
        (
            "a union type as a block",
            "shape:\n  or\n    circle\n    square\n",
        ),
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
