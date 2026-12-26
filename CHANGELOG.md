# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- changelog-insert-here -->






















## [0.22.0] - 2026-12-26

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

### Added

- Add a runnable example that compares controlled English expressions for exact meaning, entailment, similarity, and differences, with an accompanying case study on existing tools.

### Added

- Publishable Rust and JavaScript libraries and CLIs with a common JSON kernel interface.
- Rust and JavaScript catalog services, Docker images, and a Helm chart for either runtime.
- An ontology explorer and WebAssembly workbench built for GitHub Pages.

### Changed

- Keep implementation and tests under language-specific directories while preserving root Cargo commands.
- Validate the npm tarball, both HTTP services, the browser, and deployment artifacts in CI.

### Changed

- Keep the meaning-comparison example aligned with the Rust directory layout and verify negative inference provenance and complete closures at fact-budget boundaries.

### Added
- Deliver checksum-addressed JavaScript kernel archives with bundled WASM, catalog and networks on automatic and instant releases; verify clean npm installation, bootstrap conformance and the installed CLI before uploading.
- Expose bundled networks to installed JavaScript consumers and document pinned release installation and npm/crates.io trusted publisher setup.
- Allow Rust consumers to embed the frozen trust kernel with default features disabled, excluding the CLI, HTTP, importer, catalog, schema and codec dependency graph while preserving the full default application.

### Fixed
- Build and deploy Pages in separate jobs with attempt-specific artifact names to avoid immediate lookup races and ambiguous artifacts on reruns.
- Recover release pushes after the version commit reaches the remote: synchronize committed files before tagging the final commit, retry only the release tag, and report actionable failures after three attempts.

### Added

- Rust and JavaScript HTTP services for catalog search and kernel operations.
- A browser for the ontology graph, concept definitions, mappings, language exponents, and proof queries.
- Native container images for both HTTP services and a Helm chart.
- A repository-wide issue and pull request requirements audit.

### Added

- Parse formal and natural-language text with a Links Notation grammar and emit
  tokens from a selected parse tree. The shared host API lists alternative
  readings with their derivations and reports when the closure is incomplete.

### Fixed

- Derive a contradiction witness when a fact is both asserted and denied, so
  the internal consistency theorem reports a refuted claim.
- Let the container publisher proceed when GHCR accepts an upload and
  declines cancellation. Check both Linux architectures in the public images.

### Fixed
- Upgrade Serde past yanked versions and serde_json past RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659.
- Validate both dependency lockfiles and report failing or skipped CI checks accurately.
- Detect registry setup errors before publishing and keep installable release archives available independently.
- Preserve trailing whitespace in generated Hive Mind transcripts during repository quality checks.

### Added

- Publish stable contact and authentication credential concepts with vocabulary
  mappings and typed relationships.
- Model sensitivity assessments and redaction decisions per occurrence and
  processing context. Verify the catalog and a composition fixture from the
  installed JavaScript archive.

### Security

- Update the locked `serde_json` version to address RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650.

### Added

- Define ordered, nested concept references alongside prose in Links Notation.
  Walk recursive definitions with repeated argument positions preserved.
  Catalog validation reports each unresolved reference with its file, defining
  concept and child path (`MO010`).

## [0.21.0] - 2026-12-14

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

### Added

- Add a runnable example that compares controlled English expressions for exact meaning, entailment, similarity, and differences, with an accompanying case study on existing tools.

### Added

- Publishable Rust and JavaScript libraries and CLIs with a common JSON kernel interface.
- Rust and JavaScript catalog services, Docker images, and a Helm chart for either runtime.
- An ontology explorer and WebAssembly workbench built for GitHub Pages.

### Changed

- Keep implementation and tests under language-specific directories while preserving root Cargo commands.
- Validate the npm tarball, both HTTP services, the browser, and deployment artifacts in CI.

### Changed

- Keep the meaning-comparison example aligned with the Rust directory layout and verify negative inference provenance and complete closures at fact-budget boundaries.

