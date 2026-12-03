//! A merge that holds one input at a time in memory, not all of them.
//!
//! [`crate::kernel::merge`] keeps every input, the merged network and its
//! provenance in memory, so the size of a merge is bounded by the memory of
//! the machine. This merge spills to a directory instead, in three passes:
//!
//! 1. Each input is read (imported first when it is foreign), checked, and
//!    written to the directory as Links Notation. Only the facts the merge
//!    policy [concerns](crate::kernel::Policy::concerns) are kept, and from
//!    them the merge is [planned](crate::kernel::Plan): its conflicts, and
//!    what each context isolates.
//! 2. Each input is read back and the plan applied to its facts. A written
//!    fact and the record of its provenance go to one of a number of
//!    *buckets*, chosen by a stable hash of the name the fact is about (the
//!    defined name, the described name, the name a nested description is
//!    ultimately about). The records of isolated names and conflicts follow.
//! 3. Each bucket is read as one network and written out. Everything about
//!    one name is in one bucket, so the output defines every name once,
//!    just as the in-memory merge does.
//!
//! The output is the same set of links as [`crate::kernel::merge`] gives
//! for the same inputs, policy and foundation, with the same conflicts;
//! only the order of the names differs (bucket by bucket, then in order of
//! first appearance). It is deterministic for a given number of buckets.
//! Memory holds the largest input, the facts the policy concerns and one
//! bucket. An imported input is not held as one network: its text is read
//! a piece at a time, each piece a run of whole statements (an importer
//! writes no statement over two lines and declares no foundation), so it
//! costs its text and the links of one piece.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::{Map, Value};

use super::api::import_document;
use crate::kernel::api::Selection;
use crate::kernel::foundation::role;
use crate::kernel::merge::provenance;
use crate::kernel::notation::write_definitions;
use crate::kernel::{Conflict, Duplet, Foundation, Network, Plan, Policy, Term};

/// The number of buckets when none is asked for.
pub const DEFAULT_BUCKETS: usize = 256;

/// Lines of an imported document read as one network at a time.
const PIECE_LINES: usize = 1 << 16;

/// The pieces a document is read in: the whole text, or, for an imported
/// one, runs of about [`PIECE_LINES`] lines.
fn pieces(text: &str, imported: bool) -> Vec<&str> {
    if imported {
        cut(text, PIECE_LINES)
    } else {
        vec![text]
    }
}

/// `text` in runs of at least `size` lines (the last may be shorter), each
/// cut before a line that starts a statement, that is not indented.
fn cut(text: &str, size: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut lines, mut at) = (0, 0, 0);
    for line in text.split_inclusive('\n') {
        if lines >= size && !line.starts_with([' ', '\t']) {
            out.push(&text[start..at]);
            (start, lines) = (at, 0);
        }
        lines += 1;
        at += line.len();
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// What a merge on disk did.
#[derive(Clone, Debug, Default)]
pub struct Summary {
    /// Links written (per context, as the in-memory merge counts them).
    pub facts: usize,
    /// Documents merged (an imported file can be several).
    pub documents: usize,
    /// The conflicts, in the order of the facts.
    pub conflicts: Vec<Conflict>,
    /// Facts written changed by isolation.
    pub isolated: usize,
    /// What each foreign input said about its import.
    pub imports: Vec<Value>,
}

/// The name a link is ultimately about: the defined name, the described
/// name, or the name a description of a description is about.
fn root(t: &Term) -> Option<&str> {
    match t {
        Term::Name(n) => Some(n),
        Term::Pair(a, _) => root(a),
        Term::Link(d) => root(&d.id),
    }
}

/// FNV-1a: a hash that is the same in every build and on every machine,
/// unlike the one of the standard library.
fn stable_hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The bucket of `d` among `buckets`.
fn bucket_of(d: &Duplet, buckets: usize) -> usize {
    root(&d.id).map_or(0, |name| {
        usize::try_from(stable_hash(name) % buckets as u64).unwrap_or(0)
    })
}

/// The files of a spill directory.
struct Spill<'a> {
    dir: &'a Path,
    foundation: Arc<Foundation>,
    buckets: usize,
}

impl Spill<'_> {
    fn input(&self, k: usize) -> PathBuf {
        self.dir.join(format!("input-{k}.lino"))
    }

    fn bucket(&self, kind: &str, b: usize) -> PathBuf {
        self.dir.join(format!("{kind}-{b}.lino"))
    }

    /// Append each bucket's links to its file, as Links Notation.
    fn append(&self, kind: &str, links: &[Vec<Duplet>]) -> Result<(), String> {
        for (b, links) in links.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
            let refs: Vec<&Duplet> = links.iter().collect();
            let path = self.bucket(kind, b);
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            file.write_all(write_definitions(&self.foundation, &refs).as_bytes())
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(())
    }

    /// Read a bucket file into `net` under `context`, and remove it.
    fn take(&self, kind: &str, b: usize, net: &mut Network, context: &str) -> Result<(), String> {
        let path = self.bucket(kind, b);
        if !path.exists() {
            return Ok(());
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        net.absorb(context, &text).map_err(|e| e.to_string())?;
        fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn str_field<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("an input needs the string field `{key}`"))
}

