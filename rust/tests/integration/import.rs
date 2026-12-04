//! Foreign ontologies read through the command line: every format the
//! importers know has a small document under `rust/tests/fixtures/ontologies`,
//! and together they tell one story that no single one of them tells.

use std::io::Write as _;
use std::process::{Command, Stdio};

use meta_ontology::import::{import, Format, Options};
use meta_ontology::kernel::network::lint;
use meta_ontology::kernel::Network;

use super::kernel_cli::{kernel, stderr, stdout, write_temp};

const DIR: &str = "rust/tests/fixtures/ontologies";

/// Every fixture, with the format its name tells and the links it holds.
const FIXTURES: [(&str, &str, usize); 11] = [
    ("schema.ttl", "turtle", 16),
    ("schema.nt", "ntriples", 16),
    ("schema.nq", "nquads", 16),
    ("schema.rdf", "rdfxml", 16),
    ("schema.jsonld", "jsonld", 16),
    ("dbpedia.nt", "ntriples", 14),
    ("sumo.kif", "kif", 9),
    ("Q42.json", "wikidata", 13),
    ("conceptnet.csv", "conceptnet", 5),
    ("framenet/Abandonment.xml", "framenet", 21),
    ("text.txt", "text", 32),
];

/// The fixtures as inputs of one merge, each under the name of its source.
const SOURCES: [&str; 7] = [
    "schema=rust/tests/fixtures/ontologies/schema.ttl",
    "dbpedia=rust/tests/fixtures/ontologies/dbpedia.nt",
    "sumo=rust/tests/fixtures/ontologies/sumo.kif",
    "wikidata=rust/tests/fixtures/ontologies/Q42.json",
    "conceptnet=rust/tests/fixtures/ontologies/conceptnet.csv",
    "framenet=rust/tests/fixtures/ontologies/framenet",
    "alignments=networks/alignments",
];

fn fixture(name: &str) -> String {
    format!("{DIR}/{name}")
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

/// `kernel <args>` with `input` on its standard input.
fn piped(args: &[&str], input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_meta-ontology"))
        .arg("kernel")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run kernel command");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write stdin");
    child.wait_with_output().expect("kernel command ends")
}

