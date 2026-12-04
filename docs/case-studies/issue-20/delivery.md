# Multi-language delivery audit

Issue #21 refers to the current
[Hive Mind CI/CD guide](https://github.com/link-assistant/hive-mind/blob/main/docs/CI-CD-BEST-PRACTICES.md).
The source and deployment checks in this repository have the following
coverage.

| Practice | Evidence and remaining work |
| --- | --- |
| Relevant changes and fast feedback | Draft change detection inspects the latest commit. Ready pull requests inspect the full tested merge and recognize browser, ontology data, container, and lockfile changes. The workflow tests both modes with a synthetic merge. The image workflow matches package, runtime, graph data and chart paths. The current kernel parity job also runs on docs-only changes. Splitting browser, wasm, native API and packaging steps by transitive inputs would remove that cost. |
| File size and static analysis | Rust formatting and Clippy are enforced. The browser build checks its production graph and the browser checked-use flow. A JavaScript formatter and static lint, repository-wide file-size ratchet and dependency policy are open. |
| Merge result and concurrency | PR checks run on GitHub's merge ref. Later runs for the same ref cancel older ones. A ready-for-review event re-runs both workflows where applicable. |
| Change logs and publication | Rust uses the existing changeset-based release workflow. The new package artifact is packed and exercised before distribution. The release workflow has an independent npm mode for authorized publication on main. The npm account will need a first release or an existing package and a trusted publisher entry for repository `link-foundation/meta-ontology` and workflow `release.yml`. Release to GitHub Pages runs separately. |
| Hooks | The Rust hooks in `.pre-commit-config.yaml` cover formatting, Clippy and tests. The generic file checks cover conflict markers, trailing whitespace, final newlines, YAML, TOML and file size. The Helm chart needs templating before its generated YAML can be validated. |
| Documentation | README vocabulary and Rust docs are built in CI. The browser tests its built artifacts at a nested base path. Full prose coverage, stale-link checking and repository-wide source-based documentation validation remain open. |
| Multiple architectures | Native Ubuntu amd64 and arm64 jobs build both runtimes and run HTTP smoke requests. Publishing the combined manifests waits for both smoke jobs and Helm validation. |
| Workflow lint and dependencies | The actionlint image checks workflow syntax, actions expressions, and shell scripts. The separate delivery job audits both npm lockfiles at the high severity threshold. Dedicated secret-scanning feedback, Rust advisory checks and publication-permission probes still need coverage. |