### Added
- Deliver checksum-addressed JavaScript kernel archives with bundled WASM, catalog and networks on automatic and instant releases; verify clean npm installation, bootstrap conformance and the installed CLI before uploading.
- Expose bundled networks to installed JavaScript consumers and document pinned release installation and npm/crates.io trusted publisher setup.
- Allow Rust consumers to embed the frozen trust kernel with default features disabled, excluding the CLI, HTTP, importer, catalog, schema and codec dependency graph while preserving the full default application.

### Fixed
- Build and deploy Pages in separate jobs with attempt-specific artifact names to avoid immediate lookup races and ambiguous artifacts on reruns.
- Recover release pushes after the version commit reaches the remote: synchronize committed files before tagging the final commit, retry only the release tag, and report actionable failures after three attempts.

### Added

- Rust and JavaScript HTTP services for catalog search and kernel operations.
- A browser for the ontology graph, concept definitions, mappings, language exponents, and proof queries.
- Native container images for both HTTP services and a Helm chart.
- A repository-wide issue and pull request requirements audit.

### Added

- Parse formal and natural-language text with a Links Notation grammar and emit
  tokens from a selected parse tree. The shared host API lists alternative
  readings with their derivations and reports when the closure is incomplete.

### Fixed

- Derive a contradiction witness when a fact is both asserted and denied, so
  the internal consistency theorem reports a refuted claim.
- Let the container publisher proceed when GHCR accepts an upload and
  declines cancellation. Check both Linux architectures in the public images.

### Fixed
- Upgrade Serde past yanked versions and serde_json past RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659.
- Validate both dependency lockfiles and report failing or skipped CI checks accurately.
- Detect registry setup errors before publishing and keep installable release archives available independently.
- Preserve trailing whitespace in generated Hive Mind transcripts during repository quality checks.

### Added

- Publish stable contact and authentication credential concepts with vocabulary
  mappings and typed relationships.
- Model sensitivity assessments and redaction decisions per occurrence and
  processing context. Verify the catalog and a composition fixture from the
  installed JavaScript archive.

### Security

- Update the locked `serde_json` version to address RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650.

## [0.20.0] - 2026-12-13

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

### Added

- Add a runnable example that compares controlled English expressions for exact meaning, entailment, similarity, and differences, with an accompanying case study on existing tools.

### Added

- Publishable Rust and JavaScript libraries and CLIs with a common JSON kernel interface.
- Rust and JavaScript catalog services, Docker images, and a Helm chart for either runtime.
- An ontology explorer and WebAssembly workbench built for GitHub Pages.

### Changed

- Keep implementation and tests under language-specific directories while preserving root Cargo commands.
- Validate the npm tarball, both HTTP services, the browser, and deployment artifacts in CI.

### Changed

- Keep the meaning-comparison example aligned with the Rust directory layout and verify negative inference provenance and complete closures at fact-budget boundaries.

### Added
- Deliver checksum-addressed JavaScript kernel archives with bundled WASM, catalog and networks on automatic and instant releases; verify clean npm installation, bootstrap conformance and the installed CLI before uploading.
- Expose bundled networks to installed JavaScript consumers and document pinned release installation and npm/crates.io trusted publisher setup.
- Allow Rust consumers to embed the frozen trust kernel with default features disabled, excluding the CLI, HTTP, importer, catalog, schema and codec dependency graph while preserving the full default application.

### Fixed
- Build and deploy Pages in separate jobs with attempt-specific artifact names to avoid immediate lookup races and ambiguous artifacts on reruns.
- Recover release pushes after the version commit reaches the remote: synchronize committed files before tagging the final commit, retry only the release tag, and report actionable failures after three attempts.

### Added

- Rust and JavaScript HTTP services for catalog search and kernel operations.
- A browser for the ontology graph, concept definitions, mappings, language exponents, and proof queries.
- Native container images for both HTTP services and a Helm chart.
- A repository-wide issue and pull request requirements audit.

