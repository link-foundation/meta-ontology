//! Tests of the reader and the writer of Links Notation.

use std::sync::Arc;

use super::super::network::Network;
use super::*;

fn read(text: &str) -> Vec<String> {
    Network::from_lino("t", text)
        .unwrap()
        .facts()
        .iter()
        .map(|f| f.duplet.to_string())
        .collect()
}

fn written(text: &str) -> String {
    Network::from_lino("t", text).unwrap().to_lino()
}

fn rejected(text: &str) -> String {
    Network::from_lino("t", text).unwrap_err().to_string()
}

/// A definition is one link, however it is laid out.
#[test]
fn a_definition_is_one_link_in_every_layout() {
    let one = ["x: a b"];
    assert_eq!(read("x: a b\n"), one);
    assert_eq!(read("x:\n  a b\n"), one);
    assert_eq!(read("x:\n  a\n  b\n"), one);
    assert_eq!(read("x: (a b)\n"), one);
    assert_eq!(read("x: \n  a b\n"), one);
    // A single name is both ends.
    assert_eq!(read("x: a\n"), ["x: a a"]);
    // More than two values nest to the left after the first.
    assert_eq!(read("x: a b c\n"), ["x: a b c"]);
    assert_eq!(read("x:\n  a\n  b\n  c\n"), ["x: a b c"]);
}

/// A description is a link of its own from the described link to the
/// property, whether the link is written in full or by its name.
#[test]
fn a_description_is_a_link_from_the_link_to_its_property() {
    let both = ["x: a x", "(x (b x))", "(x (label a long time))"];
    assert_eq!(read("x: a x\n  b x\n  label a long time\n"), both);
    assert_eq!(read("x: a x\nx\n  b x\n  label a long time\n"), both);
    assert_eq!(read("x: a x\n(x (b x))\nx (label a long time)\n"), both);
    // A property of one word, as in `link` / `property-1`.
    assert_eq!(
        read("link\n  property-1\n  property-2\n"),
        ["(link property-1)", "(link property-2)"]
    );
    // A name alone only refers: it asserts nothing.
    assert_eq!(read("x\n"), Vec::<String>::new());
    assert_eq!(read("x\n  p o\n"), ["(x (p o))"]);
    // A description can be described in turn.
    assert_eq!(
        read("x\n  p\n    o\n    r s\n"),
        ["(x p)", "(x p o)", "(x p (r s))"]
    );
    // A link written in parentheses of its own is mentioned, not described.
    assert_eq!(read("(((y: a b)) c)\n"), ["((y: a b) c)"]);
    assert_eq!(
        read("((set: type set)) (provenance zfc)\n"),
        ["((set: type set) (provenance zfc))"]
    );
    // A compound link that is described is also stated.
    assert_eq!(
        read("(a b)\n  colour red\n"),
        ["(a b)", "(a b (colour red))"]
    );
}

/// The mistake this reading replaces: properties listed as further
/// definitions of the name. The two no longer read alike.
#[test]
fn a_description_is_not_a_second_definition() {
    assert_eq!(
        read("x: a x\nx: b x\n"),
        ["x: a x", "x: b x"],
        "two definitions are still two links; `lint` reports them"
    );
    assert_eq!(read("x: a x\n  b x\n"), ["x: a x", "(x (b x))"]);
    assert_eq!(lint("t", "x: a x\nx: b x\n").unwrap().len(), 1);
    assert_eq!(lint("t", "x: a x\n  b x\n").unwrap(), []);
    assert_eq!(lint("t", "x: a x\nx\n  b x\n").unwrap(), []);
}

/// A rule is defined by what it cannot exist without: its kind, its
/// premises and its conclusions.
#[test]
fn a_definition_may_carry_its_content() {
    let rule = ["r: rule (and ($x (p $c)) ($c (q $d))) ($x (p $d))"];
    let line = "r: rule (and ($x (p $c)) ($c (q $d))) ($x (p $d))\n";
    assert_eq!(read(line), rule);
    assert_eq!(
        read("r:\n  rule\n  and\n    $x (p $c)\n    $c (q $d)\n  $x (p $d)\n"),
        rule
    );
    assert_eq!(written(line), line);
    // A conclusion that is a named link stands on a line as it is.
    assert_eq!(
        read("r:\n  rule\n  $x ($u $x)\n  $x: $u $x\n"),
        ["r: rule ($x ($u $x)) ($x: $u $x)"]
    );
    assert_eq!(
        written("r:\n  rule\n  $x ($u $x)\n  $x: $u $x\n"),
        "r: rule ($x ($u $x)) ($x: $u $x)\n"
    );
}

