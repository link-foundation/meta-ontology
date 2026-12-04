use std::io::Write;

use meta_ontology::loader::load_default;
use meta_ontology::words::scan_path;

#[test]
fn scan_known_word_passes() {
    let dir = tempdir();
    let mut f = std::fs::File::create(dir.path().join("ok.md")).unwrap();
    writeln!(f, "thing concept link").unwrap();
    let o = load_default().expect("load");
    let result = scan_path(dir.path(), &o).expect("scan");
    assert!(result.is_empty(), "{result:?}");
}

#[test]
fn scan_unknown_word_reports_it() {
    let dir = tempdir();
    let mut f = std::fs::File::create(dir.path().join("bad.md")).unwrap();
    writeln!(f, "totallyimaginarywordxyz appears here").unwrap();
    let o = load_default().expect("load");
    let result = scan_path(dir.path(), &o).expect("scan");
    let words: Vec<&str> = result.iter().map(|u| u.word.as_str()).collect();
    assert!(
        words.contains(&"totallyimaginarywordxyz"),
        "expected unknown word, got {words:?}"
    );
}

#[test]
fn scan_skips_code_blocks() {
    let dir = tempdir();
    let mut f = std::fs::File::create(dir.path().join("with-code.md")).unwrap();
    writeln!(f, "Plain word: thing.").unwrap();
    writeln!(f, "```").unwrap();
    writeln!(f, "imaginarytokenxyz").unwrap();
    writeln!(f, "```").unwrap();
    let o = load_default().expect("load");
    let result = scan_path(dir.path(), &o).expect("scan");
    let words: Vec<&str> = result.iter().map(|u| u.word.as_str()).collect();
    assert!(
        !words.contains(&"imaginarytokenxyz"),
        "code-block word should have been skipped, got {words:?}"
    );
}

#[test]
fn markdown_coverage_follows_nested_blocks_links_and_source_lines() {
    let dir = tempdir();
    let path = dir.path().join("syntax.md");
    std::fs::write(
        &path,
        concat!(
            "> ~~~js\n",
            "> fencednoise\n",
            "> ~~~\n",
            "\n",
            "    indentednoise\n",
            "\n",
            "[visibleword][target]\n",
            "![altnoise][target] ``inlinenoise`` <https://autolinknoise.test>\n",
            "https://urlnoise.test\n",
            "\n",
            "[target]: https://destinationnoise.test\n",
            "\n",
            "| thing | link |\n",
            "| --- | --- |\n",
            "| tableword | <span>markupword</span> |\n",
        ),
    )
    .expect("write fixture");
    let ontology = load_default().expect("load");
    let words = scan_path(&path, &ontology).expect("scan");
    let reported: Vec<_> = words
        .iter()
        .map(|entry| (entry.word.as_str(), entry.line, entry.file.as_path()))
        .collect();
    assert_eq!(
        reported,
        [
            ("markupword", 15, path.as_path()),
            ("tableword", 15, path.as_path()),
            ("visibleword", 7, path.as_path()),
        ]
    );
}

fn tempdir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("meta-ontology-")
        .tempdir()
        .expect("tempdir")
}
