use std::{env, fs, io, path::Path};

fn gather(directory: &Path, entries: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            gather(&path, entries)?;
        } else if path.extension().is_some_and(|ext| ext == "lino") {
            entries.push(path.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=data");
    let mut entries = Vec::new();
    gather(Path::new("data"), &mut entries)?;
    entries.sort_unstable();
    let mut source = String::from("&[\n");
    for path in entries {
        use std::fmt::Write as _;
        writeln!(
            &mut source,
            "    ({path:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/\", {path:?}))),"
        )
        .expect("formatting a string is infallible");
    }
    source.push_str("]\n");
    fs::write(
        Path::new(&env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"))
            .join("catalog_sources.rs"),
        source,
    )
}