/// Every spelling of a conjunction reads as one duplet per member.
#[test]
fn every_spelling_of_a_conjunction_reads_alike() {
    let two = ["x: a b", "x: c d"];
    for spelling in [
        "x:\n  and\n    a b\n    c d\n",
        "x: and ((a b) (c d))\n",
        "x: and (a b) (c d)\n",
        "x: (a b) and (c d)\n",
        "x: (and (a b) (c d))\n",
        "x: \n  and\n    a b\n    c d\n",
    ] {
        assert_eq!(read(spelling), two, "{spelling}");
    }
    let three = read("x: (a x) and (b c) and (d e)\n");
    assert_eq!(three, ["x: a x", "x: b c", "x: d e"]);
    assert_eq!(read("x:\n  and\n    a x\n    b c\n    d e\n"), three);
    // Conjunctions nest and flatten: `and` is associative.
    assert_eq!(
        read("x:\n  and\n    a x\n    and\n      b x\n      c x\n"),
        ["x: a x", "x: b x", "x: c x"]
    );
    // Members keep their own shape.
    assert_eq!(
        read("r:\n  and\n    a b c\n    ((not $p))\n    (y: a b)\n"),
        ["r: a b c", "r: not $p", "r: (y: a b) (y: a b)"]
    );
}

/// A disjunction is one link: this is how a union type is defined.
#[test]
fn a_disjunction_stays_one_link() {
    let two = read("x:\n  or\n    a x\n    b x\n");
    // Lists nest to the left, so `((a x) (b x))` prints as `(a x (b x))`.
    assert_eq!(two, ["x: or (a x) (b x)"]);
    assert_eq!(read("x: (a x) or (b x)\n"), two);
    assert_eq!(read("x: or (a x) (b x)\n"), two);
    assert_eq!(read("x: or ((a x) (b x))\n"), two);
    // More alternatives nest to the right, whatever the grouping.
    let three = read("x:\n  or\n    a x\n    b x\n    c x\n");
    assert_eq!(three, ["x: or (a x) (or (b x (c x)))"]);
    assert_eq!(read("x: (a x) or (b x) or (c x)\n"), three);
    assert_eq!(
        read("x:\n  or\n    a x\n    or\n      b x\n      c x\n"),
        three
    );
    // A union type is described like any other link.
    assert_eq!(
        read("x:\n  or\n    a x\n    b x\nx\n  label either\n"),
        ["x: or (a x) (b x)", "(x (label either))"]
    );
    // A conjunction may hold a disjunction.
    assert_eq!(
        read("x:\n  and\n    type x\n    or\n      a x\n      b x\n"),
        ["x: type x", "x: or (a x) (b x)"]
    );
}

#[test]
fn keywords_are_plain_names_everywhere_else() {
    // Plain names after the keyword: an ordinary term.
    assert_eq!(read("c: and $p $q\n"), ["c: and $p $q"]);
    assert_eq!(read("c: (and $p $q)\n"), ["c: and $p $q"]);
    assert_eq!(
        read("and: and and\nor: type or\n"),
        ["and: and and", "or: type or"]
    );
    // The escape: a parenthesised keyword is always a plain name.
    assert_eq!(read("c: (and) ((a b) (c d))\n"), ["c: and (a b) (c d)"]);
    // The duplet spelling with one plain link is an ordinary link too.
    assert_eq!(read("c: and (a b)\n"), ["c: and a b"]);
    // Inside an anonymous link, and after the first value of a definition,
    // nothing is expanded: the premises of a rule stay one term.
    assert_eq!(read("(and (a b) (c d))\n"), ["(and (a b) (c d))"]);
    assert_eq!(
        read("r: rule (and (a b) (c d)) (e f)\n"),
        ["r: rule (and (a b) (c d)) (e f)"]
    );
    // A description is not expanded either.
    assert_eq!(read("x\n  and (a b) (c d)\n"), ["(x (and (a b) (c d)))"]);
}

