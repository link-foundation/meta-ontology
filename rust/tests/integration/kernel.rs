//! The self-hosted conformance corpus under `networks/conformance/` must
//! pass against the networks under `networks/`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use meta_ontology::kernel::conformance::{run_document, QUERIES};
use meta_ontology::kernel::foundation::{Foundation, Status, ROLES};
use meta_ontology::kernel::network::{lint, parse_duplet};
use meta_ontology::kernel::{Mode, Network, Term};

/// Every `.lino` file below `networks/`, sorted.
fn network_files() -> Vec<std::path::PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "lino") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(Path::new("networks"), &mut out);
    out.sort();
    out
}

fn base() -> Network {
    let mut net = Network::new();
    net.load_dir(Path::new("networks"))
        .expect("networks/ loads");
    net
}

#[test]
fn every_network_file_parses_and_is_non_empty() {
    let net = base();
    assert!(net.contexts().iter().any(|c| c == "kernel.bootstrap"));
    assert!(net.len() > 20);
}

#[test]
fn conformance_corpus_passes() {
    let net = base();
    let dir = Path::new("networks/conformance");
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .expect("conformance dir")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "lino"))
        .collect();
    files.sort();
    assert_ne!(files.len(), 0);
    let mut failures = String::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("read suite");
        let report = run_document(&file.display().to_string(), &text, &net)
            .unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        if !report.ok() {
            let _ = write!(failures, "{}:\n{}", file.display(), report.summary());
        }
    }
    assert!(failures.is_empty(), "{failures}");
}

/// "What I clearly don't like is direct redefinition of the link/term on a
/// next line": no file under `networks/` defines a name twice among
/// sibling statements.
#[test]
fn no_network_file_defines_a_name_twice() {
    let files = network_files();
    assert!(files.len() >= 30, "{} files", files.len());
    let mut found = String::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("read network");
        for r in lint(&file.display().to_string(), &text).expect("parses") {
            let _ = writeln!(
                found,
                "{}: `{}` defined {} times",
                file.display(),
                r.id,
                r.count
            );
        }
    }
    assert!(found.is_empty(), "{found}");
}

/// A definition is the link a name cannot exist without, so a corpus has
/// one for each name: the networks and the dictionary never define a name
/// by two links, in one file or in two. What else is known about a name
/// describes it. (A conjunction of definitional links stays readable, as
/// `x:` over an `and` group; neither corpus needs one.)
#[test]
fn every_name_has_one_definition_in_its_corpus() {
    let networks: Vec<_> = network_files()
        .into_iter()
        .filter(|file| !file.starts_with("networks/conformance"))
        .collect();
    for (corpus, files, at_least) in [
        ("networks", networks, 1500),
        ("data", dictionary_files(), 1200),
    ] {
        let mut defined: BTreeMap<Term, (String, String)> = BTreeMap::new();
        let mut twice = String::new();
        for file in files {
            let name = file.display().to_string();
            let text = std::fs::read_to_string(&file).expect("read");
            let net = Network::from_lino(&name, &text).unwrap_or_else(|e| panic!("{name}: {e}"));
            for duplet in net.duplets().iter().filter(|d| !d.is_anonymous()) {
                let stated = duplet.to_string();
                let first = defined
                    .entry(duplet.id.clone())
                    .or_insert_with(|| (stated.clone(), name.clone()));
                if first.0 != stated {
                    let _ = writeln!(
                        twice,
                        "`{}` in {} and `{stated}` in {name}",
                        first.0, first.1
                    );
                }
            }
        }
        assert!(
            twice.is_empty(),
            "{corpus} defines a name by two links:\n{twice}"
        );
        assert!(
            defined.len() >= at_least,
            "{corpus}: {} names",
            defined.len()
        );
    }
}

