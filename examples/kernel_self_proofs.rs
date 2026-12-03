//! Prove statements about the ontology itself.
//!
//! The kernel, its operational semantics, its foundations and the theorems
//! it states about itself are all links under `networks/`. This example
//! loads them, proves every stored theorem, proves a statement typed on the
//! command line, and then breaks the ontology on purpose to show that a
//! failed proof names its counterexample.
//!
//! ```text
//! cargo run --example kernel_self_proofs
//! cargo run --example kernel_self_proofs -- '($q: query $q) ($q: returns $r)'
//! ```
//!
//! A statement has the shape of a rule, `(premises) (conclusions)`: it is
//! proven when every instance of the premises in the closure of the network
//! has the conclusions. Variables that occur only in the conclusions are
//! existential.

use std::path::Path;

use meta_ontology::kernel::network::parse_term;
use meta_ontology::kernel::rules::statement_of;
use meta_ontology::kernel::{Network, Proof, Term};

/// The part of the ontology that is closed under its own definitions.
const SELF: [&str; 4] = ["kernel", "semantics", "foundations", "theorems"];

fn load_self() -> Network {
    let mut net = Network::new();
    for part in SELF {
        let dir = Path::new("networks").join(part);
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .expect("networks/ is next to the manifest")
            .map(|entry| entry.expect("entry").path())
            .filter(|path| path.extension().is_some_and(|e| e == "lino"))
            .collect();
        files.sort();
        for file in files {
            let stem = file.file_stem().expect("stem").to_string_lossy();
            net.load_file(&file, Some(&format!("{part}.{stem}")))
                .expect("network loads");
        }
    }
    net
}

fn show(title: &str, proof: &Proof) {
    println!("{title}: {} ({})", proof.verdict.as_str(), proof.reason);
    for line in &proof.trace {
        println!("    {line}");
    }
}

fn prove(net: &Network, text: &str) -> Proof {
    let term = parse_term(text).expect("statement parses");
    let (premises, conclusions) = statement_of(&term, net.foundation())
        .expect("a statement has the shape `(premises) (conclusions)`");
    net.entails(&premises, &conclusions, net.bounds())
}

fn main() {
    let net = load_self();
    println!(
        "{} links in {} contexts, foundation `{}`\n",
        net.len(),
        net.contexts().len(),
        net.foundation().name()
    );

    // 1. Every theorem the ontology stores about itself. A theorem is data:
    //    it is checked against the closure and never applied as a rule.
    let theorems = net.marked(&Term::name("theorem"));
    let closure = net.saturate(net.bounds());
    let mut proven = 0;
    for theorem in &theorems {
        let proof = closure.entails_listing(&theorem.premises, &theorem.conclusions, 2);
        proven += usize::from(proof.verdict.as_str() == "proven");
        show(&theorem.name.to_string(), &proof);
    }
    println!("\n{proven} of {} theorems proven\n", theorems.len());

    // 2. Any other statement about the ontology, asked ad hoc.
    let asked = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "($q: query $q) (and ($q: returns $r) ($r: $u $r))".to_owned());
    show(&asked, &prove(&net, &asked));

    // A statement that is not true is not proven: the default foundation
    // extends nothing, and the trace says so.
    println!();
    let false_claim = "($f: foundation $f) ($f: extends core)";
    show(false_claim, &prove(&net, false_claim));

    // 3. Break the ontology: use a word nobody defines. The proof of
    //    self-definition now fails and names the word.
    let mut broken = net.clone();
    broken
        .absorb("broken", "widget: gadget widget\n")
        .expect("reads");
    println!();
    show(
        "(used $x) (defined $x), after `widget: gadget widget`",
        &prove(&broken, "(used $x) (defined $x)"),
    );

    // 4. State a contradiction: consistency is refuted by its instance.
    let mut inconsistent = net;
    inconsistent
        .absorb("broken", "(not (core: rule rule))\n")
        .expect("reads");
    println!();
    show(
        "nothing is both stated and denied, after `(not (core: rule rule))`",
        &prove(
            &inconsistent,
            "(and ($i: $s $t) (not ($i: $s $t))) (contradiction $i)",
        ),
    );
}