#[test]
fn malformed_groups_are_explicit_errors() {
    assert!(rejected("x: (a x) and b\n").contains("mixes plain names and links under `and`"));
    assert!(rejected("x:\n  and\n    a x\n").contains("lists a single member under `and`"));
    assert!(rejected("x: (a x) and (b x) or (c x)\n").contains("mixes `and` and `or`"));
    assert!(rejected("x:\n  or\n    a x\n    b\n").contains("under `or`"));
    // A property written after a block would be read as part of the
    // definition; the reader says where a description goes instead.
    let err = rejected("x:\n  or\n    a x\n    b x\n  p o\n");
    assert!(
        err.contains("more values after its `or` group") && err.contains("bare name"),
        "{err}"
    );
}

/// `x:` with nothing after it is not the name `x`: the colon promises a
/// link. The parser drops the colon, so the reader looks at the text.
#[test]
fn a_definition_of_nothing_is_an_explicit_error() {
    for text in [
        "x:\n",
        "(x:)\n",
        "y: a b\nx:\nz: c d\n",
        "x:\n\ny: a b\n",
        "  x:\n  y: a b\n",
        "y: a (x:)\n",
        "p\n  x:\n",
        "'a text'\nx:\n",
    ] {
        let err = rejected(text);
        assert!(err.contains("defines `x` as nothing"), "{text:?}: {err}");
    }
    assert!(rejected("y: a b\n\nx:\n").contains("line 3 defines `x`"));
    // A body on the lines under it, a colon inside a text or inside a word,
    // and a quote inside a word are none of that.
    for text in [
        "x:\n  a b\n",
        "x:\n\n  a b\n",
        "x:\n  a\n  b\n",
        "y: a 'x:'\n",
        "y: a 'two\nx:\nlines'\n",
        "y: a x:b\n",
        "y: don't b\nz: c d\n",
    ] {
        assert!(Network::from_lino("t", text).is_ok(), "{text:?}");
    }
}

/// A comment is not a body, and it does not end one: `x: # note` defines
/// nothing, and a comment line between `x:` and its body is skipped.
#[test]
fn a_comment_is_neither_a_body_nor_the_end_of_one() {
    for text in ["x: # c\n", "x: #\n", "x:\n  # c\n", "x: # c\ny: a b\n"] {
        let err = rejected(text);
        assert!(
            err.contains("line 1 defines `x` as nothing"),
            "{text:?}: {err}"
        );
    }
    for text in [
        "x:\n# c\n  a b\n",
        "x:\n  # c\n\n  # d\n  a b\n",
        "x: # c\n  a b\n",
        "# x:\nx: a b\n",
        "x: a b # c\n",
    ] {
        assert_eq!(read(text), ["x: a b"], "{text:?}");
    }
    // A `#` inside a word, at the start of one, or in a text is no comment.
    assert_eq!(read("x: a #b\n"), ["x: a '#b'"]);
    assert_eq!(read("y: a 'q\n# x:\n'\n").len(), 1);
}

/// A group of links is a definition. Under a bare name the keyword is a
/// property like any other word, so lines under it would describe that
/// property: the colon was forgotten.
#[test]
fn a_group_under_a_bare_name_is_an_explicit_error() {
    for text in ["x\n  and\n    a x\n    b x\n", "x\n  or\n    a x\n"] {
        let err = rejected(text);
        assert!(err.contains("stands under `x:`, with the colon"), "{err}");
    }
    // The word as a property with a value, or alone, is a description.
    assert_eq!(read("x\n  and b\n  or\n"), ["(x (and b))", "(x or)"]);
}

/// Only the indented layout is a forgotten colon. A link to a keyword that
/// is written out, and one with lines under it, read as they stand, and the
/// writer prints text the reader takes back.
#[test]
fn a_described_link_to_a_keyword_is_read_and_written_back() {
    assert_eq!(read("((x and) (p o))\n"), ["(x and (p o))"]);
    assert_eq!(read("(x or) (y z)\n"), ["(x or (y z))"]);
    assert_eq!(read("(x and)\n  p o\n"), ["(x and)", "(x and (p o))"]);
    for text in [
        "(x and)\n(x and (p o))\n",
        "(x or)\n((x or) (p o))\n((x or (p o)) (q r))\n",
    ] {
        let first = written(text);
        assert_eq!(read(&first), read(text), "{first}");
        assert_eq!(written(&first), first);
    }
    assert_eq!(written("(x and)\n(x and (p o))\n"), "(x and)\n  p o\n");
}

