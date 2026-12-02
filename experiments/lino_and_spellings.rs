//! Experiment for PR 12 feedback: how does `links-notation` parse the
//! alternative spellings of a multi-statement definition?
//!
//! Run with `cargo run --example lino_and_spellings`.

use std::fmt::Write as _;

use links_notation::{parse_lino_to_links, LiNo};

fn show(node: &LiNo<String>, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    match node {
        LiNo::Ref(r) => {
            let _ = writeln!(out, "{pad}Ref({r})");
        }
        LiNo::Link { id, values } => {
            let _ = writeln!(out, "{pad}Link id={id:?} [{}]", values.len());
            for v in values {
                show(v, depth + 1, out);
            }
        }
    }
}

fn main() {
    let cases: &[(&str, &str)] = &[
        (
            "indented and",
            "owl.DataRange:\n  and\n    rdfs.Class owl.DataRange\n    rdfs.subClassOf rdfs.Datatype\n",
        ),
        (
            "indented and, three members",
            "x:\n  and\n    a x\n    b c\n    d e\n",
        ),
        (
            "indented and with a nested member",
            "r:\n  and\n    rule r\n    (($x: $c $x) ($c: $d $c)) ($x: $d $x)\n",
        ),
        (
            "duplet form",
            "owl.DataRange: and ((rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype))\n",
        ),
        (
            "prefix form",
            "owl.DataRange: and (rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype)\n",
        ),
        (
            "triplet (infix) form",
            "owl.DataRange: (rdfs.Class owl.DataRange) and (rdfs.subClassOf rdfs.Datatype)\n",
        ),
        (
            "nested anonymous parent",
            "owl.DataRange: rdfs.Class owl.DataRange\n  rdfs.Datatype owl.DataRange\n",
        ),
        (
            "definition followed by anonymous link",
            "owl.DataRange: rdfs.Class owl.DataRange\nrdfs.Datatype owl.DataRange\n",
        ),
        (
            "id with indented children only",
            "owl.DataRange:\n  rdfs.Class owl.DataRange\n  rdfs.subClassOf rdfs.Datatype\n",
        ),
        ("trailing space after colon", "x: \n  and\n    a x\n    b c\n"),
        ("single indented child", "x:\n  a x\n"),
        ("child with id", "x:\n  and\n    (y: a b)\n    c d\n"),
        ("single-word children", "x:\n  and\n    a\n    b\n"),
        (
            "conformance style with ids",
            "case: name\n  given: k\n    a: a a\n    b:\n      and\n        c b\n        d e\n  expect: (count) 1\n",
        ),
        (
            "conformance style without ids",
            "case name\n  given k\n    a: a a\n    b:\n      and\n        c b\n        d e\n  expect (count) 1\n  expect (contains (a: a a)) true\n",
        ),
        (
            "member spellings",
            "x:\n  and\n    a b\n    (a b)\n    ((a b))\n    (y: a b)\n    y: a b\n    a\n    (a)\n",
        ),
        (
            "indented or",
            "x:\n  or\n    a x\n    b x\n",
        ),
        ("infix or", "x: (a x) or (b x)\n"),
        (
            "and nested in and",
            "x:\n  and\n    a x\n    or\n      b x\n      c x\n",
        ),
        (
            "multi-line parenthesised group",
            "(link\n  (label Link)\n  (origin lino))\n",
        ),
        ("colon inside a name", "a:b: c\n"),
    ];
    for (name, text) in cases {
        println!("=== {name}\n{text}---");
        match parse_lino_to_links(text) {
            Ok(nodes) => {
                let mut out = String::new();
                for n in &nodes {
                    show(n, 0, &mut out);
                }
                print!("{out}");
            }
            Err(e) => println!("ERROR: {e}"),
        }
        println!();
    }
}