/// The serialisation states every name once and reads back to the same
/// links, for every network that is not a conformance script.
#[test]
fn every_network_file_reads_back_from_its_own_serialisation() {
    for file in network_files() {
        if file.starts_with("networks/conformance") {
            continue;
        }
        let name = file.display().to_string();
        let text = std::fs::read_to_string(&file).expect("read network");
        let net = Network::from_lino(&name, &text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let written = net.to_lino();
        assert!(lint(&name, &written).expect("parses").is_empty(), "{name}");
        let reread = Network::from_lino(&name, &written).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(reread.duplets(), net.duplets(), "{name}");
        assert_eq!(reread.to_lino(), written, "{name}");
    }
}

/// The default foundation as links is the host seed, word for word, so the
/// kernel can start from either.
#[test]
fn the_core_foundation_as_links_is_the_host_seed() {
    let text = std::fs::read_to_string("networks/kernel/foundation.lino").expect("read");
    let net = Network::from_lino("kernel.foundation", &text).expect("parses");
    let core = Foundation::resolve("core", &net).expect("resolves");
    let seed = Foundation::seed();
    assert!(core.same_words(&seed));
    assert_eq!(core.bindings().len(), ROLES.len());
    for (binding, (role, kind, word)) in core.bindings().iter().zip(ROLES) {
        assert_eq!(
            (binding.role, binding.kind, binding.value.as_str()),
            (role, kind, word)
        );
        assert_eq!(binding.status, Status::LinksDefined, "{role}");
        // The role itself is a typed term of the network: by its definition,
        // or, for a word the bootstrap already defines, by a description.
        let kind = kind.as_str();
        let defined = parse_duplet(&format!("{role}: role.{kind} {role}")).expect("duplet");
        let described = parse_duplet(&format!("{role} (role.{kind} {role})")).expect("duplet");
        assert!(
            net.contains(&defined) != net.contains(&described),
            "{role} is typed once"
        );
    }
    assert!(seed.bindings().iter().all(|b| b.status == Status::HostSeed));
}

/// The semantics network names exactly the query kinds the conformance
/// runner answers.
#[test]
fn the_semantics_network_lists_every_conformance_query() {
    let text = std::fs::read_to_string("networks/semantics/operational.lino").expect("read");
    let net = Network::from_lino("semantics.operational", &text).expect("parses");
    let query = Term::name("query");
    let mut stated: Vec<String> = net
        .facts()
        .iter()
        .filter(|f| {
            f.duplet.source == query && f.duplet.target == f.duplet.id && f.duplet.id != query
        })
        .map(|f| f.duplet.id.to_string())
        .collect();
    stated.sort();
    let mut answered: Vec<String> = QUERIES.iter().map(|q| format!("query.{q}")).collect();
    answered.sort();
    assert_eq!(stated, answered);
}

/// The ontology proves what it states about itself: every theorem stored
/// as data holds over the kernel, its semantics, its foundations and the
/// theorems themselves; and one undefined word is a named counterexample.
#[test]
fn the_core_proves_its_own_theorems() {
    let mut net = Network::new();
    for dir in ["kernel", "semantics", "foundations", "theorems"] {
        for file in network_files() {
            if file.starts_with(Path::new("networks").join(dir)) {
                let context = file
                    .with_extension("")
                    .display()
                    .to_string()
                    .replace('/', ".");
                net.load_file(&file, Some(context.trim_start_matches("networks.")))
                    .expect("loads");
            }
        }
    }
    let theorems = net.marked(&Term::name("theorem"));
    assert_eq!(theorems.len(), 11);
    let closure = net.saturate(net.bounds());
    for theorem in &theorems {
        let proof = closure.entails(&theorem.premises, &theorem.conclusions);
        assert_eq!(
            proof.verdict.as_str(),
            "proven",
            "{}: {:?}",
            theorem.name,
            proof.trace
        );
    }
    net.absorb("broken", "widget: gadget widget\n")
        .expect("reads");
    let closure = net.saturate(net.bounds());
    let defined = theorems
        .iter()
        .find(|t| t.name == Term::name("everything-used-is-defined"))
        .expect("theorem");
    let proof = closure.entails(&defined.premises, &defined.conclusions);
    assert_eq!(proof.verdict.as_str(), "unknown");
    assert!(proof
        .trace
        .iter()
        .any(|l| l == "(used gadget) but (defined gadget) is not derivable"));
}

/// The names a network writes as they are, in no language of a lexicon:
/// the words and signs a grammar gives a category (`cat`, `кошка`, `+`:
/// a text is read into them, so a lexicon renames the grammar, not the
/// words it reads), and the prefixes of a table with their IRIs.
fn written_as_they_are(part: &Network) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for fact in part.facts() {
        let Term::Pair(word, object) = &fact.duplet.target else {
            continue;
        };
        let subject = fact.duplet.source.as_name();
        match word.as_name() {
            Some("namespace") => {
                out.extend(subject.map(str::to_owned));
                out.extend(object.as_name().map(str::to_owned));
            }
            Some("category") if fact.context.starts_with("grammar.") => {
                out.extend(subject.map(str::to_owned));
            }
            _ => {}
        }
    }
    out
}