/// `x: a or b` reads like a union of two names, and without this guard
/// would be the link from `a` to `(or b)`. A member of a group is a link.
#[test]
fn a_keyword_between_plain_names_is_an_explicit_error() {
    for (text, word) in [
        ("shape: circle or square\n", "or"),
        ("square: rectangle and rhombus\n", "and"),
        ("shape: circle or square or triangle\n", "or"),
    ] {
        let err = rejected(text);
        assert!(
            err.contains(&format!("puts `{word}` between plain names")),
            "{err}"
        );
    }
    // The members written as links are a group; the word in parentheses, or
    // in front of names only, is an ordinary word.
    assert_eq!(
        read("shape: (circle shape) or (square shape)\n"),
        ["shape: or (circle shape) (square shape)"]
    );
    assert_eq!(read("x: a (or b)\n"), ["x: a or b"]);
    assert_eq!(read("c: or a b\n"), ["c: or a b"]);
}

#[test]
fn the_foundation_names_the_keywords() {
    let registry = Network::from_lino(
        "f",
        "ru: foundation ru\n  conjunction и\n  disjunction или\n",
    )
    .unwrap();
    let ru = Arc::new(Foundation::resolve("ru", &registry).unwrap());
    let net = Network::from_lino_in(
        "t",
        "x:\n  и\n    a x\n    b x\ny:\n  или\n    a y\n    b y\nz: (a z) and (b z)\n",
        Arc::clone(&ru),
    )
    .unwrap();
    let lines: Vec<String> = net.facts().iter().map(|f| f.duplet.to_string()).collect();
    assert_eq!(
        lines,
        [
            "x: a x",
            "x: b x",
            "y: или (a y) (b y)",
            // `and` is not a keyword of this foundation.
            "z: (a z) and (b z)"
        ]
    );
    assert_eq!(
        net.to_lino(),
        "x:\n  и\n    a x\n    b x\ny:\n  или\n    a y\n    b y\nz: (a z) and (b z)\n"
    );
    let back = Network::from_lino_in("t", &net.to_lino(), ru).unwrap();
    assert_eq!(back.duplets(), net.duplets());
}

#[test]
fn the_writer_puts_a_description_under_its_link() {
    // The definition first, its descriptions indented under it, wherever
    // they stood in the input.
    assert_eq!(
        written("x\n  p o\ny: c y\nx: a x\nx\n  b x\n"),
        "x: a x\n  p o\n  b x\ny: c y\n"
    );
    // A name that is only described stands bare.
    assert_eq!(written("x (p o)\nx (q r s)\n"), "x\n  p o\n  q r s\n");
    // Under a block the descriptions stand under the bare name.
    assert_eq!(
        written("x:\n  or\n    a x\n    b x\nx\n  p o\n"),
        "x:\n  or\n    a x\n    b x\nx\n  p o\n"
    );
    // A pair of two names is written as it is: `(nat zero)` is a fact about
    // `zero` as much as a property of `nat`.
    assert_eq!(written("nat zero\nx\n  p\n"), "(nat zero)\n(x p)\n");
    // Links about a mentioned link or a compound keep a line of their own.
    assert_eq!(
        written("((set: type set)) (provenance zfc)\n(a b)\n  colour red\n"),
        "((set: type set)) (provenance zfc)\n(a b)\n  colour red\n"
    );
    // What describes a description is indented under that description, to
    // any depth, so `provenance zoo` never reads as a property of `x`.
    for text in [
        "x\n  p o\n    provenance zoo\n    provenance more\n  q r\n",
        "y: a b\n  q r\n    s t\n      u v\n",
    ] {
        assert_eq!(written(text), text);
    }
    assert_eq!(
        written("(x (p o))\n((x (p o)) (provenance zoo))\n"),
        "x\n  p o\n    provenance zoo\n"
    );
    // The same under a fact that is not a property of one name: without
    // the indentation it would read as a third argument of `f`.
    assert_eq!(
        written("(f (a b) (c d))\n(f (a b) (c d) (provenance zoo))\n(nat zero (provenance zoo))\n"),
        "(f (a b) (c d))\n  provenance zoo\n(nat zero (provenance zoo))\n"
    );
    // A mentioned link is written as its definition is, in parentheses.
    assert_eq!(
        written("((r: rule (and (a b) (c d)) (e f))) (provenance zoo)\n"),
        "((r: rule (and (a b) (c d)) (e f))) (provenance zoo)\n"
    );
}

