# Local verification

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` and `cargo clippy --locked -j1 --all-targets --all-features -- -D warnings` | Passed. |
| `cargo test --locked -j1` | 328 tests passed across unit, integration, and documentation targets. |
| `cargo audit --deny warnings` and `npm --prefix js audit --audit-level=low` | Passed with the repaired locks. The original Rust lock reproduced three vulnerabilities and three denied yank warnings against the current database. |
| `npm --prefix js run check` | ESLint and Prettier passed. |
| File size, change detection and pipeline status regressions | Passed. Checks cover quiet fixture diagnostics, relevant paths, invalid bases and unexpected skips. |
| Artifact extraction and npm tarball regressions | Passed. Checks cover ZIP links and unsafe paths, registry errors, token bootstrap and integrity. |
| Rust publish lookup, credential probe and version helpers | The mock endpoint checks passed. The crates.io lookup read the actual 0.19.0 metadata. The version helper compiled with warnings denied. |
| Trusted publishing setup and bootstrap | Mock checks passed for authentication selection, registration and bootstrap diagnostics. Live owner-authorized publication remains a separate verification step. |
| Pages delivery wiring | The fixture passed against the actual job dependencies and artifact name, ID, and output wiring. |
| Local hook equivalents and workflow lint | Checked staged whitespace, final newlines, conflicts, TOML, Ruby YAML, Python debug statements and added file sizes. Also ran actionlint, the repository's configured zizmor check and staged Gitleaks. |

The full Rust suite ran once locally using one build job. The PR supplies its cross-platform, real browser, package installation and cloud-run evidence through GitHub Actions. [Pull request](https://github.com/link-foundation/meta-ontology/pull/31)
