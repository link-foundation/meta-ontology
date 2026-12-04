# Distribution and ontology explorer

[Issue #21](data/issue.md) requests language-specific source and test
roots, equivalent runtime entry points, a public explorer and
multi-language CI. The
[repository history snapshot](../issue-20/data/github.json.gz) also
contains the issue, discussion and prior PRs. The
[original web plan](../../plan/06-web-app.md) and
[service guide](../../plan/05-microservice.md) supply the historical
acceptance criteria and runnable commands.

| Requirement | Design decision and verification |
| --- | --- |
| Separate source and tests | Rust source builds from `rust/src` with unit and integration code under `rust/tests`. Node SDK source lives under `js/src` and the tests under `js/tests`. The client separates `js/src/browser` and `js/tests/browser`. The root Cargo manifest and JavaScript package exports preserve the commands users already run. |
| Libraries and CLIs in both languages | The [Rust API](../../../rust/src/lib.rs) keeps the catalog types and kernel. The [Node SDK](../../../js/README.md) runs that kernel in WASM. The isolated npm pack check runs the installed CLI and tests catalog and kernel calls. Cargo integration tests cover the native CLI. |
| Services with consistent data | The Rust service uses the in-memory catalog, and Node consumes its versioned export. [HTTP parity](../../../js/tests/http-parity.test.mjs) verifies health, search, concept and relationship queries, media negotiation and proofs through both hosts. |
| Docker and Helm | The [image workflow](../../../.github/workflows/surfaces.yml) builds and smoke-tests each runtime on amd64 and arm64. The [chart](../../../deploy/helm/meta-ontology/) shares deployment and readiness definitions across runtime images. Helm lint and template checks exercise both image selections. Production publication belongs to the main-branch workflow. |
| GitHub Pages explorer with Link Foundation UI | Use [Link Foundation UI React](https://github.com/link-foundation/ui/tree/main/packages/ui-react) for the LiNo-described explorer controls and [React Flow](https://reactflow.dev/) for the directed graph. A Vite build bundles the data and WASM, so the static app can browse cycles and execute kernel requests without a hosted API. [Chromium verification](../../../js/tests/browser/explorer.spec.mjs) tests the production subdirectory. [The explorer screenshot](../../screenshots/ontology-explorer.png) shows the default concept and cycle edges. Public Pages deployment remains open while the PR is unmerged. |
| Apply multi-language CI practices | The [delivery audit](../issue-20/delivery.md) records artifact checks, workflows, hooks and remaining gaps. See the [complete requirements map](../issue-20/verification.md) for publication dependencies. |

The browser uses a graph instead of a hierarchy because a cycle can
participate in a concept's definition. The catalog retains stable graph
names, and switching the displayed language leaves those identities
intact. A static artifact also prevents public browser availability from
depending on either image or npm publication.

## Reproduce

From the repository root, build the native binary and WASM artifact and
generate the catalog before running the language-specific checks.

```sh
cargo build --locked --bin meta-ontology
cargo build --locked --release --target wasm32-unknown-unknown -p meta-ontology-kernel-wasm
node js/scripts/bundle.mjs
npm ci --prefix js
npm test --prefix js
node js/tests/pack-check.mjs
npm run web:build --prefix js
(cd js && npx playwright install chromium)
npm run web:test --prefix js
helm lint deploy/helm/meta-ontology --strict
```
