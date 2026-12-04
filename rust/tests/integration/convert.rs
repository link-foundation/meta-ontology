//! Converting between formats (`kernel export`), replacing the table of
//! prefixes (`--prefix-table`) and parsing text with a grammar written as
//! rules (`--format text` and `networks/grammar`), on the command line.

use super::kernel_cli::{kernel, stderr, stdout, write_temp};

const SCHEMA: &str = "rust/tests/fixtures/ontologies/schema.ttl";
const TEXT: &str = "text=rust/tests/fixtures/ontologies/text.txt";
const PARSER: &str = "parser=networks/grammar/parser.lino";
const ENGLISH: &str = "en=networks/grammar/en.lino";

/// The links of a network as `kernel hash --mode named` sees them.
fn hash(network: &str) -> String {
    let out = kernel(&["hash", "--mode", "named", "-n", network]);
    assert!(out.status.success(), "{}", stderr(&out));
    stdout(&out)
}

#[test]
fn formats_names_what_export_writes() {
    let out = kernel(&["formats"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("export writes: ntriples, nquads, turtle, jsonld"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn an_export_converts_and_reads_back_as_the_same_links() {
    let original = hash(&format!("schema={SCHEMA}"));
    for (format, extension) in [
        ("ntriples", "nt"),
        ("nquads", "nq"),
        ("turtle", "ttl"),
        ("jsonld", "jsonld"),
    ] {
        let out = kernel(&[
            "export",
            "--format",
            format,
            "--context",
            "schema",
            "-n",
            SCHEMA,
        ]);
        assert!(out.status.success(), "{format}: {}", stderr(&out));
        assert!(
            stderr(&out).contains(&format!(
                "exported schema ({format}): 16 triples, 4 of them"
            )),
            "{}",
            stderr(&out)
        );
        let path = write_temp(&format!("schema.{extension}"), &stdout(&out));
        let back = hash(&format!("schema={}", path.display()));
        assert_eq!(back, original, "{format}:\n{}", stdout(&out));
    }
}

#[test]
fn an_export_writes_rules_whole_and_they_still_derive() {
    let lino = "zoo: context zoo\n\
        zoo.inherits: rule (and ($x (zoo.is $y)) ($y (zoo.is $z))) ($x (zoo.is $z))\n\
        (zoo.Cat (zoo.is zoo.Mammal))\n\
        (zoo.Mammal (zoo.is zoo.Animal))\n";
    let source = write_temp("zoo.lino", lino);
    let out = kernel(&[
        "export",
        "--format",
        "turtle",
        "-n",
        &format!("zoo={}", source.display()),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("2 of them links written whole"),
        "{}",
        stderr(&out)
    );
    let turtle = write_temp("zoo.ttl", &stdout(&out));
    let proof = kernel(&[
        "prove",
        "zoo.Cat (zoo.is zoo.Animal)",
        "-n",
        &format!("zoo={}", turtle.display()),
    ]);
    assert!(
        stdout(&proof).starts_with("proven"),
        "{}\n{}",
        stdout(&proof),
        stdout(&out)
    );
    assert_eq!(
        hash(&format!("zoo={}", turtle.display())),
        hash(&format!("zoo={}", source.display()))
    );
}

#[test]
fn an_export_refuses_a_format_it_does_not_write() {
    for format in ["kif", "text", "nope"] {
        let out = kernel(&["export", "--format", format, "-n", SCHEMA]);
        assert!(!out.status.success(), "{format}");
        assert!(stderr(&out).contains(format), "{}", stderr(&out));
    }
}

#[test]
fn a_prefix_table_replaces_the_built_in_one() {
    let table = write_temp(
        "prefixes.lino",
        "s\n  namespace 'https://schema.org/'\nr: namespace 'http://www.w3.org/2000/01/rdf-schema#'\n",
    );
    let out = kernel(&[
        "import",
        SCHEMA,
        "--prefix-table",
        &table.display().to_string(),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let lino = stdout(&out);
    assert!(lino.contains("s.Person"), "{lino}");
    assert!(lino.contains("r.subClassOf s.Thing"), "{lino}");
    assert!(!lino.contains("schema.Person"), "{lino}");
    // The prefixes it used are written as the table writes them.
    assert!(lino.contains("namespace 'https://schema.org/'"), "{lino}");

    // A caller's prefix still wins over the table.
    let out = kernel(&[
        "import",
        SCHEMA,
        "--prefix-table",
        &table.display().to_string(),
        "--prefix",
        "sdo=https://schema.org/",
    ]);
    assert!(stdout(&out).contains("sdo.Person"), "{}", stdout(&out));

    let empty = write_temp("empty.lino", "a: b c\n");
    let out = kernel(&[
        "import",
        SCHEMA,
        "--prefix-table",
        &empty.display().to_string(),
    ]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("no prefix"), "{}", stderr(&out));
    let out = kernel(&["import", SCHEMA, "--prefix-table", "no/such/table.lino"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("--prefix-table"), "{}", stderr(&out));
}

#[test]
fn text_is_read_into_tokens_between_positions() {
    let out = kernel(&["import", "--format", "text", "--context", "t", "-"]);
    // No text on standard input: the import of nothing is nothing.
    assert!(out.status.success(), "{}", stderr(&out));

    let out = kernel(&[
        "import",
        "rust/tests/fixtures/ontologies/text.txt",
        "--context",
        "t",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let lino = stdout(&out);
    assert!(
        lino.contains("t.1.0\n  token john t.1.1\n  surface John\n"),
        "{lino}"
    );
    assert!(lino.contains("john\n  shape word\n"), "{lino}");
    let kept = kernel(&[
        "import",
        "rust/tests/fixtures/ontologies/text.txt",
        "--context",
        "t",
        "--keep-case",
    ]);
    let kept = stdout(&kept);
    assert!(kept.contains("t.1.0\n  token John t.1.1\n"), "{kept}");
    assert!(!kept.contains("surface"), "{kept}");
}

#[test]
fn every_line_of_a_text_parses_and_an_ambiguous_one_twice() {
    let out = kernel(&[
        "entails",
        "($s (begins $i)) ($s (parse $t))",
        "-n",
        PARSER,
        ENGLISH,
        TEXT,
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).starts_with("proven"), "{}", stdout(&out));

    // Two parses of the first line (who has the telescope), one of the
    // second.
    let out = kernel(&["derive", "-n", PARSER, ENGLISH, TEXT]);
    assert!(out.status.success(), "{}", stderr(&out));
    let derived = stdout(&out);
    assert_eq!(
        derived.matches("parse (english.sentence").count(),
        3,
        "{derived}"
    );

    // Without the grammar, nothing parses: the parser is only rules.
    let out = kernel(&[
        "entails",
        "($s (begins $i)) ($s (parse $t))",
        "-n",
        PARSER,
        TEXT,
    ]);
    assert!(!stdout(&out).starts_with("proven"), "{}", stdout(&out));
}