#[test]
fn serialisation_states_every_name_once_and_reads_back() {
    let texts = [
        "child: parent-a child\n  parent-b child\nother: type other\nchild\n  parent-c child\n",
        "child: parent-a child\nchild: parent-b child\nother: type other\nchild: parent-c child\n",
        "r: rule (and ($x ($c $x)) ($c ($d $c))) ($x ($d $x))\n(not (x: y x))\n",
        // Hazards: names spelled like the keywords, in every position.
        "c: and ((a b) (c d))\nc: (and) ((a b) (c d))\nd: (a b) (and (c d))\ne: or ((a b) (c d))\ne: type e\nand: and and\nor: or or\nf: and (a b)\ng: (a b) and\nh: ((a b) and) (c d)\n",
        "x: (a b) (a b)\nx: (y: a b) (y: a b)\nx: (not $p) (not $p)\nx: a a\n",
        "y:\n  or\n    a y\n    b y\n    c y\ny: type y\n",
        "and\n  and (a b) (c d)\n  or\nor (and or)\nx: and or\n  and and\n",
        "x: a b\n  y: c d\n    p o\n(((y: a b)) c)\n((y: a b) c) d\n",
        "x\n  p\n    o\n    r s\n$x (p $y)\n",
    ];
    for text in texts {
        let net = Network::from_lino("t", text).unwrap();
        for lino in [net.to_lino(), net.to_sorted_lino()] {
            assert!(lint("t", &lino).unwrap().is_empty(), "{lino}");
            let back = Network::from_lino("t", &lino).unwrap();
            assert_eq!(back.duplets(), net.duplets(), "{text}\n---\n{lino}");
        }
    }
    assert_eq!(
        written(texts[0]),
        "child: parent-a child\n  parent-b child\n  parent-c child\nother: type other\n"
    );
    assert_eq!(
        written(texts[1]),
        "child:\n  and\n    parent-a child\n    parent-b child\n    parent-c child\nother: type other\n"
    );
    // Disjunctions are written as blocks as well, alone or as a member.
    assert_eq!(
        written(texts[5]),
        "y:\n  and\n    or\n      a y\n      b y\n      c y\n    type y\n"
    );
    assert_eq!(
        written("y: (a y) or (b y)\n"),
        "y:\n  or\n    a y\n    b y\n"
    );
}

/// A link whose first end is itself a list that starts with a keyword can
/// only be built, not typed plainly; the writer escapes the keyword.
#[test]
fn a_keyword_list_in_first_place_is_written_escaped() {
    let list = parse_term("(and) (a b) (c d)").unwrap();
    let mut net = Network::new();
    net.insert(
        Duplet::new(Term::name("x"), list.clone(), list.clone()),
        "t",
    );
    net.insert(Duplet::new(Term::name("y"), list, Term::name("z")), "t");
    let text = net.to_lino();
    let back = Network::from_lino("t", &text).unwrap();
    assert_eq!(back.duplets(), net.duplets(), "{text}");
}

#[test]
fn lint_finds_names_defined_twice_among_siblings() {
    assert_eq!(
        lint("t", "x:\n  and\n    a x\n    b x\ny: a y\n").unwrap(),
        []
    );
    assert_eq!(
        lint("t", "x: a x\ny: a y\nx: b x\nx: c x\n").unwrap(),
        [Redefinition {
            parent: String::new(),
            id: "x".to_owned(),
            count: 3
        }]
    );
    // Nested statements are siblings of each other, not of the top level.
    let nested = lint(
        "t",
        "case c\n  given k\n    x: a x\n    x: b x\n  given l\n    x: a x\nx: z x\n",
    )
    .unwrap();
    assert_eq!(nested.len(), 1);
    assert_eq!(nested[0].id, "x");
    assert_eq!(nested[0].count, 2);
    assert!(nested[0].parent.contains("given k"), "{}", nested[0].parent);
}

