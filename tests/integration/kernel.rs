//! The self-hosted conformance corpus under `networks/conformance/` must
//! pass against the networks under `networks/`.

use std::fmt::Write as _;
use std::path::Path;

use meta_ontology::kernel::conformance::run_document;
use meta_ontology::kernel::Network;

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