### Added

- Parse formal and natural-language text with a Links Notation grammar and emit
  tokens from a selected parse tree. The shared host API lists alternative
  readings with their derivations and reports when the closure is incomplete.

### Fixed

- Derive a contradiction witness when a fact is both asserted and denied, so
  the internal consistency theorem reports a refuted claim.
- Let the container publisher proceed when GHCR accepts an upload and
  declines cancellation. Check both Linux architectures in the public images.

### Added

- Publish stable contact and authentication credential concepts with vocabulary
  mappings and typed relationships.
- Model sensitivity assessments and redaction decisions per occurrence and
  processing context. Verify the catalog and a composition fixture from the
  installed JavaScript archive.

### Security

- Update the locked `serde_json` version to address RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650.

## [0.19.0] - 2026-12-07

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

### Added

- Add a runnable example that compares controlled English expressions for exact meaning, entailment, similarity, and differences, with an accompanying case study on existing tools.

### Added

- Publishable Rust and JavaScript libraries and CLIs with a common JSON kernel interface.
- Rust and JavaScript catalog services, Docker images, and a Helm chart for either runtime.
- An ontology explorer and WebAssembly workbench built for GitHub Pages.

### Changed

- Keep implementation and tests under language-specific directories while preserving root Cargo commands.
- Validate the npm tarball, both HTTP services, the browser, and deployment artifacts in CI.

### Changed

- Keep the meaning-comparison example aligned with the Rust directory layout and verify negative inference provenance and complete closures at fact-budget boundaries.

### Added
- Deliver checksum-addressed JavaScript kernel archives with bundled WASM, catalog and networks on automatic and instant releases; verify clean npm installation, bootstrap conformance and the installed CLI before uploading.
- Expose bundled networks to installed JavaScript consumers and document pinned release installation and npm/crates.io trusted publisher setup.
- Allow Rust consumers to embed the frozen trust kernel with default features disabled, excluding the CLI, HTTP, importer, catalog, schema and codec dependency graph while preserving the full default application.

### Fixed
- Build and deploy Pages in separate jobs with attempt-specific artifact names to avoid immediate lookup races and ambiguous artifacts on reruns.
- Recover release pushes after the version commit reaches the remote: synchronize committed files before tagging the final commit, retry only the release tag, and report actionable failures after three attempts.

### Added

- Rust and JavaScript HTTP services for catalog search and kernel operations.
- A browser for the ontology graph, concept definitions, mappings, language exponents, and proof queries.
- Native container images for both HTTP services and a Helm chart.
- A repository-wide issue and pull request requirements audit.

### Added

- Parse formal and natural-language text with a Links Notation grammar and emit
  tokens from a selected parse tree. The shared host API lists alternative
  readings with their derivations and reports when the closure is incomplete.

### Fixed

- Derive a contradiction witness when a fact is both asserted and denied, so
  the internal consistency theorem reports a refuted claim.
- Let the container publisher proceed when GHCR accepts an upload and
  declines cancellation. Check both Linux architectures in the public images.

## [0.18.0] - 2026-12-05

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

### Added

- Add a runnable example that compares controlled English expressions for exact meaning, entailment, similarity, and differences, with an accompanying case study on existing tools.

### Added

- Publishable Rust and JavaScript libraries and CLIs with a common JSON kernel interface.
- Rust and JavaScript catalog services, Docker images, and a Helm chart for either runtime.
- An ontology explorer and WebAssembly workbench built for GitHub Pages.

### Changed

- Keep implementation and tests under language-specific directories while preserving root Cargo commands.
- Validate the npm tarball, both HTTP services, the browser, and deployment artifacts in CI.

### Changed

- Keep the meaning-comparison example aligned with the Rust directory layout and verify negative inference provenance and complete closures at fact-budget boundaries.

