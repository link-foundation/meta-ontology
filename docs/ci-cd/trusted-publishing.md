# crates.io trusted publishing

The `auto-release` and `manual-release` jobs in `.github/workflows/release.yml`
request `id-token: write` and use the pinned `rust-lang/crates-io-auth-action`.
They verify a publishing credential before bumping the version or creating a
release tag. An independent preflight checks the token's publishing scope by
sending metadata without an archive. The publish step selects the first
available credential in this order.

1. The auth action's short-lived OIDC token.
2. The `CARGO_REGISTRY_TOKEN` secret.
3. The legacy `CARGO_TOKEN` secret.

When an API token is configured, OIDC is opt-in through the repository Actions
variable `CRATES_IO_TRUSTED_PUBLISHING=true`. This lets an owner keep releases
working while they register a publisher. Without an API token the job requires
OIDC. An OIDC exchange failure stops the job when that path is selected. The
action revokes its temporary token after the job.

## Release behavior

- Pull requests run validation and package builds, without publishing.
- Pushes to `main` run Auto Release after lint, tests, package validation and
  both lockfile audits succeed. Changelog fragments determine the version bump.
- Manual dispatch with `release_mode=instant` runs Instant Release after the same
  checks, using the selected bump type. Select `main` for production releases.
- Manual dispatch with `release_mode=changelog-pr` creates a changelog PR rather
  than publishing a package.
- Manual dispatch with `release_mode=bootstrap` publishes the committed version
  without bumping, tagging, or pushing a release commit, then attaches the
  `release.yml` trusted publisher through the crates.io API. It requires a crate
  owner token with initial publishing and trusted-publishing permissions in
  `CARGO_REGISTRY_TOKEN` or `CARGO_TOKEN`. An already published version is skipped
  so registration can be retried. Run it on the reviewed commit with:
  `gh workflow run release.yml --ref main -f release_mode=bootstrap -f bump_type=patch`.
  The required bump input is unused by bootstrap mode. The same lint, test, and
  build gates apply. API errors fail the job with an explicit diagnostic.
- Documentation deployment depends on a successful package build and remains
  independent of registry publication.

## Register the publisher and verify the migration

[crates.io's setup requirements](https://crates.io/docs/trusted-publishing)
include an existing published crate and a crate owner account. An initial
publication requires an API token. Once the crate exists, register:

| Setting | Value |
| --- | --- |
| Crate | `meta-ontology` |
| GitHub owner | `link-foundation` |
| Repository | `meta-ontology` |
| Workflow filename | `release.yml` |
| Environment | Leave empty (neither release job specifies one) |

If using the migration tool that created PR #7, rerun its `setup --migrate`
command in its authenticated environment and confirm that it registers the
caller workflow above. That tool is not part of this repository. Alternatively,
a crate owner can configure the same publisher in the crate's crates.io
settings. Do not register a helper workflow instead of `release.yml`.

After registration, set `CRATES_IO_TRUSTED_PUBLISHING=true` and use the normal
release path on `main` to publish a new version. Verify that the auth action
**succeeded**, the publish step reported
`publish_result=success`, and crates.io lists that version with trusted-publisher
metadata. Record the run URL and published version in the issue tracking the
migration.

The [2026-11-16 bootstrap run](https://github.com/link-foundation/meta-ontology/actions/runs/43779058309)
published `meta-ontology` 0.10.0 using the organization's `CARGO_TOKEN` secret.
The public registry API confirms that version is available. Publisher registration
then returned HTTP 403, so the trusted publisher is not yet verified. The local
environment has no registry or OIDC credentials and no migration tool. Preserve
the fallback secrets. A crate owner can attach the configuration in crates.io
settings or provide an owner API token with `trusted-publishing` scope, then retry
bootstrap mode; it skips the existing version and retries registration.

Automated version bumps now refresh and stage the workspace lockfile before
creating the release commit and tag. The package build also runs
`cargo publish --dry-run --locked` and requires a clean worktree, catching a
stale lockfile before the publishing job.

## Local validation

Run `python3 experiments/test-publish-auth.py` to compile the actual publisher
script and exercise it against a local Cargo stub. It covers native/OIDC token
precedence, legacy and empty-token fallbacks, missing authentication, duplicate
versions, and registry failures without uploading a crate. CI runs this check
in the lint job. These mocked tests verify the helper's behavior; they do not
verify the crates.io trust configuration or perform the OIDC exchange.
Run `python3 experiments/test-register-trusted-publisher.py` for mocked publisher
registration, pagination, retry, permission failure, response checks, and safe
authorization diagnostics. `python3 experiments/test-bootstrap-publish.py` checks
the actual bootstrap shell with local stubs, including the project User-Agent
required for registry requests.

JavaScript releases now also deliver an installable archive independently of
registry account setup. See [JavaScript release artifacts and npm trusted
publishing](javascript-releases.md) for clean installation, checksums, first npm
publication and the matching `release.yml` publisher settings.
