# Issue #21 · One ontology across Rust, JavaScript, and the web

[Issue #21](https://github.com/link-foundation/meta-ontology/issues/21)
asks for language-specific source and test trees, consumable libraries and
CLIs, an HTTP service, Docker and Helm, an accessible ontology browser on
GitHub Pages, use of the Link Foundation UI library and guidelines,
multi-language CI/CD, and a researched case study. The issue has no
required sub-issues. The work is tracked in
[PR #24](https://github.com/link-foundation/meta-ontology/pull/24).

## Starting point and evidence

The native crate already loaded the dictionary and exported its
versioned catalog. The frozen kernel was shared through a WASM ABI and
an npm-shaped loader. Network files were source data. The remaining M3
and M4 gaps were transport, browser interaction, and deployment. The
existing Pages configuration expects GitHub Actions. Its older workflow
pushed to a branch. PR #4 established that Pages should continue
publishing even when registry publication fails. PRs #12, #14, #16, and
#18 established behavior that the port must preserve.

| Input | Evidence for the design |
|---|---|
| [R10–R13](../../../REQUIREMENTS.md) and [M3/M4](../../../ROADMAP.md) | Preserve native commands and schemas, share the kernel API, and show relationships and proofs in the browser. |
| [PR #6](https://github.com/link-foundation/meta-ontology/pull/6) | Use the stable IDs, typed relationships, provenance, and ingestion contracts that already exist. |
| [PR #4](https://github.com/link-foundation/meta-ontology/pull/4) | Keep the Pages artifact and deploy path independent of registry credentials. |
| [PR #12](https://github.com/link-foundation/meta-ontology/pull/12) and [PR #18](https://github.com/link-foundation/meta-ontology/pull/18) | Keep conformance, proofs, and archived theory evidence reproducible across hosts. |
| [Historic template study](template-ci-incident.md) | Preserve the earlier study and appendices about release conditions and credentials. Its issue number belongs to the CI template repository. |

## Online research and alternatives

- **Ontology lookup.** EMBL-EBI OLS and NCBO BioPortal show the value of
  finding a term through both full-text search and structural context.
  Their service backends fit hosted multi-ontology indexes and a data
  ingestion pipeline. Here the bundled data and local files fit a static
  app, with search, sources, terminology, references, and a focus graph
  available offline after loading the assets. [OLS 4](https://github.com/EBISPOT/ols4)
  · [BioPortal web UI](https://github.com/ncbo/bioportal_web_ui)
- **Graph browsing.** A hierarchy tree is efficient for subclasses but
  can hide cross-links, repeated ancestors, and cycles. Cytoscape.js
  offers large-graph algorithms and was an alternative for displaying a
  whole ontology. React Flow provides named nodes and controls, keyboard
  interactions, and React integration. The selected concept and a bounded
  neighborhood keep labels readable. The relationship list gives the same
  directional information by keyboard and screen reader.
  [Cytoscape.js documentation](https://js.cytoscape.org/)
  · [React Flow accessibility](https://reactflow.dev/learn/advanced-use/accessibility)
- **Shared execution.** A JavaScript rewrite would duplicate the kernel,
  parsers, and ranking rules. A native addon would add per-platform
  binaries and exclude Pages. The pre-existing WASM ABI already has
  native parity tests, and the JS package shares the LiNo codec dependency with the native host. Axum and Node HTTP each handle transport and isolate
  execution from catalog reads.
  [Axum](https://docs.rs/axum/latest/axum/)
  · [Node worker threads](https://nodejs.org/api/worker_threads.html)
- **UI.** Link Foundation publishes a React adapter over its Links
  Notation renderer. Use that renderer for navigation actions and React
  for the graph and editor. Apply the component guidance with named
  controls, selected and focus states, clear navigation, keyboard
  shortcuts, a skip link, status announcements, responsive layout, and
  redundant color and line styles for graph cycles.
  [React adapter](https://github.com/link-foundation/ui/tree/main/packages/ui-react)
  · [UI guidelines](https://github.com/link-foundation/ui/tree/main/docs/guidelines)
- **Release.** Release static assets through the official Pages artifact
  action. Keep Rust documentation at its established path. Use a single
  multi-stage Dockerfile so the service images build from the same commit
  and data. A Helm value chooses the package while the deployment
  contract is shared. Cargo stays authoritative for release versions.
  [Custom Pages workflows](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)
  · [Helm OCI registries](https://helm.sh/docs/topics/registries/)
  · [npm trusted publishing](https://docs.npmjs.com/trusted-publishers/)

## Requirement and verification map

| Requirement | Implementation plan and result | Verification |
|---|---|---|
| Separate each language’s code and tests | Move implementation and test bodies into `rust/src`, `rust/tests`, `rust/wasm`, `js/src`, and `js/tests`. Keep the root manifest for Cargo entry points and publication. | Workspace tests, lint, doc tests, and package checks. |
| Libraries and CLIs in both languages | Keep the native crate and CLI. Export browser and Node loaders, catalog clients, the service factory, and the CLI from the npm package. Generate the snapshot and network index from checked-in data. | Node unit tests, packed CLI and library smoke checks, native CLI tests. |
| HTTP service | Share catalog path dispatch, sorting, simple pagination, content negotiation, and kernel command semantics. Keep transport limits in each host. | Compare HTTP status, content type, response value, and proof results against both hosts. |
| Docker and Helm | Build two service images from the shared inputs. Parameterize the chart by runtime and pin the published chart to the source image tag. | Compose validation, chart lint and template checks, native amd64/arm64 service smoke tests. |
| Ontology browser | Build a searchable keyboard list, whole-catalog and focused graphs, cycle markings, language selection, source and translated notation, metadata, local files, links, and a kernel request workbench. | Playwright checks overview/focus navigation, cycles, language, legacy/current permanent links, notation, import, and local WASM proofs. See the [browser guide](../../plan/06-web-app.md). |
| Direct Pages access | Exercise the project subpath before deployment and place Rust API docs beside the tested app. | Playwright serves the Pages subpath. The live URL can be verified after a default-branch deployment. |
| Use Link Foundation UI and guidelines | Render Links Notation navigation through `UiView`. Align interaction states, labels, focus, and layout with the published components. | Real-browser accessibility snapshots and desktop and mobile layout checks. |
| Multi-language CI/CD | Classify shared data, Rust, WASM, JS, and deployment changes. Exercise PR merge commits with a full ready tier and production publishing from `main`. | Workflow lint, unit and integration CI, browser artifact, dry-run Cargo publication and npm pack, registry checks. |
| Case study in one PR | Collect repository facts and external research here and link the implemented guides and acceptance tests. | Local documentation link check and PR #24 diff. |

The browser deliberately works as a static client. It can load files up to
1 MiB. Focus mode shows direct relationships; the whole-network overview
expands progressively for larger imports. The catalog query and kernel
operations are portable. Rust's
existing source-directory validator, whole-repository word scanner and
disk-spilling importer are native maintenance tools.

## Applying the CI/CD guidance

| Hive Mind principle | Application in this repository |
|---|---|
| 1 · Relevant changes and check tiers | Paths classify language, shared input, and packaging changes. PRs use an ancestor with a successful workflow when available or compare with the target branch. A ready PR runs the browser and both architecture jobs. Main validates the full build. |
| 2 · File size limits | The file-size script limits Rust and JS source. Packaging measures the actual npm tarball. |
| 3 · Formatting | Rustfmt, checked JavaScript formatting, and whitespace hooks keep the two trees consistent. |
| 4 · Static analysis | Clippy, JavaScript lint, and workflow lint run in quality checks. |
| 5 · Job ordering | Job prerequisites keep packaging behind test and lint, and container builds behind chart validation and registry preflight. |
| 6 · Changeset versioning | A single changelog fragment drives the release. A PR cannot change either committed manifest version manually. |
| 7 · Merge result | PR jobs test the GitHub-generated merge commit. |
| 8 · Local hooks | The existing Rust hooks cover source and config. Formatting and lint hooks cover the JS source. |
| 9 · Release automation | Keep the crates.io and GitHub release path. Add npm with provenance, image and chart publication, and an independent Pages deployment. |
| 10 · Concurrency | Cancel superseded PR commit checks. Keep ready runs and publishing steps in independent concurrency groups. |
| 11 · Secret detection | Scan changed commits with redacted Gitleaks reports. |
| 12 · Documentation validation | Validate the relative links in user guides and verify the Pages artifact contains browser and API entry points. |
| 13 · Native container platforms | Build and test amd64 and arm64 on the matching runners. Combine image digests and inspect the resulting manifest before publishing the chart. |
| 14 · Workflow lint | Actionlint validates workflow types and shell, and zizmor checks high-severity security findings. |
| 15 · Dependency auditing | Audit Cargo.lock and the npm lockfile on PRs and on a schedule. |
| 16 · Credential preflight | Verify npm registry state or bootstrap credentials and check GHCR push authorization before runtime image builds. Registry checks are independent of PR build evidence. |
| 17 · External changes | Use explicit registry/HTTP errors, documented bootstrap steps, fixed runner labels, release inputs with defaults, and artifacts tied to unique revisions. |

[Hive Mind CI/CD best practices](https://github.com/link-assistant/hive-mind/blob/main/docs/CI-CD-BEST-PRACTICES.md)

## Reproduction

Run the development commands in the [JavaScript guide](../../../js/README.md#development),
the browser checks in the [Pages guide](../../plan/06-web-app.md), and the
deployment checks in the [service guide](../../plan/05-microservice.md).
CI uploads the browser artifact and theory verification outputs. The
browser import test exercises a small local Turtle ontology and the HTTP
test uses a self-link as its graph fixture. The npm package check runs
the installed CLI and kernel from a temporary unpacked archive.