/// A name that a published standard owns: a term of one of the namespaces
/// the networks import, or the name the W3C gives one of its entailment
/// rules. Such a name is an identifier and has no word in any language.
fn belongs_to_a_published_standard(name: &str) -> bool {
    const NAMESPACES: [&str; 10] = [
        "rdf.",
        "rdfs.",
        "owl.",
        "schema.",
        "sumo.",
        "wd.",
        "wdt.",
        "dul.",
        "obo.",
        "framenet.",
    ];
    let w3c_rule = |prefix: &str| {
        name.strip_prefix(prefix).is_some_and(|rest| {
            rest.starts_with(|c: char| c.is_ascii_digit())
                && rest.chars().all(|c| c.is_ascii_alphanumeric())
        })
    };
    NAMESPACES.iter().any(|ns| name.starts_with(ns)) || w3c_rule("rdfs") || w3c_rule("rdf")
}

#[test]
fn the_lexicons_name_the_whole_ontology_in_two_more_languages() {
    let net = base();
    let mut named = 0;
    let mut unnamed = String::new();
    for language in ["ru", "es"] {
        let lexicon = net.lexicon(language);
        assert_eq!(lexicon.ambiguous_words(), Vec::<String>::new());
        for context in net.contexts() {
            // A lexicon is not rendered through itself, and a conformance
            // suite states its expectations in the words of the cases.
            if context.starts_with("lexicon.") || context.starts_with("conformance.") {
                continue;
            }
            let part = net.restrict(&[context.as_str()]);
            let report = lexicon.check(&part);
            assert!(report.lossless, "{language} {context}: {report:?}");
            assert_eq!(report.ambiguous, Vec::<String>::new(), "{context}");
            // The words change and the shape does not.
            assert_ne!(report.rendered_hash, report.source_hash, "{context}");
            assert_eq!(
                lexicon.render(&part).canonical_hash(Mode::Structural),
                report.structural_hash,
                "{context}"
            );
            let as_written = written_as_they_are(&part);
            let own: Vec<&String> = report
                .missing
                .iter()
                .filter(|name| !belongs_to_a_published_standard(name))
                .filter(|name| !as_written.contains(name.as_str()))
                .collect();
            if !own.is_empty() {
                let _ = writeln!(unnamed, "{language} {context} has no word for {own:?}");
            }
            named += report.renamed;
        }
    }
    assert!(unnamed.is_empty(), "{unnamed}");
    assert!(named > 1000, "{named}");
}

/// Every `.lino` file below `data/`, sorted.
fn dictionary_files() -> Vec<std::path::PathBuf> {
    let mut out: Vec<_> = walkdir::WalkDir::new("data")
        .into_iter()
        .map(|entry| entry.expect("entry").into_path())
        .filter(|path| path.extension().is_some_and(|e| e == "lino"))
        .collect();
    out.sort();
    out
}