/// Merge `inputs` in order and write the merged network to `out`, spilling
/// to the directory `dir` in `buckets` buckets.
///
/// The inputs are `{name, text}` objects, as the `inputs` of the `merge`
/// request; a foreign one also has its `file` or `format`. `req` gives what a `merge` request gives besides its
/// inputs: `policy`, `foundation`, `foundations`, `prefixes` and
/// `declared_prefixes`.
///
/// Inputs are taken from the iterator one at a time, so a caller that
/// reads them from files lazily holds one in memory.
///
/// The files go to a directory of their own inside `dir`, removed at the
/// end whether the merge succeeds or not, so `dir` is left as it was found
/// (it is created when missing).
///
/// # Errors
///
/// When an input cannot be read or imported, the policy is not one, or the
/// directory or `out` cannot be written.
pub fn merge_on_disk(
    req: &Map<String, Value>,
    inputs: impl IntoIterator<Item = Result<Value, String>>,
    dir: &Path,
    buckets: usize,
    out: &mut dyn Write,
) -> Result<Summary, String> {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let work = dir.join(format!(
        "meta-ontology-merge-{}-{}",
        std::process::id(),
        RUNS.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let merged = merge_in(req, inputs, &work, buckets, out);
    let removed = fs::remove_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()));
    let summary = merged?;
    removed?;
    Ok(summary)
}

/// [`merge_on_disk`] in the directory `dir`, which is its own.
fn merge_in(
    req: &Map<String, Value>,
    inputs: impl IntoIterator<Item = Result<Value, String>>,
    dir: &Path,
    buckets: usize,
    out: &mut dyn Write,
) -> Result<Summary, String> {
    let buckets = buckets.max(1);
    let selection = Selection::of(req).map_err(|e| e.to_string())?;
    let policy = match req.get("policy").and_then(Value::as_str) {
        Some(text) => Policy::read(
            &selection
                .document("policy", text)
                .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?,
        None => Policy::default(),
    };
    let mut summary = Summary::default();

    // Pass 1: read every input once, keep what the policy concerns.
    let mut names: Vec<(String, bool)> = Vec::new();
    let mut concerned: Vec<(Duplet, usize)> = Vec::new();
    let mut foundation: Option<Arc<Foundation>> = None;
    let mut prefixes = std::collections::BTreeMap::new();
    let mut spill = Spill {
        dir,
        foundation: Foundation::core(),
        buckets,
    };
    for input in inputs {
        let input = input?;
        let Value::Object(object) = &input else {
            return Err("an input must be an object".to_owned());
        };
        let (documents, imported) = match import_document(req, object, &mut prefixes)? {
            Some(imported) => {
                summary.imports.push(imported.summary);
                (imported.documents, true)
            }
            None => (
                vec![(
                    str_field(object, "name")?.to_owned(),
                    str_field(object, "text")?.to_owned(),
                )],
                false,
            ),
        };
        drop(input);
        for (name, text) in documents {
            for piece in pieces(&text, imported) {
                let net = selection
                    .document(&name, piece)
                    .map_err(|e| e.to_string())?;
                foundation.get_or_insert_with(|| net.foundation_handle());
                for f in net.facts() {
                    if policy.concerns(&f.duplet) {
                        concerned.push((f.duplet.clone(), names.len()));
                    }
                }
            }
            let path = spill.input(names.len());
            fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
            names.push((name, imported));
        }
    }
    summary.documents = names.len();
    let plan = {
        let facts: Vec<(&Duplet, &str)> = concerned
            .iter()
            .map(|(d, k)| (d, names[*k].0.as_str()))
            .collect();
        Plan::new(&policy, &facts)
    };
    drop(concerned);
    if let Some(f) = foundation {
        spill.foundation = f;
    }
    let foundation = Arc::clone(&spill.foundation);

    // Pass 2: apply the plan input by input, into the buckets.
    let mut isolated_names: Vec<(Term, String)> = Vec::new();
    let mut seen: BTreeSet<(Term, String)> = BTreeSet::new();
    for (k, (name, imported)) in names.iter().enumerate() {
        let path = spill.input(k);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for piece in pieces(&text, *imported) {
            let net = selection.document(name, piece).map_err(|e| e.to_string())?;
            let mut facts: Vec<Vec<Duplet>> = vec![Vec::new(); buckets];
            let mut records: Vec<Vec<Duplet>> = vec![Vec::new(); buckets];
            for f in net.facts() {
                let (d, isolated) = plan.apply(&f.duplet, name);
                if let Some(n) = isolated {
                    if seen.insert((n.clone(), name.clone())) {
                        isolated_names.push((n, name.clone()));
                    }
                }
                if d != f.duplet {
                    summary.isolated += 1;
                }
                let b = bucket_of(&d, buckets);
                records[b].push(provenance(&foundation, &d, name));
                facts[b].push(d);
            }
            drop(net);
            spill.append("facts", &facts)?;
            spill.append("records", &records)?;
        }
    }
    let mut records: Vec<Vec<Duplet>> = vec![Vec::new(); buckets];
    for d in plan.records(&foundation, &isolated_names) {
        records[bucket_of(&d, buckets)].push(d);
    }
    spill.append("records", &records)?;
    drop(records);

    // Pass 3: one bucket at a time, one definition per name.
    let merged_name = names
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join("+");
    let records_context = foundation.word(role::PROVENANCE).to_owned();
    for b in 0..spill.buckets {
        let mut net = Network::with_foundation(Arc::clone(&foundation));
        spill.take("facts", b, &mut net, &merged_name)?;
        spill.take("records", b, &mut net, &records_context)?;
        summary.facts += net.len();
        out.write_all(net.to_lino().as_bytes())
            .map_err(|e| format!("writing the merge: {e}"))?;
    }
    summary.conflicts = plan.conflicts;
    Ok(summary)
}

#[cfg(test)]
mod tests {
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
            let result =
                merge_on_disk(&req, [Ok(good.clone()), Ok(input)], dir.path(), 4, &mut out);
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
}
