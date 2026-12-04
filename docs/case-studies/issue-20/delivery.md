# Multi-language delivery audit

Issue #21 refers to the current
[Hive Mind CI/CD guide](https://github.com/link-assistant/hive-mind/blob/main/docs/CI-CD-BEST-PRACTICES.md).
The source and deployment checks in this repository have the following
coverage.

| Practice | Evidence and remaining work |
| --- | --- |
| Relevant changes and fast feedback | Draft change detection inspects the latest commit. Ready pull requests inspect the full tested merge and recognize browser, ontology data, container, and lockfile changes. The workflow tests both modes with a synthetic merge. The image workflow matches package, runtime, graph data and chart paths. The current kernel parity job also runs on docs-only changes. Splitting browser, wasm, native API and packaging steps by transitive inputs would remove that cost. |
| File size and static analysis | Rust formatting and Clippy are enforced. The tracked-file check limits Rust, JS, CSS and HTML to 1,000 lines and Markdown to 2,500 lines. The generated changelog accumulates releases and is exempt. Prettier checks JavaScript, JSX, CSS and HTML. ESLint checks the Node and browser sources with recommended rules and the same line limit. The parity job waits for these checks. A policy for accepting dependency updates remains open. |
| Merge result and concurrency | PR checks run on GitHub's merge ref. Later runs for the same ref cancel older ones. A ready-for-review event re-runs both workflows where applicable. |
| Change logs and publication | Rust uses the existing changeset-based release workflow. The new package artifact is packed and exercised before distribution. The release workflow has an independent npm mode for authorized publication on main. The npm account will need a first release or an existing package and a trusted publisher entry for repository `link-foundation/meta-ontology` and workflow `release.yml`. Release to GitHub Pages runs separately. |
| Hooks | The Rust hooks in `.pre-commit-config.yaml` cover formatting, Clippy and tests. The JavaScript hook runs the same formatting and lint gate as CI. The generic file checks cover conflict markers, trailing whitespace, final newlines, YAML, TOML and file size. The Helm chart needs templating before its generated YAML can be validated. |
| Documentation | CI checks README vocabulary and required sections, internal links and anchors in all tracked Markdown, and the Rust API docs. The browser tests its built artifacts at a nested base path. The [external link audit](#external-link-audit) recorded the live results and remaining failures. Full prose coverage and repository-wide source-based documentation validation remain open. |
| Multiple architectures | Native Ubuntu amd64 and arm64 jobs cache each runtime independently and run HTTP smoke requests. Publishing the combined manifests waits for both smoke jobs and Helm validation. After publication, the workflow drops registry credentials and checks that both architectures are listed in each public manifest. |
| Workflow lint and dependencies | A dedicated workflow runs actionlint with shellcheck and emits zizmor annotations at medium confidence and above. Action references use commit or image digests, the release workflow defaults to read permissions, and shell steps receive release inputs through environment variables. The crates.io bootstrap step has a scoped exception because initial publication precedes trusted publisher setup. Gitleaks scans the tested commit history with secret values redacted. A weekly workflow audits Cargo.lock and both npm lockfiles and also runs on PRs that change them. The audit removed the `rustix` 1.1.4 unsoundness advisory and the yanked `pin-project-lite` 0.2.17. Registry write-permission probes are still open. |

The lower-confidence audit reports that the automatic and instant release
jobs retain checkout credentials for version commits and tags. Those jobs
do not upload checkout artifacts. The changelog PR uses a pinned action to
handle branch updates and cleanup.

All runner jobs have explicit time limits, and workflow lint checks a
30-minute ceiling. The completed Windows and kernel runs used about three
minutes each. The two native image jobs used under six minutes each.

## External link audit

On 2026-12-04 the link checker reported 27 failures across 718 HTTP(S)
references in tracked Markdown, counting repeated references separately.
Updating moved references for OpenLineage, Doublets, wasm-pack, and cdxgen,
and using the current NSM English chart, reduced the count to 21. The
second scan verified 697 references and received 13 HTTP 403 responses and
eight HTTP 404 responses. The 403 responses need independent verification.
The 404 responses are for two Pages deployment targets, five historical
GitHub Actions URLs, and one third-party article cited by a case study.
The Pages paths can be checked after deployment. The case studies retain the
original Actions URLs so readers can identify the runs from the record.

Run the online check from the repository root with the same Lychee image
as the offline CI check. Without `--offline`, network access and publishing
state affect the result.

```sh
git ls-files -z -- '*.md' | xargs -0r docker run --rm \
  --volume "$PWD:/repo:ro" --workdir /repo \
  lycheeverse/lychee@sha256:e2d19e57cf6ab037026f20b8e449a1f30d9d7f81eef4194763aab2eab20bd28d \
  --scheme https --scheme http --exclude-all-private --no-progress \
  --max-concurrency 8 --max-retries 0 --timeout 5 --format json
```
