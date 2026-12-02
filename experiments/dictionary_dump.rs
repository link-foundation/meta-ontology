//! Print everything the dictionary loader reads from a data directory.
//!
//! Used to check that rewriting `data/` in another spelling changes nothing
//! the library sees: run it on the directory before and after, and compare.
//!
//! ```sh
//! cargo run --example dictionary_dump -- data words.txt > after.txt
//! ```
//!
//! `words.txt` (optional) lists one word per line; each is reported as
//! allowed or not, since the allow-list has no accessor that lists it.

use meta_ontology::loader::load_from_dir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "data".to_owned());
    let ontology = load_from_dir(&dir)?;
    println!("concepts {}", ontology.len());
    let names: Vec<String> = ontology.names().map(str::to_owned).collect();
    for name in &names {
        let concept = ontology.find(name).expect("a listed name is found");
        println!("{}", serde_json::to_string_pretty(concept)?);
    }
    println!("languages {:?}", ontology.languages().collect::<Vec<_>>());
    println!(
        "{}",
        serde_json::to_string_pretty(&ontology.to_interchange())?
    );
    if let Some(words) = args.next() {
        for word in std::fs::read_to_string(words)?.lines() {
            println!("allowed {word} {}", ontology.is_allowed(word));
        }
    }
    Ok(())
}
