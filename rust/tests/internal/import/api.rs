use super::*;

const TURTLE: &str = "@prefix ex: <http://example.org/> .\n\
    @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
    ex:Cat rdfs:subClassOf ex:Animal ; rdfs:label \"cat\"@en .\n";

fn run(request: &Value) -> Value {
    let response = run_value(request);
    // Text in, text out gives the same answer.
    let text: Value = serde_json::from_str(&run_json(&request.to_string())).unwrap();
    assert_eq!(text, response);
    response
}

#[test]
fn formal_and_natural_parse_trees_emit_and_reparse_with_the_same_grammar() {
    let parser = include_str!("../../../../networks/grammar/parser.lino");
    let english = include_str!("../../../../networks/grammar/en.lino");
    let arithmetic = include_str!("../../../../networks/grammar/arithmetic.lino");
    let network = json!({"parser": parser, "english": english, "arithmetic": arithmetic});
    let result = run(&json!({
        "command": "parse", "network": network, "context": "document",
        "text": "John saw the man with a telescope.\n\n2+3*4"
    }));
    assert_eq!(result["verdict"], "proven", "{result}");
    assert_eq!(result["complete"], true);
    let lines = result["lines"].as_array().unwrap();
    assert_eq!(lines[0]["segment"], "document.1");
    assert_eq!(lines[1]["segment"], "document.3");
    assert_eq!(lines[0]["readings"].as_array().unwrap().len(), 2);
    assert_eq!(lines[1]["readings"].as_array().unwrap().len(), 1);
    for (line, written) in lines
        .iter()
        .zip(["john saw the man with a telescope .", "2 + 3 * 4"])
    {
        for reading in line["readings"].as_array().unwrap() {
            assert_eq!(reading["verdict"], "proven");
            assert!(reading["trace"]
                .as_array()
                .unwrap()
                .iter()
                .any(|step| { step.as_str().unwrap().contains("by parser.whole") }));
            let emitted = run(&json!({"command": "emit", "tree": reading["tree"]}));
            assert_eq!(emitted["text"], written, "{emitted}");
            let reparsed = run(&json!({
                "command": "parse", "network": network, "text": emitted["text"]
            }));
            assert!(reparsed["lines"][0]["readings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|candidate| candidate["tree"] == reading["tree"]));
        }
    }
}

#[test]
fn parse_distinguishes_closed_world_rejection_from_an_unfinished_closure() {
    let network = json!({
        "parser": include_str!("../../../../networks/grammar/parser.lino"),
        "english": include_str!("../../../../networks/grammar/en.lino"),
    });
    let mut request = json!({"command": "parse", "network": network, "text": "the john."});
    let no_reading = run(&request);
    assert_eq!(no_reading["verdict"], "unknown");
    assert_eq!(no_reading["complete"], true);
    assert_eq!(no_reading["lines"][0]["readings"], json!([]));

    request["foundations"] = json!(concat!(
        include_str!("../../../../networks/foundations/closed-world.lino"),
        "\nlimited: foundation limited\n  extends closed-world\n  max-rounds 1\n",
    ));
    request["foundation"] = json!("closed-world");
    let rejected = run(&request);
    assert_eq!(rejected["verdict"], "refuted");
    assert_eq!(rejected["lines"][0]["segment"], "text.1");

    request["foundation"] = json!("limited");
    let bounded = run(&request);
    assert_eq!(bounded["verdict"], "unknown");
    assert_eq!(bounded["complete"], false);
    assert_eq!(bounded["lines"][0]["reason"], "resource-bound");
}

#[test]
fn parse_rejects_reuse_of_existing_text_positions() {
    let mut request = json!({
        "command": "parse",
        "network": [
            {"name": "parser", "text": include_str!("../../../../networks/grammar/parser.lino")},
            {"name": "english", "text": include_str!("../../../../networks/grammar/en.lino")},
            {"name": "text", "format": "text", "text": "The cat sleeps."}
        ],
        "text": "The dog runs."
    });
    let collision = run(&request);
    assert_eq!(collision["ok"], false, "{collision}");
    assert!(collision["error"].as_str().unwrap().contains("text.1"));

    request["context"] = json!("next");
    let fresh = run(&request);
    assert_eq!(fresh["lines"][0]["segment"], "next.1");
    let readings = fresh["lines"][0]["readings"].as_array().unwrap();
    assert_eq!(readings.len(), 1, "{fresh}");
    let emitted = run(&json!({"command": "emit", "tree": readings[0]["tree"]}));
    assert_eq!(emitted["text"], "the dog runs .");
}

#[test]
fn emission_validates_lexical_leaves_and_preserves_non_ascii_and_escaped_tokens() {
    let tree = "(sentence (word café) (symbol \\$) (symbol \\\\) (symbol .))";
    let emitted = run(&json!({"command": "emit", "tree": tree}));
    assert_eq!(
        emitted["tokens"],
        json!(["café", "$", "\\", "."]),
        "{emitted}"
    );
    for malformed in [
        "(word $variable)",
        "(word 'two tokens')",
        "(word)",
        "(root word (word cat))",
    ] {
        assert_eq!(
            run(&json!({"command": "emit", "tree": malformed}))["ok"],
            false
        );
    }
}

#[test]
fn emission_keeps_a_lexical_bom_when_reimported_at_the_start_of_text() {
    let token = '\u{feff}';
    let network = json!({
        "parser": include_str!("../../../../networks/grammar/parser.lino"),
        "markers": format!("(markers (start marker))\n('{token}' (category marker))"),
    });
    let parsed =
        run(&json!({"command": "parse", "network": network, "text": format!("{token}{token}")}));
    assert_eq!(parsed["verdict"], "proven", "{parsed}");
    let tree = &parsed["lines"][0]["readings"][0]["tree"];
    let emitted = run(&json!({"command": "emit", "tree": tree}));
    assert_eq!(emitted["tokens"], json!([token.to_string()]));
    let reparsed = run(&json!({"command": "parse", "network": network, "text": emitted["text"]}));
    assert_eq!(reparsed["lines"][0]["readings"][0]["tree"], *tree);
}

#[test]
fn rdfs_entailment_survives_a_dataset_round_trip_with_scoped_blank_nodes() {
    let network = json!([
        { "name": "course", "format": "turtle", "text": concat!(
            "@prefix ex: <https://example.org/class/> .\n",
            "@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n",
            "ex:Student rdfs:subClassOf ex:Person .\n",
            "ex:Person rdfs:subClassOf ex:Thing .\n",
            "_:learner a ex:Student .\n",
        ) },
        { "name": "catalog", "format": "turtle", "text": concat!(
            "@prefix ex: <https://example.org/class/> .\n",
            "_:learner a ex:Document .\n",
        ) },
    ]);
    let exported = run(&json!({"command":"export","format":"nquads",
        "context":"course","network":network}));
    assert_eq!(exported["ok"], true, "{exported}");
    let imported = json!([{"name":"course","format":"nquads","text":exported["text"]}]);
    let hash = |network| {
        let result = run(&json!({"command":"hash","mode":"named","network":network}));
        assert_eq!(result["ok"], true, "{result}");
        result["hash"].clone()
    };
    assert_eq!(hash(&network), hash(&imported));

    let mut documents = imported.as_array().unwrap().clone();
    documents.push(json!({"name":"theories.rdf",
        "text":include_str!("../../../../networks/theories/rdf.lino")}));
    let prove = |goal| {
        let result = run(&json!({"command":"prove","network":documents,"goal":goal}));
        assert_eq!(result["ok"], true, "{result}");
        result["verdict"].clone()
    };
    assert_eq!(prove("('https://example.org/class/Student' (rdfs.subClassOf 'https://example.org/class/Thing'))"), "proven");
    assert_eq!(
        prove("(_.course.b.learner (rdf.type 'https://example.org/class/Thing'))"),
        "proven"
    );
    assert_eq!(
        prove("(_.catalog.b.learner (rdf.type 'https://example.org/class/Document'))"),
        "proven"
    );
    assert_eq!(
        prove("(_.catalog.b.learner (rdf.type 'https://example.org/class/Thing'))"),
        "unknown"
    );
}

#[test]
fn a_document_is_imported_by_format_or_by_file_name() {
    let by_format = run(&json!({
        "command": "import", "format": "turtle", "text": TURTLE, "context": "zoo",
    }));
    assert_eq!(by_format["ok"], true, "{by_format}");
    assert_eq!(by_format["format"], "turtle");
    assert_eq!(by_format["context"], "zoo");
    assert_eq!(by_format["statements"], 2);
    assert_eq!(by_format["links"], 3);
    assert_eq!(by_format["notes"], json!([]));
    assert_eq!(by_format["documents"][0]["name"], "zoo");
    assert_eq!(by_format["documents"][0]["text"], by_format["lino"]);
    // What the document calls `ex` is its own abbreviation: the name is
    // the IRI, and the abbreviation is handed back.
    let lino = by_format["lino"].as_str().unwrap();
    assert!(
        lino.contains("rdfs.subClassOf 'http://example.org/Animal'"),
        "{lino}"
    );
    assert_eq!(
        by_format["prefixes"],
        json!({ "rdfs": "http://www.w3.org/2000/01/rdf-schema#" })
    );
    assert_eq!(
        by_format["declared"],
        json!({ "ex": "http://example.org/" })
    );
    // The caller can pass it on, or ask for whatever is declared.
    let passed = run(&json!({
        "command": "import", "format": "turtle", "text": TURTLE, "context": "zoo",
        "prefixes": by_format["declared"],
    }));
    let adopted = run(&json!({
        "command": "import", "format": "turtle", "text": TURTLE, "context": "zoo",
        "declared_prefixes": true,
    }));
    assert_eq!(passed, adopted);
    assert_eq!(adopted["links"], 4);
    assert_eq!(adopted["prefixes"]["ex"], "http://example.org/");
    assert_eq!(adopted["declared"], json!({}));
    let lino = adopted["lino"].as_str().unwrap();
    assert!(lino.contains("rdfs.subClassOf ex.Animal"), "{lino}");

    let mut by_file = run(&json!({
        "command": "import", "file": "data/zoo.TTL", "text": TURTLE, "context": "zoo",
    }));
    assert_eq!(by_file, by_format);
    by_file = run(&json!({ "command": "import", "file": "zoo.doc", "text": TURTLE }));
    assert_eq!(
        by_file["error"],
        "the format of `zoo.doc` cannot be told from its name; give `format`"
    );
}

#[test]
fn what_is_imported_reads_back_as_the_same_links() {
    let imported = run(&json!({ "command": "import", "format": "turtle", "text": TURTLE }));
    let lino = imported["lino"].as_str().unwrap();
    let hash = |text: &str| run(&json!({ "command": "hash", "network": text }))["hash"].clone();
    let again = kernel::Network::from_lino("import", lino)
        .unwrap()
        .to_lino();
    assert_eq!(again, lino);
    assert_eq!(hash(&again), hash(lino));
    let checked = run(&json!({ "command": "lint", "network": lino }));
    assert_eq!(checked["redefinitions"], json!([]), "{checked}");
}

#[test]
fn an_import_is_written_with_the_words_of_the_selected_foundation() {
    let foundations = "de: foundation de\n  conjunction und\n  rule regel\n";
    let kif = "(subclass Human Animal)\n(instance Socrates Human)\n\
               (=> (and (subclass ?C ?D) (instance ?X ?C)) (instance ?X ?D))\n";
    let document = json!({
        "name": "sumo", "format": "kif", "namespace": "sumo", "rules": true, "text": kif,
    });
    let mut request = document.clone();
    request["command"] = json!("import");
    request["foundation"] = json!("de");
    request["foundations"] = json!(foundations);
    let imported = run(&request);
    let lino = imported["lino"].as_str().unwrap();
    // The rule is one link, written with the foundation's words for
    // `rule` and for the conjunction of its premises.
    assert!(
        lino.contains(
            ": regel (und ($C (sumo.subclass $D)) ($X (sumo.instance $C))) ($X (sumo.instance $D))\n"
        ),
        "{lino}"
    );
    // Under that foundation the kernel derives with it; under the core,
    // whose word for a rule is `rule`, the same text holds no rule.
    let goal = "(sumo.Socrates (sumo.instance sumo.Animal))";
    let proven = run(&json!({
        "command": "prove", "goal": goal, "foundation": "de", "foundations": foundations,
        "network": [document],
    }));
    assert_eq!(proven["verdict"], "proven", "{proven}");
    assert_eq!(proven["imports"][0]["links"], imported["links"]);
    let core = run(&json!({ "command": "prove", "goal": goal, "network": lino }));
    assert_eq!(core["verdict"], "unknown", "{core}");
}

#[test]
fn options_are_read_from_the_request() {
    let response = run(&json!({
        "command": "import", "format": "kif", "context": "merge", "namespace": "sumo",
        "text": "(subclass Human Hominid)\n(=> (instance ?X Human) (instance ?X Hominid))\n",
        "rules": true,
    }));
    assert_eq!(response["ok"], true, "{response}");
    let lino = response["lino"].as_str().unwrap();
    assert!(
        lino.starts_with("sumo.Human\n  sumo.subclass sumo.Hominid\n"),
        "{lino}"
    );
    assert!(lino.contains("sumo.rule."), "{lino}");

    let response = run(&json!({
        "command": "import", "format": "turtle",
        "prefixes": { "zoo": "http://example.org/" }, "base": "http://example.org/",
        "text": "<Cat> a <Animal> .",
    }));
    assert_eq!(response["lino"], "zoo.Cat\n  rdf.type zoo.Animal\nrdf: namespace 'http://www.w3.org/1999/02/22-rdf-syntax-ns#'\nzoo: namespace 'http://example.org/'\n");

    for (field, value, error) in [
        ("namespace", json!(1), "`namespace` must be a string"),
        ("base", json!([]), "`base` must be a string"),
        (
            "prefixes",
            json!("x"),
            "`prefixes` must be an object of prefix: namespace IRI",
        ),
        (
            "prefixes",
            json!({"x": 1}),
            "the namespace of prefix `x` must be a string",
        ),
        (
            "languages",
            json!("en"),
            "`languages` must be an array of strings",
        ),
        (
            "languages",
            json!([1]),
            "`languages` must be an array of strings",
        ),
        ("rules", json!("yes"), "`rules` must be true or false"),
        (
            "declared_prefixes",
            json!(1),
            "`declared_prefixes` must be true or false",
        ),
        ("context", json!(""), "`context` must be a non-empty string"),
        ("format", json!(7), "`format` must be a string"),
        ("file", json!(7), "`file` must be a string"),
    ] {
        let mut request = json!({ "command": "import", "format": "turtle", "text": "" });
        if field == "file" {
            request.as_object_mut().unwrap().remove("format");
        }
        request[field] = value;
        let response = run(&request);
        assert_eq!(response["ok"], false, "{field}");
        assert_eq!(response["error"], error, "{field}");
    }
}

#[test]
fn mistakes_are_answers_and_never_panics() {
    let error = |request: Value| {
        let response = run(&request);
        assert_eq!(response["ok"], false, "{request} -> {response}");
        response["error"].as_str().unwrap().to_owned()
    };
    assert_eq!(
        error(json!({ "command": "import", "format": "turtle" })),
        "missing string field `text`"
    );
    assert_eq!(
        error(json!({ "command": "import", "text": "" })),
        "give the `format` of the text, or its `file` name"
    );
    assert_eq!(
        error(json!({ "command": "import", "text": "", "format": "lino" })),
        "give the `format` of the text, or its `file` name"
    );
    assert_eq!(
        error(json!({ "command": "import", "text": "", "format": "docx" })),
        "unknown format `docx`; the formats are ntriples, nquads, turtle, rdfxml, jsonld, kif, wikidata, conceptnet, framenet, text (and `lino`)"
    );
    assert_eq!(
        error(json!({ "command": "import", "format": "turtle", "text": "ex:a ex:b" })),
        "line 1: the prefix `ex:` is not declared"
    );
    assert_eq!(
        error(json!({ "command": "import", "format": "turtle", "text": "", "foundation": "nope" })),
        error(json!({ "command": "hash", "network": "", "foundation": "nope" })),
    );
    assert_eq!(
        error(
            json!({ "command": "merge", "inputs": [{ "name": "a", "format": "kif", "text": "(" }] })
        ),
        "input `a`: line 1: the list that starts here is never closed"
    );
    // Not JSON, not an object, no command: the kernel's own answers.
    assert_eq!(run_json("{"), kernel::api::run_json("{"));
    assert_eq!(run_value(&json!(3)), kernel::api::run_value(&json!(3)));
    assert_eq!(run_value(&json!({})), kernel::api::run_value(&json!({})));
}

#[test]
fn the_formats_are_listed_and_kernel_requests_pass_through() {
    let formats = run(&json!({ "command": "formats" }));
    assert_eq!(
        formats["formats"],
        json!([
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
        ])
    );
    for request in [
        json!({ "command": "version" }),
        json!({ "command": "hash", "network": "a: b c" }),
        json!({ "command": "merge", "inputs": [{ "name": "a", "text": "a: b c" }] }),
        json!({ "command": "merge", "inputs": "a: b c" }),
        json!({ "command": "merge", "inputs": [3, { "name": "a" }] }),
        json!({ "command": "nonsense" }),
    ] {
        assert_eq!(run(&request), kernel::api::run_value(&request), "{request}");
    }
}

#[test]
fn every_kernel_command_reads_foreign_documents() {
    // SUMO's `subclass` is aligned with `rdfs.subClassOf` by a rule.
    let rule = "transitive: rule (and ($x (rdfs.subClassOf $y)) ($y (rdfs.subClassOf $z))) ($x (rdfs.subClassOf $z))\n\
        aligned: rule ($x (ex.subclass $y)) ($x (rdfs.subClassOf $y))\n";
    let network = json!([
        { "name": "zoo", "format": "turtle", "text": TURTLE },
        { "name": "sumo", "file": "zoo.kif", "namespace": "ex",
          "text": "(subclass Animal Being)" },
        { "name": "rules", "text": rule },
    ]);
    // One `prefixes` beside the command names every document's IRIs.
    let ex = json!({ "ex": "http://example.org/" });
    let proved = run(&json!({
        "command": "prove", "network": network, "prefixes": ex,
        "goal": "(ex.Cat (rdfs.subClassOf ex.Being))",
    }));
    assert_eq!(proved["verdict"], "proven", "{proved}");
    assert_eq!(proved["imports"].as_array().unwrap().len(), 2);
    assert_eq!(proved["imports"][1]["format"], "kif");

    // The same links, imported beforehand, hash the same.
    let lino = |format: &str, namespace: &str, text: &str| {
        run(&json!({
            "command": "import", "format": format, "namespace": namespace, "text": text,
            "prefixes": ex,
        }))["lino"]
            .clone()
    };
    let hash = |network: Value| {
        run(&json!({
            "command": "hash", "mode": "named", "network": network, "prefixes": ex,
        }))["hash"]
            .clone()
    };
    assert_eq!(
        hash(network),
        hash(json!([
            { "name": "zoo", "text": lino("turtle", "zoo", TURTLE) },
            { "name": "sumo", "text": lino("kif", "ex", "(subclass Animal Being)") },
            { "name": "rules", "text": rule },
        ]))
    );
    let bisimilar = run(&json!({
        "command": "bisimilar",
        "a": [{ "name": "a", "format": "turtle", "text": TURTLE, "prefixes": ex }],
        "b": [{ "name": "b", "text": lino("turtle", "b", TURTLE) }],
    }));
    assert_eq!(bisimilar["ok"], true, "{bisimilar}");
    assert_eq!(bisimilar["bisimilar"], true, "{bisimilar}");
    assert_eq!(bisimilar["imports"].as_array().unwrap().len(), 1);
}

#[test]
fn a_resource_has_one_name_whatever_its_document_calls_it() {
    // The same statement three times: under the prefix `ex`, under the
    // prefix `e`, and with no prefix at all.
    let triples = "<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://example.org/Animal> .\n";
    let other = "@prefix e: <http://example.org/> .\n\
        @prefix s: <http://www.w3.org/2000/01/rdf-schema#> .\n\
        e:Cat s:subClassOf e:Animal ; s:label \"cat\"@en .\n";
    let hash = |format: &str, text: &str, options: Value| {
        let mut request = json!({
            // Names count: the structural hash is blind to them.
            "command": "hash", "mode": "named",
            "network": [{ "name": "zoo", "format": format, "text": text }],
        });
        for (key, value) in options.as_object().unwrap() {
            request[key] = value.clone();
        }
        let response = run(&request);
        assert_eq!(response["ok"], true, "{response}");
        response["hash"].clone()
    };
    assert_eq!(
        hash("turtle", TURTLE, json!({})),
        hash("turtle", other, json!({}))
    );
    let ex = json!({ "prefixes": { "ex": "http://example.org/" } });
    assert_eq!(
        hash("turtle", TURTLE, ex.clone()),
        hash("turtle", other, ex.clone())
    );
    assert_ne!(
        hash("turtle", TURTLE, json!({})),
        hash("turtle", TURTLE, ex)
    );
    let merged = run(&json!({
        "command": "merge",
        "inputs": [
            { "name": "zoo", "format": "turtle", "text": TURTLE },
            { "name": "other", "format": "turtle", "text": other },
            { "name": "plain", "format": "ntriples", "text": triples },
        ],
    }));
    let lino = merged["lino"].as_str().unwrap();
    assert_eq!(lino.matches("rdfs.subClassOf").count(), 1, "{lino}");
    // One fact, and under it every document that states it.
    assert!(
        lino.contains(concat!(
            "  rdfs.subClassOf 'http://example.org/Animal'\n",
            "    provenance zoo\n",
            "    provenance other\n",
            "    provenance plain\n",
        )),
        "{lino}"
    );

    // Adopting what each document declares is asking for two namings.
    // Here they agree on the namespace of every prefix they share...
    let adopted = run(&json!({
        "command": "merge", "declared_prefixes": true,
        "inputs": [
            { "name": "zoo", "format": "turtle", "text": TURTLE },
            { "name": "other", "format": "turtle", "text": other },
        ],
    }));
    assert_eq!(adopted["ok"], true, "{adopted}");
    // ... and here they do not: `ex.Cat` would be two different things.
    let clash = TURTLE.replace("http://example.org/", "http://example.com/");
    let refused = run(&json!({
        "command": "merge", "declared_prefixes": true,
        "inputs": [
            { "name": "zoo", "format": "turtle", "text": TURTLE },
            { "name": "com", "format": "turtle", "text": clash },
        ],
    }));
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(
        refused["error"],
        "prefix `ex` is `http://example.org/` in input `zoo` and `http://example.com/` in input `com`: names of different things would run together; give one of them another prefix with `prefixes`"
    );
    // A document's own option wins over the request's.
    let settled = run(&json!({
        "command": "merge", "declared_prefixes": true,
        "inputs": [
            { "name": "zoo", "format": "turtle", "text": TURTLE },
            { "name": "com", "format": "turtle", "text": clash, "declared_prefixes": false },
        ],
    }));
    assert_eq!(settled["ok"], true, "{settled}");
    assert_eq!(
        settled["imports"][1]["declared"],
        json!({ "ex": "http://example.com/" })
    );
}

#[test]
fn foreign_documents_merge_with_each_other_and_with_links() {
    let kif = "(subclass Cat Animal)\n";
    let quads = "<http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#seeAlso> <http://example.org/Felis> <http://example.org/graph> .\n\
                 <http://example.org/Cat> <http://www.w3.org/2000/01/rdf-schema#subClassOf> <http://example.org/Animal> .\n";
    let merged = run(&json!({
        "command": "merge",
        "prefixes": { "ex": "http://example.org/" },
        "inputs": [
            { "name": "zoo", "format": "turtle", "text": TURTLE },
            { "name": "more", "file": "more.nq", "text": quads },
            { "name": "sumo", "format": "kif", "namespace": "ex", "text": kif },
            { "name": "empty", "format": "ntriples", "text": "" },
            { "name": "own", "format": "lino", "text": "ex.Felis\n  rdfs.subClassOf ex.Animal" },
            { "name": "plain", "text": "ex.Tiger\n  rdfs.subClassOf ex.Felis" },
        ],
    }));
    assert_eq!(merged["ok"], true, "{merged}");
    let imports = merged["imports"].as_array().unwrap();
    let names: Vec<&str> = imports
        .iter()
        .map(|i| i["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["zoo", "more", "sumo", "empty"]);
    assert_eq!(imports[1]["format"], "nquads");
    assert_eq!(imports[3]["links"], 0);
    let lino = merged["lino"].as_str().unwrap();
    // The statement both RDF documents make is one link of the merge,
    // and what says so is indented under it.
    assert!(
        lino.contains(concat!(
            "ex.Cat\n",
            "  rdfs.subClassOf ex.Animal\n",
            "    provenance zoo\n",
            "    provenance more\n",
        )),
        "{lino}"
    );
    // A named graph is the context of what it holds.
    assert!(
        lino.contains("  rdfs.seeAlso ex.Felis\n    provenance ex.graph\n"),
        "{lino}"
    );
    assert!(
        lino.contains("  ex.subclass ex.Animal\n    provenance sumo\n"),
        "{lino}"
    );
    // Links Notation inputs describe their names the same way.
    assert!(
        lino.contains("ex.Felis\n  rdfs.subClassOf ex.Animal\n    provenance own\n"),
        "{lino}"
    );
    assert!(
        lino.contains("ex.Tiger\n  rdfs.subClassOf ex.Felis\n    provenance plain\n"),
        "{lino}"
    );
    assert_eq!(merged["conflicts"], json!([]));
}
