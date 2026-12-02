//! Load one `.lino` file, print its parsed rules, run the rules to a fixed
//! point and print every derived fact with the rule that produced it.
//!
//! ```text
//! cargo run --example kernel_derive -- networks/theories/rdf.lino
//! ```

use std::path::Path;

use meta_ontology::kernel::rules::Bounds;
use meta_ontology::kernel::Network;

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "networks/kernel/bootstrap.lino".to_owned());
    let mut net = Network::new();
    net.load_file(Path::new(&file), Some("probe"))
        .expect("file loads");
    for rule in net.rules() {
        println!("rule {}", rule.name);
        for p in &rule.premises {
            println!("  premise    {p}");
        }
        for c in &rule.conclusions {
            println!("  conclusion {c}");
        }
    }
    let derivation = net.saturate(Bounds::default());
    println!(
        "stop: {:?} after {} rounds",
        derivation.stop, derivation.rounds
    );
    for step in &derivation.steps {
        println!("{} by {}", step.fact, step.rule);
    }
}