### Added
- Deliver checksum-addressed JavaScript kernel archives with bundled WASM, catalog and networks on automatic and instant releases; verify clean npm installation, bootstrap conformance and the installed CLI before uploading.
- Expose bundled networks to installed JavaScript consumers and document pinned release installation and npm/crates.io trusted publisher setup.
- Allow Rust consumers to embed the frozen trust kernel with default features disabled, excluding the CLI, HTTP, importer, catalog, schema and codec dependency graph while preserving the full default application.

### Fixed
- Build and deploy Pages in separate jobs with attempt-specific artifact names to avoid immediate lookup races and ambiguous artifacts on reruns.
- Recover release pushes after the version commit reaches the remote: synchronize committed files before tagging the final commit, retry only the release tag, and report actionable failures after three attempts.

### Added

- Rust and JavaScript HTTP services for catalog search and kernel operations.
- A browser for the ontology graph, concept definitions, mappings, language exponents, and proof queries.
- Native container images for both HTTP services and a Helm chart.
- A repository-wide issue and pull request requirements audit.

## [0.17.0] - 2026-12-04

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

### Added

- Add a runnable example that compares controlled English expressions for exact meaning, entailment, similarity, and differences, with an accompanying case study on existing tools.

### Changed

- Keep the meaning-comparison example aligned with the Rust directory layout and verify negative inference provenance and complete closures at fact-budget boundaries.

### Added

- Rust and JavaScript HTTP services for catalog search and kernel operations.
- A browser for the ontology graph, concept definitions, mappings, language exponents, and proof queries.
- Native container images for both HTTP services and a Helm chart.
- A repository-wide issue and pull request requirements audit.

## [0.16.0] - 2026-12-04

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

### Added

- Add a runnable example that compares controlled English expressions for exact meaning, entailment, similarity, and differences, with an accompanying case study on existing tools.

### Added

- Rust and JavaScript HTTP services for catalog search and kernel operations.
- A browser for the ontology graph, concept definitions, mappings, language exponents, and proof queries.
- Native container images for both HTTP services and a Helm chart.
- A repository-wide issue and pull request requirements audit.

## [0.15.0] - 2026-12-04

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

### Added

- Add a binary-link example for scoped theory signatures, formulas, finite models, and mappings, with native and WebAssembly round trips.

## [0.14.0] - 2026-12-03

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

### Added

- Opt-in semantic identity for grounded inspection, rule execution, and proof replay in Rust and WebAssembly. Class-based equality and pair construction preserve the original occurrences, scoped admissions, and source provenance.

## [0.13.0] - 2026-12-03

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

### Added

- Add a grounded duplet profile with exact and recursive structural comparisons, explicit orientation and theory admission, bounded proof execution, and replayable receipts across Rust and WebAssembly.
- Add a topology-based JSON interchange, foundation examples, and a case study with reproducible compatibility and link-count measurements.

## [0.12.0] - 2026-12-03

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