/// The concept dictionary under `data/` is written in the notation of the
/// networks: it states every name once, and the kernel reads it as it is.
#[test]
fn the_dictionary_is_a_network_the_kernel_reads() {
    let files = dictionary_files();
    assert!(files.len() >= 8, "{} files", files.len());
    for file in &files {
        let name = file.display().to_string();
        let text = std::fs::read_to_string(file).expect("read dictionary");
        let twice = lint(&name, &text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(twice.is_empty(), "{name} defines a name twice: {twice:?}");
    }
    let mut net = Network::new();
    net.load_dir(Path::new("data")).expect("data/ loads");
    for stated in [
        "thing: concept thing",
        "thing (mapping owl.Thing)",
        "thing (defines concept)",
        "concept (defines thing)",
        "type: concept type",
        "merge: concept merge",
        "ru: lexicon ru",
        "ru.i: я i",
        "github: allowlist proper noun GitHub",
    ] {
        let duplet = parse_duplet(stated).expect("duplet");
        assert!(net.contains(&duplet), "{stated}");
    }
    // The dictionary and kernel see the same twenty language declarations.
    let languages = [
        "ar", "bn", "de", "en", "es", "fa", "fr", "hi", "id-ID", "it-IT", "ja", "ko", "pa", "pl",
        "pt", "ru", "tr", "uk", "vi", "zh",
    ];
    let dictionary = meta_ontology::loader::load_default().expect("dictionary loads");
    assert_eq!(dictionary.languages().collect::<Vec<_>>(), languages);
    assert_eq!(net.lexicon_bases(), languages);
    for base in languages {
        let full = matches!(base, "en" | "es" | "ru");
        let coverage = if full { "full" } else { "provisional" };
        let duplet = parse_duplet(&format!("{base} (coverage {coverage})")).expect("coverage");
        assert!(
            net.contains(&duplet),
            "{base} is missing {coverage} coverage"
        );
        assert_eq!(net.lexicon(base).len(), if full { 65 } else { 0 }, "{base}");
    }
}

/// The dictionary's words for the primes and the kernel's words for its own
/// terms are one vocabulary: a concept both name has one word in each
/// language. The one word that names two concepts is reported, not hidden:
/// Spanish says `tipo` for the prime `kind` and for `type`.
#[test]
fn the_dictionary_and_the_kernel_use_one_word_for_one_concept() {
    use std::collections::{BTreeMap, BTreeSet};
    let mut net = Network::new();
    net.load_dir(Path::new("networks/lexicon"))
        .expect("lexicons load");
    net.load_dir(Path::new("data/primes/exponents"))
        .expect("exponents load");
    let mut homonyms = BTreeMap::new();
    for base in ["es", "ru"] {
        let prefix = format!("{base}.");
        let mut words: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let mut concepts: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for fact in net.facts() {
            let (Term::Name(id), Term::Name(word), Term::Name(concept)) =
                (&fact.duplet.id, &fact.duplet.source, &fact.duplet.target)
            else {
                continue;
            };
            if id.strip_prefix(&prefix) == Some(&**concept) {
                words.entry(concept).or_default().insert(word);
                concepts.entry(word).or_default().insert(concept);
            }
        }
        assert!(words.len() > 500, "{base}: {}", words.len());
        for (concept, said) in &words {
            assert_eq!(said.len(), 1, "{base}: `{concept}` is {said:?}");
        }
        for (word, named) in concepts {
            if named.len() > 1 {
                homonyms.insert((base, word.to_owned()), named);
            }
        }
    }
    let expected = BTreeMap::from([(("es", "tipo".to_owned()), BTreeSet::from(["kind", "type"]))]);
    assert_eq!(homonyms, expected);
}

/// What the dictionary maps `thing` to are the top classes of the published
/// ontologies, by the names the importers give them, so the alignment
/// network proves them to be one class.
#[test]
fn the_mappings_of_the_dictionary_are_joined_by_the_alignments() {
    let mut net = Network::new();
    net.load_dir(Path::new("networks/alignments"))
        .expect("alignments load");
    net.load_dir(Path::new("data/concepts"))
        .expect("concepts load");
    let thing = Term::name("thing");
    // A mapping describes the concept: `thing` + indented `mapping owl.Thing`
    // is the anonymous link `(thing (mapping owl.Thing))`.
    let mapping = Term::name("mapping");
    let mapped: Vec<String> = net
        .with_property(&mapping)
        .filter(|fact| fact.duplet.source == thing)
        .filter_map(|fact| match &fact.duplet.target {
            Term::Pair(_, class) => class.as_name().map(str::to_owned),
            _ => None,
        })
        .collect();
    assert_eq!(
        mapped,
        ["schema.Thing", "owl.Thing", "wd.Q35120", "sumo.Entity"]
    );
    let closure = net.saturate(net.bounds());
    for class in mapped.iter().filter(|class| *class != "owl.Thing") {
        for goal in [
            format!("{class} (rdfs.subClassOf owl.Thing)"),
            format!("owl.Thing (rdfs.subClassOf {class})"),
        ] {
            let proof = closure.prove(&parse_duplet(&goal).expect("duplet"));
            assert_eq!(
                proof.verdict.as_str(),
                "proven",
                "{goal}: {:?}",
                proof.trace
            );
        }
    }
    // A mapping is not an alignment: nothing is proven about a class the
    // alignments do not mention.
    let goal = parse_duplet("skos.Concept (rdfs.subClassOf owl.Thing)").expect("duplet");
    assert_eq!(closure.prove(&goal).verdict.as_str(), "unknown");
}
