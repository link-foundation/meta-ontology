//! Run one conformance file against `networks/` and print per-expectation
//! timings. Useful when a theory makes the corpus slow.
//!
//! ```text
//! cargo run --example kernel_conformance -- networks/conformance/rdf.lino
//! ```

use std::path::Path;
use std::time::Instant;

use meta_ontology::kernel::conformance::{answer_bounded, parse_cases};
use meta_ontology::kernel::Network;

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "networks/conformance/bootstrap.lino".to_owned());
    let mut base = Network::new();
    base.load_dir(Path::new("networks"))
        .expect("networks/ loads");
    let text = std::fs::read_to_string(&file).expect("read conformance file");
    let cases = parse_cases(&file, &text, &base).expect("parse cases");
    for case in &cases {
        println!("case {} ({} facts)", case.name, case.network.len());
        let mut saturated = None;
        let bounds = case.effective_bounds();
        for e in &case.expectations {
            let start = Instant::now();
            let actual = answer_bounded(&case.network, &e.query, bounds, &mut saturated)
                .unwrap_or_else(|err| err.to_string());
            let ok = if actual == e.expected.to_string() {
                "ok  "
            } else {
                "FAIL"
            };
            println!(
                "  {ok} {:>8.3}s {} => {actual}",
                start.elapsed().as_secs_f64(),
                e.query
            );
        }
    }
}
