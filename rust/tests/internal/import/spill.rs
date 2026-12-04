use super::*;
use crate::kernel::network::lint;
use serde_json::json;

fn inputs() -> Vec<Value> {
    vec![
        json!({ "name": "zfc", "text": "set: type set\nfoundation: axiom foundation\n  since 1925\nfrance\n  capital paris\n    source atlas\n" }),
        json!({ "name": "afa", "text": "set: type set\nanti-foundation: axiom anti-foundation\nfrance\n  capital lyon\n  motto liberty\nbob\n  age 5\n" }),
        json!({ "name": "rdf", "file": "a.ttl", "text": "@prefix ex: <http://example.org/> .\nex:bob ex:knows ex:alice .\nex:alice ex:age 5 .\n" }),
    ]
}

const POLICY: &str = "exclusive\n  foundation anti-foundation\nfunctional\n  capital\n";

/// The in-memory merge of the same request.
fn in_memory() -> Value {
    super::super::api::run_value(&json!({
        "command": "merge", "inputs": inputs(), "policy": POLICY,
    }))
}

fn on_disk(buckets: usize) -> (Summary, String) {
    let dir = tempfile::tempdir().expect("tempdir");
    let req = json!({ "policy": POLICY });
    let mut out = Vec::new();
    let summary = merge_on_disk(
        req.as_object().unwrap(),
        inputs().into_iter().map(Ok),
        dir.path(),
        buckets,
        &mut out,
    )
    .expect("merge on disk");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        0,
        "the spill directory is left empty"
    );
    (summary, String::from_utf8(out).unwrap())
}

#[test]
fn a_merge_on_disk_writes_the_links_of_the_merge_in_memory() {
    let memory = in_memory();
    assert_eq!(memory["ok"], true, "{memory}");
    let expected = Network::from_lino("m", memory["lino"].as_str().unwrap())
        .unwrap()
        .duplets();
    for buckets in [1, 2, 3, 7, 256] {
        let (summary, lino) = on_disk(buckets);
        let got = Network::from_lino("m", &lino).unwrap().duplets();
        assert_eq!(got, expected, "{buckets} buckets:\n{lino}");
        assert_eq!(json!(summary.facts), memory["facts"]);
        assert_eq!(
            json!(summary.isolated),
            json!(memory["isolated"].as_array().unwrap().len())
        );
        let conflicts: Vec<Value> = summary
            .conflicts
            .iter()
            .map(crate::kernel::api::conflict_json)
            .collect();
        assert_eq!(json!(conflicts), memory["conflicts"]);
        assert_eq!(conflicts.len(), 2);
        assert!(summary.isolated > 0);
        assert_eq!(summary.documents, 3);
        assert_eq!(summary.imports.len(), 1);
        assert!(
            lint("m", &lino).unwrap().is_empty(),
            "every name is defined once:\n{lino}"
        );
    }
}

#[test]
fn a_merge_on_disk_is_deterministic() {
    assert_eq!(on_disk(5).1, on_disk(5).1);
}

#[test]
fn everything_about_a_name_is_in_one_bucket() {
    let about = |text: &str| {
        let net = Network::from_lino("t", text).unwrap();
        let buckets: BTreeSet<usize> = net
            .facts()
            .iter()
            .map(|f| bucket_of(&f.duplet, 97))
            .collect();
        buckets.len()
    };
    assert_eq!(
        about("x: a b\n  p o\n    q r\n((x: a b)) (provenance m)\n(x (p o)) (provenance m)\n"),
        1
    );
    assert_eq!(stable_hash("x"), 0xaf63_f54c_8602_1707);
}

#[test]
fn an_imported_document_reads_the_same_in_pieces() {
    let text = "a\n  p b\n  q c\nb: t b\nc\n  p (d (e f))\n  r a\ng: t g\n";
    let selection = Selection::of(&Map::new()).unwrap();
    let whole = selection.document("x", text).unwrap();
    for size in 1..=8 {
        let pieces = cut(text, size);
        assert_eq!(pieces.concat(), text, "{size}");
        let mut facts = Vec::new();
        for piece in &pieces {
            assert!(!piece.starts_with(' '), "{size}: {piece:?}");
            let net = selection.document("x", piece).unwrap();
            facts.extend(net.facts().iter().map(|f| f.duplet.clone()));
        }
        let expected: Vec<Duplet> = whole.facts().iter().map(|f| f.duplet.clone()).collect();
        assert_eq!(facts, expected, "{size}");
    }
    // One piece per unindented line: `a`, `b:`, `c` and `g:`.
    assert_eq!(cut(text, 1).len(), 4);
    assert_eq!(cut(text, 100), [text]);
    assert_eq!(cut("", 1), Vec::<&str>::new());
    assert_eq!(pieces(text, false), [text]);
}

#[test]
fn a_bad_input_is_an_error_not_a_panic() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut out = Vec::new();
    let req = Map::new();
    let good = json!({ "name": "g", "text": "a: b c\n" });
    for input in [
        json!(3),
        json!({ "name": "a" }),
        json!({ "name": "a", "text": "(" }),
    ] {
        // The good input is already spilled when the bad one fails.
        let result = merge_on_disk(&req, [Ok(good.clone()), Ok(input)], dir.path(), 4, &mut out);
        assert!(result.is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}

#[test]
fn a_merge_on_disk_leaves_what_the_directory_held() {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::write(dir.path().join("input-0.lino"), "mine\n").unwrap();
    let mut out = Vec::new();
    merge_on_disk(
        &Map::new(),
        inputs().into_iter().map(Ok),
        dir.path(),
        3,
        &mut out,
    )
    .expect("merge");
    let left: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();
    assert_eq!(left.len(), 1);
    assert_eq!(
        fs::read_to_string(dir.path().join("input-0.lino")).unwrap(),
        "mine\n"
    );
}
