# JavaScript kernel releases

Issue [#25](https://github.com/link-foundation/meta-ontology/issues/25) reported
`npm view meta-ontology-kernel version --json` returning E404. The repository
root is a Rust package; installing it does not install the nested `js/` package.
The release archive provides an install path independent of registry setup.

## Install a pinned release

Every automatic or instant release produced by `release.yml` attaches:

- `meta-ontology-kernel-VERSION-sha256-DIGEST.tgz`: the complete npm package,
  including `kernel.wasm`, all `.lino` networks, the catalog and loaders.
- `SHA256SUMS`: the SHA-256 digest and exact filename of that archive.
- `release.json`: package name, package/release version, source commit, filename
  and digest. The package version matches the Rust release version.

The first release with this contract will be the release containing PR #26.
Earlier versions have no JavaScript assets. Select that release or a newer one.
These commands use the forthcoming v0.18.0 as an example; check its assets before
using the version. Asset filenames are content addressed and are never replaced.
The manifest binds the compiled assets to the release source commit.

```sh
VERSION=0.18.0
REPOSITORY=link-foundation/meta-ontology
gh release download "v$VERSION" --repo "$REPOSITORY" --pattern 'release.json' --pattern 'SHA256SUMS' --pattern '*.tgz'
sha256sum --check SHA256SUMS
ARCHIVE=$(node -p 'JSON.parse(require("fs").readFileSync("release.json", "utf8")).filename')
npm install "./$ARCHIVE"
# Alternatively, use the exact filename from release.json in a dependency URL:
# https://github.com/link-foundation/meta-ontology/releases/download/v0.18.0/<filename>
```

Keep the exact URL or tarball and your package lockfile. Neither a source
checkout nor a Rust/WASM toolchain is required. The runtime supports Node.js
22.11 and newer. The JS API and frozen kernel versions remain separate from
the package/release version.

```js
import { readFileSync } from 'node:fs';
import { loadKernel } from 'meta-ontology-kernel';
import { BUNDLED_NETWORKS, loadBundledNetworks } from 'meta-ontology-kernel/networks';

const kernel = await loadKernel();
const result = kernel.run({
  command: 'conformance',
  suite: readFileSync(new URL('conformance/bootstrap.lino', BUNDLED_NETWORKS), 'utf8'),
  base: loadBundledNetworks(),
});
if (!result.ok || !result.all_passed) throw new Error(JSON.stringify(result));
```

Copy the runnable [installed consumer example](../../examples/installed-kernel.mjs)
into the consumer project to also prove a small statement. CI performs an actual `npm install` in a temporary
directory, imports by package name, runs bootstrap conformance against the
shipped networks, and calls the installed CLI on Node.js 22.11 and 24. It uploads those exact tested
bytes. Release jobs repackage the tested assets with the final release version,
repeat the clean installation, and attach those final bytes. A regression test
rejects archives with a missing WASM module or bootstrap suite and checks release
version repackaging. No package is published from a pull request.

Release preparation commits version files before synchronizing concurrent pushes,
then tags the final pushed commit. Tag uploads retry at most three times without
replacing existing tags or pushing unrelated local tags. Persistent rejection
stops release creation with instructions to check tag permissions and repository
rules and retry the workflow on the latest `main`.

## npm trusted publishing

The optional manual `release_mode=npm` (also named `bootstrap-npm`) publishes the checked package versioned
from the committed `Cargo.toml` on `main`. It uses Node.js 24, checks npm >=11.5.1,
requests `id-token: write`, and passes `--provenance`. The repository and directory
metadata identify the package sources. Run it once per release version; npm
versions cannot be overwritten. Use a new release version for changed bytes.

npm requires an existing package to register a trusted publisher. For the first
publication, a package owner supplies a granular `NPM_TOKEN` secret with permission
to create/publish `meta-ontology-kernel` and runs npm mode on `main`. The token
must support non-interactive CI publishing. Then configure the package's npm
settings:

| Setting | Value |
| --- | --- |
| Package | `meta-ontology-kernel` |
| Publisher | GitHub Actions |
| Organization/user | `link-foundation` |
| Repository | `meta-ontology` |
| Workflow filename | `release.yml` |
| Environment | Leave empty |

Remove `NPM_TOKEN` after confirming an OIDC publication. The CLI automatically
prefers OIDC and uses the token only as the bootstrap fallback. A missing
registration fails the explicitly requested npm job with the registry diagnostic;
it does not prevent release-tarball delivery. Verify the registry version and
provenance before documenting `npm install meta-ontology-kernel@VERSION` as
available. No registry publication or publisher registration is claimed by a
package dry run or a green PR check.

Rust uses the same caller workflow and the existing short-lived auth action,
bootstrap registration helper and token fallback. See
[crates.io setup and verification](trusted-publishing.md) for owner permissions
and registration values. The previous registration attempt returned HTTP 403;
owner access is required to complete that external setup.

The setup follows the
[CI/CD best practices](https://github.com/link-assistant/hive-mind/blob/main/docs/CI-CD-BEST-PRACTICES.md)
and its [JavaScript](https://github.com/link-foundation/js-ai-driven-development-pipeline-template)
and [Rust](https://github.com/link-foundation/rust-ai-driven-development-pipeline-template)
templates: one trusted caller workflow, short-lived OIDC credentials, explicit
bootstrap fallback, release validation, provenance, and automated versioning.
The official [npm trusted publisher guide](https://docs.npmjs.com/trusted-publishers)
describes account setup and CLI requirements.

## Rust kernel-only embedding

```toml
[dependencies]
meta-ontology = { version = "0.18.0", default-features = false }
```

This selects the frozen `meta_ontology::kernel` library without the CLI, HTTP
service, importers, catalog, schema or codec dependency graph. Enable `importers`
for foreign format adapters or `catalog` for catalog APIs. Default features
retain the full application. CI runs a proof through a consumer test with no
default features and rejects host/schema dependencies in its normal dependency
tree. The example version above becomes supported when that release is published.