/// `lint` reads a statement at a time; it must find what reading the whole
/// document finds, and refuse what it refuses with the same words.
#[test]
fn lint_reads_a_statement_at_a_time_as_the_whole_reader_does() {
    let documents = [
        "x: a x\ny: a y\nx: b x\n",
        // A quote may run over lines: `b: y` is inside it, not a statement.
        "a 'x\nb: y'\nb: z\n",
        "a \"x\nb: y\"\nb: z\nb: w\n",
        "a '''x\nb: y\n'''\nb: z\n",
        // Children, comments and blank lines between them, `\r\n` line ends.
        "x: a x\n  y: b y\n\n  # note\n  y: c y\nx\n  p o\n",
        "x: a x\r\nx: b x\r\n",
        "(x: a\n  b)\nx: c d\n",
        "",
        // What the reader refuses.
        "(a: b c\n",
        "x: a x\n\ty: b y\n",
        "x:\ny: a y\n",
    ];
    for text in documents {
        let whole = parse_document("t", text).map(|nodes| redefinitions(&nodes));
        match (lint("t", text), whole) {
            (Ok(streamed), Ok(whole)) => assert_eq!(streamed, whole, "{text:?}"),
            (Err(streamed), Err(whole)) => {
                assert_eq!(streamed.to_string(), whole.to_string(), "{text:?}");
            }
            (streamed, whole) => panic!("{text:?}: {streamed:?} but {whole:?}"),
        }
    }
    // A statement larger than the stream reader's default buffer (10 MB)
    // is still read as a statement and not left to the whole reader.
    let long = format!("x: a '{}'\nx: b c\n", "z".repeat(11 << 20));
    let mut siblings = Siblings::default();
    stream_siblings(&long, &mut siblings).unwrap();
    assert_eq!(siblings.redefinitions()[0].count, 2);
}

#[test]
fn parse_errors_name_the_context() {
    let err = Network::from_lino("broken", "(a: b c\n").unwrap_err();
    assert!(matches!(err, KernelError::Parse { ref context, .. } if context == "broken"));
}

/// Blank lines and `#` comments may stand anywhere, also between the
/// descriptions of one link, and change nothing that is read.
#[test]
fn blank_lines_and_comments_change_nothing() {
    let plain = read("x: a x\n  b x\n  c d\ny: a y\n");
    let spaced =
        read("# what x is\n\nx: a x\n  b x # the first\n\n  # the second\n  c d\n\n\ny: a y\n");
    assert_eq!(plain, spaced);
    assert_eq!(read("a: b a\r\n\r\n# note\r\nc: d c\r\n").len(), 2);
    assert_eq!(read("\n\n# only a comment\n").len(), 0);
}

/// A name that starts with `#` is written quoted, so that reading it
/// back does not take the line for a comment.
#[test]
fn a_name_that_starts_with_a_hash_survives_writing() {
    let mut net = Network::new();
    for (id, source) in [("#x", "b#c"), ("y", "#"), ("z", "a # b")] {
        let d = Duplet::new(Term::name(id), Term::name(source), Term::name(id));
        net.insert(d, "t");
    }
    let text = net.to_lino();
    let back = Network::from_lino("t", &text).unwrap();
    assert_eq!(back.len(), 3, "{text}");
    assert_eq!(back.to_lino(), text);
    assert!(back.contains(&Duplet::new(
        Term::name("#x"),
        Term::name("b#c"),
        Term::name("#x")
    )));
}

/// The parser does not read a tab as nesting; the kernel says so
/// instead of returning the indented lines as statements of their own.
#[test]
fn tab_indentation_is_an_error() {
    let err = rejected("x: a x\n\tb x\n");
    assert!(err.contains("line 2") && err.contains("tab"), "{err}");
    // A tab between words, or on a line of its own, is plain space.
    assert_eq!(read("a:\tb a\n\t\nc: d c\n").len(), 2);
}
