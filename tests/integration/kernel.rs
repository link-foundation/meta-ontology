//! The self-hosted conformance corpus under `networks/conformance/` must
//! pass against the networks under `networks/`.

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
        // The role itself is a typed term of the network.
        let typed =
            parse_duplet(&format!("{role}: role.{} {role}", kind.as_str())).expect("duplet");
        assert!(net.contains(&typed), "{typed}");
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
            let own: Vec<&String> = report
                .missing
                .iter()
                .filter(|name| !belongs_to_a_published_standard(name))
                .collect();
            assert!(
                own.is_empty(),
                "{language} {context} has no word for {own:?}"
            );
            named += report.renamed;
        }
    }
    assert!(named > 1000, "{named}");
}