### Added
- Frozen duplet trust kernel (`src/kernel/`): duplet storage and indexing, associative pattern matching, cycle-safe bisimulation with canonical normalization and content-addressed hashing, and context-relative four-valued evaluation with explicit `unknown` / `resource-bound` verdicts.
- English-seeded `.lino` bootstrap network and self-hosted operational semantics; set theories (ZFC, AFA), RDF/RDFS, OWL 2 RL and dependent type theory encoded as `.lino` data under `networks/`.
- Deterministic provenance-preserving `merge` with policy-driven context isolation of conflicting axioms.
- Lossless lexicon-based rewriting of networks into other language bases (Russian and Spanish lexicons shipped).
- `.lino` conformance corpus (`networks/conformance/`) and a JSON command API shared by the native CLI (`meta-ontology kernel ...`), the WASM build (`wasm/`) and the Node runner (`js/`), with a CI job checking Rust/JS parity.
- Foundations as data: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by a foundation network. The simple core is the default (`networks/kernel/foundation.lino`); five more are shipped under `networks/foundations/`, and `meta-ontology kernel foundation` reports the active one.
- Proofs about the ontology itself: `meta-ontology kernel entails` proves a statement about every matching link, and `networks/theorems/self.lino` states eleven theorems the ontology proves about itself.
- Importers for nine published formats (N-Triples, N-Quads, Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet, FrameNet XML) and for plain text outside the kernel (`src/import/`, `meta-ontology kernel import` / `formats`), and an alignment network (`networks/alignments/upper.lino`) that joins the top classes of the published ontologies.
- `meta-ontology kernel export` (and the API command `export`) writes any network, foreign inputs included, as N-Triples, N-Quads, Turtle or JSON-LD; a description is a triple, every other link (a rule, a definition, the `p: namespace 'IRI'` link an import adds for each prefix it used) is written whole, and importing the export gives the same links back.
- The table of prefixes the importers name namespaces with is a network (`networks/prefixes/well-known.lino`) and can be replaced (`--prefix-table`, API `prefix_table`).
- `meta-ontology kernel merge --spill DIR` merges on disk, one input at a time and one bucket of links at a time, so dumps larger than memory merge into one network: every published source with the Gene Ontology, English WordNet and OpenCyc, 13,886,351 facts, in 1.6 GB.
- Parsing as rules: `--format text` reads lines into tokens between positions, and the chart parser `networks/grammar/parser.lino` (six rules) parses them under a grammar that is data and names the category a line starts with (`networks/grammar/en.lino`, `ru.lino`, `es.lino`, `arithmetic.lino`, with categories in the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.`); a token is `(p ((token w) q))` and its word has a `shape` (`word`, `numeral`, `symbol`); a line is read in graphemes, so a combining mark (an accent written apart, a vowel sign) stays in its word; `networks/conformance/parsing.lino` checks it, and the lexicons name every word of the parser and the grammars.
- A definition and what describes a name are different links: a name is defined once, by the link it cannot exist without (`name: source target`), and what describes it is indented under it and stored as the anonymous link `(name (property value))`. `and` defines a conjunction, `or` defines a union type, and their block, duplet, prefix and infix spellings read as the same links. The reader refuses an empty definition, a group under a bare name and `and` or `or` between plain names; `meta-ontology kernel lint` reports a name defined twice and `meta-ontology kernel normalize` writes the default layout. The forms that were tried and given up are documented as bad, better and best in `docs/case-studies/issue-11/lessons.md`.
- npm package `meta-ontology-kernel` (`js/`): the kernel as one WebAssembly module with a loader that has no dependencies; CI packs it, installs it elsewhere and asks the packed kernel.
- Russian and Spanish lexicons that name every word of every shipped network.
- Test that every word of every definition in `data/` is a concept or an allowed word.
- Case study for issue #11 and the ecosystem foundation audit under `docs/case-studies/`.

### Changed
- The concept dictionary under `data/` is written in the notation of `networks/` (`thing: concept thing` with `label Thing` and the rest of what describes the concept indented under it) and read by the kernel's reader. Files in the earlier spellings still load and mean the same.
- A mapping names a foreign term the way the importers write it (`schema.Thing`, `owl.Thing`, `wd.Q35120`, `sumo.Entity`) and is indented under its concept; `data/mappings.lino` is gone. The concepts `relation`, `reference`, `name`, `type` and `term` gained mappings.
- `meta-ontology kernel lint` reads a document one top-level statement at a time and holds its text once, instead of one tree of the whole document and three copies of the text: the 36 MB merge of the published ontologies is linted in 52 MB instead of 1,251 MB, and the 607 MB merge of every published ontology (15,308,570 lines) in 66 s at 1,024 MB.
- A foundation's bindings are the descriptions in the contexts that define it: a word of another network that shares its name (`small` in a grammar) no longer rebinds it, and a network rebinds a shipped foundation by stating its definition again.
- Exponent tables are kernel lexicons with the words in the script of their language, and a language and its exponents are read the same whatever the order of the files and of the lines in them.
- `REQUIREMENTS.md`, `ROADMAP.md`, `README.md` and `docs/plan/` describe one vision: the kernel is the foundation, the dictionary is a network on it.

## [0.11.0] - 2026-11-16

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

### Fixed
- Refresh and commit Cargo.lock with automated release version bumps so publishing does not leave an uncommitted package version change.
- Restore the environment import required by the release version helper.

## [0.10.0] - 2026-10-30

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

### Changed
- Prefer GitHub Actions trusted publishing for automatic and manual crates.io releases, retaining registry token secrets as a fallback scoped to the publish steps.

## [0.9.0] - 2026-07-27

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

### Added

- Added an OpenMetadata-inspired catalog contract backed by `meta-language`,
  including stable identities, typed relationships, provenance, governance,
  layered diagnostics, deterministic import plans, JSON Schema interchange,
  fixture ingestion with checkpoints, and linear search.
- Added CLI commands for validation, JSON/schema export, import dry runs, and
  catalog search, with unit, integration, and example coverage.
- Added the issue 5 case study, primary-source inventory, requirement map, and
  explicit decision gates for deferred service-scale components.
- Raised the minimum supported Rust version to 1.88 because
  `meta-language` 0.54's dependency graph uses Rust 2024 let chains.

## [0.8.0] - 2026-04-27

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

### Fixed
- Make release scripts resolve the publishable crate manifest when the repository root uses a Cargo workspace manifest.

### Added
- First prototype (MVP) of the meta-ontology project (resolves #1).
- Seed data: 65 NSM semantic primes, ~25 self-referential lino primes,
  cross-ontology mappings to Schema.org / OWL / SUMO / Wikidata, English
  exponents (full) plus Spanish and Russian (full).
- `meta-ontology` library with `Ontology`, `Concept`, `Definition`, and
  `Mapping` types, plus a loader that parses `.lino` files and a word
  scanner that backs the CI coverage check.
- `meta-ontology` CLI binary with `list`, `show`, `check-words`, and
  `langs` subcommands.
- `REQUIREMENTS.md`, `ROADMAP.md`, and `docs/plan/` with detailed,
  per-slice implementation instructions.
- Deep case-study analysis in `docs/case-studies/issue-1/` (research
  notes on NSM, popular world ontologies, and the link-foundation
  crates).
- CI workflow step `Ontology Word Coverage` that fails the build if
  `README.md` contains a word that is not in the ontology and not on
  the allow-list.

### Changed
- Renamed the package from `example-sum-package-name` to `meta-ontology`
  and rewrote the README to describe the project.

### Removed
- Template-only `sum` example and its tests.

### Fixed
- Decoupled GitHub Pages documentation deployment from package release publication.

## [0.7.0] - 2026-04-14

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

### Fixed

- Change detection script now uses per-commit diff instead of full PR diff, so commits touching only non-code files correctly skip CI jobs even when earlier commits in the same PR changed code files

## [0.6.0] - 2026-04-13

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fix publish steps overriding workflow-level CARGO_TOKEN fallback, breaking CARGO_REGISTRY_TOKEN-only configurations (#32)
- Fix non-fast-forward push failures in multi-workflow repos by adding fetch/rebase and push retry logic (#31)
- Add mono-repo path support to check-changelog-fragment.rs, check-version-modification.rs, and create-changelog-fragment.rs
- Add `!cancelled()` guard to test job condition to respect workflow cancellation

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

## [0.5.0] - 2026-04-13

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

### Fixed
- Fixed unsupported look-ahead regex in `create-github-release.rs` that caused a panic when parsing CHANGELOG.md. Replaced with a two-step approach using only features supported by Rust's `regex` crate.

### Changed
- Restructured example application as a simple CLI sum calculator using `lino-arguments`
- Renamed default package to `example-sum-package-name` with Unlicense license
- Reorganized test structure: `tests/unit/sum.rs`, `tests/integration/sum.rs`, `tests/unit/ci-cd/`
- Converted experiment scripts into proper unit tests in `tests/unit/ci-cd/changelog_parsing.rs`
- Added CI/CD skip logic for template default package name `example-sum-package-name`
- Updated README.md badges and documentation

## [0.4.0] - 2026-04-13

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Added

- Cache `restore-keys` for partial cache hits across all workflow jobs
- Explicit `token` parameter in checkout for release jobs
- Code coverage job with `cargo-llvm-cov` and Codecov integration
- Codecov badge in README.md
- Pre-release version support (e.g., `0.1.0-beta.1`) in version parsing
- `--release-label` parameter for multi-language release disambiguation
- `ensure_version_exceeds_published()` logic to prevent publishing duplicate versions
- `get_max_published_version()` to query highest non-yanked version from crates.io
- `max_published_version` output from check-release-needed for downstream use
- Version fallback logic in auto-release Create GitHub Release step

### Changed

- Updated `actions/checkout` from v4 to v6
- Updated `actions/cache` from v4 to v5
- Updated `peter-evans/create-pull-request` from v7 to v8
- Made `publish-crate.rs` fail (exit 1) when version already exists on crates.io
- Improved `create-github-release.rs` to check combined stdout+stderr and detect "Validation Failed"

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

## [0.3.0] - 2026-04-13

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

### Fixed

- Fixed `version-and-commit.rs` to check crates.io instead of git tags for determining if a version is already released
- This prevents the release pipeline from getting stuck when git tags exist without corresponding crates.io publication

### Added

- Added `--tag-prefix` support to `version-and-commit.rs` for multi-language repository compatibility
- Added crates.io and docs.rs badges to README.md
- Added automatic crates.io and docs.rs badge injection in GitHub release notes
- Added documentation deployment job to CI/CD pipeline (deploys to GitHub Pages after release)
- Added case study documentation for issue #25

## [0.2.0] - 2026-03-11

### Added
- Changeset-style fragment format with frontmatter for specifying version bump type
- New `get-bump-type.mjs` script to automatically determine version bump from fragments
- Automatic version bumping on merge to main based on changelog fragments
- Detailed documentation for the changelog fragment system in `changelog.d/README.md`

### Changed
- Updated `collect-changelog.mjs` to strip frontmatter when collecting fragments
- Updated `version-and-commit.mjs` to handle frontmatter in fragments
- Enhanced release workflow to automatically determine bump type from changesets

### Changed
- Add `detect-changes` job with cross-platform `detect-code-changes.mjs` script
- Make lint job independent of changelog check (runs based on file changes only)
- Allow docs-only PRs without changelog fragment requirement
- Handle changelog check 'skipped' state in dependent jobs
- Exclude `changelog.d/`, `docs/`, `experiments/`, `examples/` folders and markdown files from code changes detection

### Fixed
- Fixed README.md to correctly reference Node.js scripts (`.mjs`) instead of Python scripts (`.py`)
- Updated project structure in README.md to match actual script files in `scripts/` directory
- Fixed example code in README.md that had invalid Rust with two `main` functions

### Added

- Added crates.io publishing support to CI/CD workflow
- Added `release_mode` input with "instant" and "changelog-pr" options for manual releases
- Added `--tag-prefix` and `--crates-io-url` options to create-github-release.mjs script
- Added comprehensive case study documentation for Issue #11 in docs/case-studies/issue-11/

### Changed

- Changed changelog fragment check from warning to error (exit 1) to enforce changelog requirements
- Updated job conditions with `always() && !cancelled()` to fix workflow_dispatch job skipping issue
- Renamed manual-release job to "Instant Release" for clarity

### Fixed

- Fixed deprecated `::set-output` GitHub Actions command in version-and-commit.mjs
- Fixed workflow_dispatch triggering issues where lint/build/release jobs were incorrectly skipped

### Fixed

- Fixed changelog fragment check to validate that a fragment is **added in the PR diff** rather than just checking if any fragments exist in the directory. This prevents the check from incorrectly passing when there are leftover fragments from previous PRs that haven't been released yet.

### Changed

- Converted shell scripts in `release.yml` to cross-platform `.mjs` scripts for improved portability and performance:
  - `check-changelog-fragment.mjs` - validates changelog fragment is added in PR diff
  - `git-config.mjs` - configures git user for CI/CD
  - `check-release-needed.mjs` - checks if release is needed
  - `publish-crate.mjs` - publishes package to crates.io
  - `create-changelog-fragment.mjs` - creates changelog fragments for manual releases
  - `get-version.mjs` - gets current version from Cargo.toml

### Added

- Added `check-version-modification.mjs` script to detect manual version changes in Cargo.toml
- Added `version-check` job to CI/CD workflow that runs on pull requests
- Added skip logic for automated release branches (changelog-manual-release-*, changeset-release/*, release/*, automated-release/*)

### Changed

- Version modifications in Cargo.toml are now blocked in pull requests to enforce automated release pipeline

### Added

- Added support for `CARGO_REGISTRY_TOKEN` as alternative to `CARGO_TOKEN` for crates.io publishing
- Added case study documentation for Issue #17 (yargs reserved word and dual token support)

### Changed

- Updated workflow to use fallback logic: `${{ secrets.CARGO_REGISTRY_TOKEN || secrets.CARGO_TOKEN }}`
- Improved publish-crate.mjs to check both `CARGO_REGISTRY_TOKEN` and `CARGO_TOKEN` environment variables
- Added warning message when neither token is set

### Added
- New `scripts/rust-paths.mjs` utility for automatic Rust package root detection
- Support for both single-language and multi-language repository structures in all CI/CD scripts
- Configuration options via `--rust-root` CLI argument and `RUST_ROOT` environment variable
- Comprehensive case study documentation in `docs/case-studies/issue-19/`

### Changed
- Updated all release scripts to use the new path detection utility:
  - `scripts/bump-version.mjs`
  - `scripts/check-release-needed.mjs`
  - `scripts/collect-changelog.mjs`
  - `scripts/get-bump-type.mjs`
  - `scripts/get-version.mjs`
  - `scripts/publish-crate.mjs`
  - `scripts/version-and-commit.mjs`

### Changed

- **check-release-needed.mjs**: Now checks crates.io API directly instead of git tags to determine if a version is already released. This prevents false positives where git tags exist but the package was never actually published to crates.io.

### Added

- **CI/CD Troubleshooting Guide**: New documentation at `docs/ci-cd/troubleshooting.md` covering common issues like skipped jobs, false positive version checks, publishing failures, and secret configuration.

- **Enhanced Error Handling in publish-crate.mjs**: Added specific detection and helpful error messages for authentication failures, including guidance on secret configuration and workflow setup.

- **Case Study Documentation**: Added comprehensive case study at `docs/case-studies/issue-21/` analyzing CI/CD failures from browser-commander repository (issues #27, #29, #31, #33) with timeline, root causes, and lessons learned.

### Fixed

- **Prevent False Positive Version Checks**: The release workflow now correctly identifies unpublished versions by checking crates.io instead of relying on git tags, which can exist without the package being published.

### Changed

- Translated all CI/CD scripts from JavaScript (.mjs) to Rust (.rs) using rust-script
- Scripts now use native Rust with rust-script for execution in shell
- Removed Node.js dependency from CI/CD pipeline
- Updated GitHub Actions workflow to use rust-script instead of node
- Updated README and CONTRIBUTING documentation with new script references

## [0.1.0] - 2025-01-XX

### Added

- Initial project structure
- Basic example functions (add, multiply, delay)
- Comprehensive test suite
- Code quality tools (rustfmt, clippy)
- Pre-commit hooks configuration
- GitHub Actions CI/CD pipeline
- Changelog fragment system (similar to Changesets/Scriv)
- Release automation (GitHub releases)
- Template structure for AI-driven Rust development