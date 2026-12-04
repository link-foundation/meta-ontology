# 07 — CI word‑coverage check (R5, R6)

Goal: fail any pull request that introduces a human‑language word that is
neither a concept in the ontology nor on the explicit allow‑list.

This is the differentiating feature that makes this project a
*meta*‑ontology rather than a normal ontology.

## How it works

```
                   ┌──────────────────────┐
                   │ Markdown files       │
                   │  (prose and the      │
                   │   text of links)     │
                   └──────────┬───────────┘
                              │
                  words::scan_path
                              │
                              ▼
                ┌──────────────────────────┐
                │ candidate words          │
                │ (lowercased, lemmatised) │
                └──────────┬───────────────┘
                           │
                ┌──────────┴────────────────┐
                │                           │
        ontology concept?           on allowlist?
                │                           │
                ▼                           ▼
            keep                          keep
                                            │
                ▼                           ▼
            (others) ──────────► report as unknown
```

Anything that survives the two filters is reported with file:line and the
process exits with 1.

## What is checked today, exactly

| Text | Checked by | State |
|---|---|---|
| `README.md` | CI job "Ontology Word Coverage" | every word covered |
| Every word of every definition in `data/` | test `every_word_of_a_definition_is_a_concept_or_an_allowed_word` (runs in `cargo test`, so on every platform of the CI matrix) | every word covered |
| A word that is both a concept and an allowed word | test `no_concept_is_also_an_allowed_word` | none |
| Every other Markdown file | nothing yet | `check-words .` reports about 3,500 distinct words, most of them in the changelog and the research notes of the case studies |
| Rust doc comments, labels in `.lino` files | nothing; the scanner reads Markdown only | not measured |

So R6 (the check exists and blocks a pull request) is met, and R5 (every
word of the repository is covered) is met for the README and for the
dictionary itself, not for the whole repository. Closing that gap is the
exit criterion of milestone M1 in [`ROADMAP.md`](../../ROADMAP.md).

## Where it runs

1. **Locally**: `cargo run -- check-words README.md`, or `check-words .` to
   see everything that is still uncovered.
2. **CI**: the job below in `.github/workflows/release.yml`.

The check is not a pre‑commit hook; `.pre-commit-config.yaml` runs the
formatter, the linter and the tests, and the tests include the two
dictionary tests of the table above.

## CI integration

Following the conventions documented in
[docs/case-studies/template-issue-11/README.md](../case-studies/template-issue-11/README.md),
a failure is an error with exit code 1 (not a warning with 0), so pull
requests are actually blocked.

```yaml
# === ONTOLOGY COVERAGE CHECK ===
ontology-coverage:
  name: Ontology Word Coverage
  runs-on: ubuntu-latest
  needs: [detect-changes]
  steps:
    - uses: actions/checkout@v6
    - uses: dtolnay/rust-toolchain@stable
    - name: Build CLI
      run: cargo build --bin meta-ontology
    - name: Check word coverage of README.md
      run: cargo run --bin meta-ontology -- check-words README.md
```

(The cache step and the `if:` condition are left out here; the job runs on
every push and whenever Rust sources or documents change.)

## What is a "word"?

The scanner does not consider these as human‑language words and skips them
silently:

- Code spans and fenced code blocks in Markdown.
- Markdown link targets and images.
- HTML tags.
- Bare addresses (`https://...`).
- Numbers and single letters.

It does not enter the folders `.git`, `.github`, `target`, `node_modules`,
`data`, `scripts`, `experiments`, `examples`, `changelog.d`, `tests` and
`ci-logs` when it walks a folder.

What *is* scanned: Markdown prose and the text of links.

## Allow‑list

`data/allowlist.lino` (proper nouns and terms) and
`data/allowlist-english.lino` (common English words) live in version
control. Each entry is one definition in the notation of the rest of the
data:

```
github: allowlist proper noun GitHub
the: allowlist english article
```

Adding to the allow‑list is a normal code review — and the reason after
`allowlist` is mandatory. Over time the allow‑list shrinks as more concepts
enter the ontology; M1 has a "no allowed English word inside `data/`" goal.

## Performance

- The scan happens in‑process; no shelling out.
- The whole repository scans in well under a second.

## Known limits (scheduled for M1)

- Lemmatisation strips trivial English endings (`-ies`, `-es`, `-s`, `-ed`,
  `-ing`, `-ly`). "ontologies" and "ontology" map to the same key;
  "indices" and "index" do not.
- Only English is scanned. The lexicons name every word of the networks in
  Russian and Spanish, so prose in those languages can be checked once the
  scanner takes a language.
- The Markdown reading is line patterns; a full CommonMark parser
  (`pulldown-cmark`) is on the M1 list.
- Rust doc comments and the labels in `.lino` files are not scanned.

## Tests

- `rust/tests/unit/words.rs` — fixture inputs, expected token outputs.
- `rust/tests/unit/dictionary.rs` — the two dictionary tests named above.
- `rust/tests/integration/cli.rs` — runs `check-words` on a covered text and on a
  text with one deliberately unknown word, asserts exit code and message.