#[test]
fn formats_lists_every_reader() {
    let out = kernel(&["formats"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let listed = stdout(&out);
    let listed: Vec<&str> = listed.lines().collect();
    assert_eq!(
        listed,
        [
            "ntriples",
            "nquads",
            "turtle",
            "rdfxml",
            "jsonld",
            "kif",
            "wikidata",
            "conceptnet",
            "framenet",
            "text"
        ]
    );
    for (_, format, _) in FIXTURES {
        assert!(listed.contains(&format), "{format} has no fixture reader");
    }
    for format in listed {
        assert!(
            FIXTURES.iter().any(|(_, f, _)| *f == format),
            "{format} has no fixture"
        );
    }
}

/// Each document is read by the reader its name tells, into text that
/// states every name once, reads back to the same links and comes out the
/// same on a second reading.
#[test]
fn every_fixture_imports_into_notation_that_reads_back() {
    for (name, format, links) in FIXTURES {
        let path = fixture(name);
        let out = kernel(&["import", &path]);
        assert!(out.status.success(), "{name}: {}", stderr(&out));
        let said = stderr(&out);
        let stem = std::path::Path::new(name)
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("stem");
        assert!(
            first_line(&said)
                .starts_with(&format!("imported {stem} ({format}): {links} links from ")),
            "{name}: {said}"
        );
        let text = stdout(&out);
        assert!(lint(name, &text).expect("parses").is_empty(), "{name}");
        let net = Network::from_lino(stem, &text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(net.len(), links, "{name}");
        assert_eq!(
            net.to_lino(),
            text,
            "{name}: the import is already canonical"
        );
        assert_eq!(stdout(&kernel(&["import", &path])), text, "{name}");
    }
}

/// The command line and the library are one reader.
#[test]
fn the_library_reads_what_the_command_line_reads() {
    for (name, format, links) in FIXTURES {
        let text = std::fs::read_to_string(fixture(name)).expect("read fixture");
        let format = Format::from_name(format).expect("known format");
        let stem = std::path::Path::new(name)
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("stem");
        let imported = import(format, &text, &Options::named(stem)).expect("imports");
        assert_eq!(imported.links.len(), links, "{name}");
        assert_eq!(
            imported.to_lino(),
            stdout(&kernel(&["import", &fixture(name)])),
            "{name}"
        );
    }
}

/// One vocabulary in the five serialisations it is published in is one
/// network: the hash that reads names is the same for all of them.
#[test]
fn five_serialisations_of_one_vocabulary_hash_alike() {
    let hash = |name: &str| {
        let input = format!("schema={}", fixture(name));
        let out = kernel(&["hash", "--mode", "named", "--network", &input]);
        assert!(out.status.success(), "{name}: {}", stderr(&out));
        first_line(&stdout(&out)).to_owned()
    };
    let turtle = hash("schema.ttl");
    assert_eq!(turtle.len(), 64);
    for name in ["schema.nt", "schema.nq", "schema.rdf", "schema.jsonld"] {
        assert_eq!(hash(name), turtle, "{name}");
    }
    assert_ne!(hash("dbpedia.nt"), turtle);
}

#[test]
fn foreign_ontologies_merge_into_one_network_with_provenance() {
    let mut args = vec!["merge"];
    args.extend(SOURCES);
    let out = kernel(&args);
    assert!(out.status.success(), "{}", stderr(&out));
    let said = stderr(&out);
    for line in [
        "imported schema (turtle): 16 links from 12 statements",
        "imported dbpedia (ntriples): 14 links from 8 statements",
        "imported sumo (kif): 9 links from 7 statements",
        "imported wikidata (wikidata): 13 links from 6 statements",
        "imported conceptnet (conceptnet): 5 links from 3 statements",
        "imported framenet.Abandonment (framenet): 21 links from 18 statements",
        "merged 179 facts, 0 conflicts, 0 isolated",
    ] {
        assert!(
            said.lines().any(|l| l == line),
            "missing `{line}` in:\n{said}"
        );
    }
    let merged = stdout(&out);
    assert_eq!(lint("merged", &merged).expect("parses"), []);
    for line in [
        // A statement of each ontology, in the words of that ontology,
        // described under the name it is about.
        "schema.Person",
        "  rdfs.subClassOf schema.Thing",
        "sumo.Hominid",
        "  sumo.subclass sumo.Primate",
        "  wdt.P31 wd.Q5",
        "  cn.r/IsA cn.c/en/primate",
        "  framenet.Inheritance framenet.frame/Intentionally_affect",
        // Where each of them came from stands under the statement…
        "    provenance schema",
        "    provenance dbpedia",
        "    provenance sumo",
        "    provenance wikidata",
        "    provenance conceptnet",
        "    provenance framenet.Abandonment",
        "    provenance alignments.upper",
        // …also under one that is not a property of a single name.
        "(kif.=> (sumo.instance ?PERSON sumo.Human) (sumo.instance ?PERSON sumo.Hominid))",
        "  provenance sumo",
        // A definition two documents state is stated once, and its
        // provenance mentions the link itself, once for each of them.
        "wd: namespace 'http://www.wikidata.org/entity/'",
        "((wd: namespace 'http://www.wikidata.org/entity/')) (provenance dbpedia)",
        "((wd: namespace 'http://www.wikidata.org/entity/')) (provenance wikidata)",
        "((alignments.instance: rule (and ($x (rdf.type $c)) ($c (rdfs.subClassOf $d))) ($x (rdf.type $d)))) (provenance alignments.upper)",
    ] {
        assert!(merged.lines().any(|l| l == line), "missing `{line}`");
    }
    // A statement and where it came from stand together.
    for block in [
        "sumo.Hominid\n  sumo.subclass sumo.Primate\n    provenance sumo\n",
        "wd.Q42\n  rdf.type wikibase.Item\n    provenance wikidata\n",
        "  wdt.P31 wd.Q5\n    provenance wikidata\n",
        "wdt.P31\n  rdfs.subPropertyOf rdf.type\n    provenance alignments.upper\n",
        "  owl.equivalentClass wd.Q5\n    provenance dbpedia\n",
    ] {
        assert!(merged.contains(block), "missing:\n{block}");
    }
    assert_eq!(stdout(&kernel(&args)), merged, "the merge is deterministic");

    // The merged text is a network like any other.
    let file = write_temp("merged.lino", &merged);
    let file = file.to_str().expect("utf-8 path");
    let out = kernel(&["prove", "wd.Q42 (rdf.type sumo.Entity)", "--network", file]);
    assert_eq!(first_line(&stdout(&out)), "proven (derived)");
}

/// A Wikidata item is an instance of a SUMO class: Wikidata states the
/// item, `DBpedia` maps its class and places it under `owl:Thing`, and the
/// alignment network joins the top classes. No one document says it.
#[test]
fn a_statement_follows_across_ontologies_that_were_written_apart() {
    let prove = |goal: &str, sources: &[&str]| {
        let mut args = vec!["prove", goal, "--network"];
        args.extend(sources);
        let out = kernel(&args);
        let verdict = stdout(&out);
        // An open question is an answer too: it ends with 2, not with 0.
        let open = first_line(&verdict).starts_with("unknown");
        assert_eq!(
            out.status.code(),
            Some(if open { 2 } else { 0 }),
            "{goal}: {}",
            stderr(&out)
        );
        verdict
    };
    let proof = prove("wd.Q42 (rdf.type sumo.Entity)", &SOURCES);
    assert_eq!(first_line(&proof), "proven (derived)");
    for step in [
        "  (wd.Q42 (rdf.type wd.Q5)) by alignments.sub-property from (wdt.P31 (rdfs.subPropertyOf rdf.type)) (wd.Q42 (wdt.P31 wd.Q5))",
        "  (wd.Q5 (rdfs.subClassOf dbo.Person)) by alignments.equivalent-class from (dbo.Person (owl.equivalentClass wd.Q5))",
        "  (owl.Thing (rdfs.subClassOf sumo.Entity)) by alignments.equivalent-class from (owl.Thing (owl.equivalentClass sumo.Entity))",
    ] {
        assert!(proof.lines().any(|l| l == step), "missing `{step}` in:\n{proof}");
    }
    for goal in [
        "wd.Q42 (rdf.type schema.Person)",
        "wd.Q42 (rdf.type schema.Thing)",
        "sumo.Human (rdfs.subClassOf schema.Thing)",
        "framenet.frame/Abandonment (rdfs.subClassOf framenet.frame/Intentionally_affect)",
    ] {
        assert_eq!(
            first_line(&prove(goal, &SOURCES)),
            "proven (derived)",
            "{goal}"
        );
    }
    // What does not follow stays open, and says why.
    assert_eq!(
        first_line(&prove("wd.Q42 (rdf.type sumo.Human)", &SOURCES)),
        "unknown (not-derivable-within-axioms)"
    );
    // Without the alignments the ontologies do not meet.
    let apart = &SOURCES[..SOURCES.len() - 1];
    assert_eq!(
        first_line(&prove("wd.Q42 (rdf.type sumo.Entity)", apart)),
        "unknown (not-derivable-within-axioms)"
    );
    // What Wikidata states is still there to be read.
    let stated = prove("wd.Q42 (wdt.P31 wd.Q5)", apart);
    assert_eq!(
        stated.lines().collect::<Vec<_>>(),
        ["proven (derived)", "  (wd.Q42 (wdt.P31 wd.Q5)) is asserted"]
    );
    // A triple is a description of its subject, not the definition of it:
    // written as a definition, the same words ask another question.
    assert_eq!(
        first_line(&prove("wd.Q42: wdt.P31 wd.Q5", apart)),
        "unknown (not-derivable-within-axioms)"
    );
}

#[test]
fn names_come_from_the_iri_unless_the_caller_says_otherwise() {
    let text = "@prefix ex: <http://example.org/vocab#> .\n\
                @prefix foaf: <http://example.org/not-foaf/> .\n\
                ex:a ex:knows foaf:b .\n";
    let file = write_temp("declared.ttl", text);
    let file = file.to_str().expect("utf-8 path");

    // What a document calls its namespaces does not name anything…
    let out = kernel(&["import", file]);
    assert_eq!(
        stdout(&out),
        "'http://example.org/vocab#a'\n  'http://example.org/vocab#knows' 'http://example.org/not-foaf/b'\n"
    );
    // …and the import says how to shorten the names.
    assert!(
        stderr(&out).contains(
            "names in 2 declared namespaces keep their full IRI; to shorten them: \
             --prefix ex=http://example.org/vocab# --prefix foaf=http://example.org/not-foaf/ \
             (or --declared-prefixes)"
        ),
        "{}",
        stderr(&out)
    );

    // A prefix the caller gives names the namespace, under any context.
    let out = kernel(&[
        "import",
        file,
        "--prefix",
        "ex=http://example.org/vocab#",
        "--context",
        "mine",
    ]);
    assert_eq!(
        stdout(&out),
        "ex.a\n  ex.knows 'http://example.org/not-foaf/b'\nex: namespace 'http://example.org/vocab#'\n"
    );
    assert!(stderr(&out).starts_with("imported mine (turtle): 2 links from 1 statements\n"));

    // The declared prefixes are taken on request; `foaf` is a well-known
    // prefix of another namespace, so the document does not get to use it.
    let out = kernel(&["import", file, "--declared-prefixes"]);
    assert_eq!(
        stdout(&out),
        "ex.a\n  ex.knows 'http://example.org/not-foaf/b'\nex: namespace 'http://example.org/vocab#'\n"
    );
}

#[test]
fn import_options_choose_the_namespace_the_labels_and_the_rules() {
    // KIF symbols have no namespace: it is the context, or the one given.
    let out = kernel(&[
        "import",
        &fixture("sumo.kif"),
        "--context",
        "merge",
        "--namespace",
        "upper",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).contains("upper.Hominid\n  upper.subclass upper.Primate\n"));
    assert!(stderr(&out).starts_with("imported merge (kif): "));

    // An implication is kept as it was written, and is a rule on request.
    let plain = stdout(&kernel(&["import", &fixture("sumo.kif")]));
    let written =
        "(kif.=> (sumo.instance ?PERSON sumo.Human) (sumo.instance ?PERSON sumo.Hominid))\n";
    assert!(plain.contains(written));
    assert!(!plain.contains("rule "));
    let out = kernel(&["import", &fixture("sumo.kif"), "--rules"]);
    let ruled = stdout(&out);
    assert!(ruled.contains(written));
    assert!(ruled.contains(
        ": rule ($PERSON (sumo.instance sumo.Human)) ($PERSON (sumo.instance sumo.Hominid))\n"
    ));
    assert!(stderr(&out).contains("implications that were also written as rules: 1"));
    let theory = write_temp("sumo.lino", &ruled);
    let fact = write_temp("douglas.lino", "wd.Q42\n  sumo.instance sumo.Human\n");
    let out = kernel(&[
        "prove",
        "wd.Q42 (sumo.instance sumo.Hominid)",
        "--network",
        theory.to_str().expect("utf-8 path"),
        fact.to_str().expect("utf-8 path"),
    ]);
    assert_eq!(first_line(&stdout(&out)), "proven (derived)");

    // Labels of one language out of the many a Wikidata item carries.
    let all = stdout(&kernel(&["import", &fixture("Q42.json")]));
    assert!(all.contains("  rdfs.label (@en 'Douglas Adams')\n"));
    assert!(all.contains("  rdfs.label (@ru 'Дуглас Адамс')\n"));
    let russian = stdout(&kernel(&[
        "import",
        &fixture("Q42.json"),
        "--language",
        "ru",
    ]));
    assert!(russian.contains("  rdfs.label (@ru 'Дуглас Адамс')\n"));
    assert!(!russian.contains("@en"));

    // Text that is not one line is kept whole.
    assert!(plain.contains("  sumo.documentation sumo.EnglishLanguage (xsd.string ~1{"));
    let net = Network::from_lino("sumo", &plain).expect("reads back");
    let duplets = net.duplets();
    let mut names = Vec::new();
    for duplet in &duplets {
        duplet.collect_names(&mut names);
    }
    assert!(names.contains(&"A member of the species\nof modern people."));
}

#[test]
fn a_document_on_standard_input_needs_its_format() {
    let text = std::fs::read_to_string(fixture("dbpedia.nt")).expect("read fixture");
    let out = piped(
        &["import", "-", "--format", "ntriples", "--context", "piped"],
        &text,
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        stdout(&kernel(&["import", &fixture("dbpedia.nt")]))
    );
    assert!(stderr(&out).starts_with("imported piped (ntriples): 14 links from 8 statements\n"));

    let out = piped(&["import", "-"], &text);
    assert!(!out.status.success());
    assert_eq!(
        stderr(&out),
        "error: standard input has no file name to tell its format: give --format (`kernel formats` lists them)\n"
    );

    // A document that is not what it claims to be is refused where it fails.
    let out = piped(&["import", "-", "--format", "ntriples"], "<a> <b> .\n");
    assert!(!out.status.success());
    assert_eq!(
        stderr(&out),
        "error: line 1: expected an IRI, a prefixed name or a literal, found `.`\n"
    );
    assert_eq!(stdout(&out), "");
}

/// The JSON API reads a foreign document the way it reads Links Notation:
/// as the text of a network, with its format beside it.
#[test]
fn the_api_reads_foreign_documents() {
    let text = std::fs::read_to_string(fixture("conceptnet.csv")).expect("read fixture");
    let request = serde_json::json!({
        "command": "import",
        "context": "conceptnet",
        "format": "conceptnet",
        "text": text,
    });
    let out = piped(&["api"], &format!("{request}\n"));
    assert!(out.status.success(), "{}", stderr(&out));
    let response: serde_json::Value =
        serde_json::from_str(stdout(&out).trim()).expect("one JSON response");
    assert_eq!(response["ok"], true, "{response}");
    assert_eq!(response["format"], "conceptnet");
    assert_eq!(response["links"], 5);
    assert_eq!(response["statements"], 3);
    assert_eq!(
        response["lino"].as_str().expect("lino"),
        stdout(&kernel(&["import", &fixture("conceptnet.csv")]))
    );

    let out = piped(&["api"], "{\"command\": \"formats\"}\n");
    let response: serde_json::Value =
        serde_json::from_str(stdout(&out).trim()).expect("one JSON response");
    assert_eq!(
        response["formats"].as_array().map(Vec::len),
        Some(10),
        "{response}"
    );
}
