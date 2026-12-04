### Added
- Deliver checksum-addressed JavaScript kernel archives with bundled WASM, catalog and networks on automatic and instant releases; verify clean npm installation, bootstrap conformance and the installed CLI before uploading.
- Expose bundled networks to installed JavaScript consumers and document pinned release installation and npm/crates.io trusted publisher setup.
- Allow Rust consumers to embed the frozen trust kernel with default features disabled, excluding the CLI, HTTP, importer, catalog, schema and codec dependency graph while preserving the full default application.

### Fixed
- Build and deploy Pages in separate jobs with attempt-specific artifact names to avoid immediate lookup races and ambiguous artifacts on reruns.
- Recover release pushes after the version commit reaches the remote: synchronize committed files before tagging the final commit, retry only the release tag, and report actionable failures after three attempts.
