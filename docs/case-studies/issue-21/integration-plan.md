# Integration with main

PR #23 merged as `6869b3f` after the initial verification of
[PR #24](https://github.com/link-foundation/meta-ontology/pull/24).
Its overlapping implementations were reconciled without losing behavior.
The later automated v0.16.0 release (`48a8d64`) was also merged; its generated
changelog needed a final newline to satisfy the configured file checks.
PR #22 subsequently merged as `c8b9afd` while verification was running.
Its two additional meaning-comparison regressions and case-study evidence
are retained in the existing Rust test tree. The example now covers seven
cases, including negative inference provenance and fact-budget boundaries.
Its automated v0.17.0 release (`2cfe830`) was also integrated after all
checks passed for PR revision `b71e64b`; it changes release metadata and
the generated changelog, without changing runtime source.
PR #26 then merged as `8733b90` after all six workflows passed for revision
`3c54dc5`. Its kernel-only feature flags, bundled network files, checked
release archives, immutable release uploads, release Git retries, and
separate Pages upload/deployment jobs are retained. The successful upload
job supplies the artifact name to deployment, so retrying only a failed
deployment keeps the original upload attempt's name.
Issue #21 and the paginated comments and sub-issue endpoint contain no
additional requirements or required sub-issues. PR #24 has no inline review
comments or submitted reviews at the start of this continuation.

## Work and verification checklist

- [x] Merge the current default branch while preserving both histories.
- [x] Keep one Rust and one JavaScript source/test tree and one browser,
  container build workflow, and parameterized Helm chart.
- [x] Preserve the graph and mappings commands, catalog SDK and HTTP
  contracts, codec negotiation, CommonMark scanner, embedded catalog,
  meaning-comparison example, and the newly merged ontology data.
- [x] Retain the deployed browser's whole-catalog overview, concept query
  permalinks, and translated Links Notation alongside the consolidated UI.
- [x] Retain dependency, documentation, workflow security and runtime-limit
  checks, with the current source and artifact paths.
- [x] Preserve kernel-only embedding, optional catalog/importer features,
  installable JavaScript release assets, and deployment retry behavior
  introduced by the latest default-branch merge.
- [x] Run the configured hook checks directly because `pre-commit` is
  unavailable, then focused cross-runtime, package, and browser checks.
- [x] Push only `issue-21-5bb9521e8de6` and retain commit-specific CI evidence
  on the PR. Download failing run logs, inspect errors, and fix their causes.
- [x] Refresh the PR description, review the full diff and clean local tree,
  mark it ready, and watch for review findings for up to 15 minutes.
- [x] Verify public Pages access and record any external deployment or
  first-publication requirements with concrete evidence.

The original requirement map remains in [the case study](README.md).
These integration steps repeat after each new merge or correction; the latest
revision's CI and review status is recorded on the PR rather than inferred
from an earlier green revision.
The integration uses the PR's consolidated browser and deployment chart;
existing distribution documentation must point to those maintained paths.

## Integration evidence

The merged tree passed Rust formatting, Clippy with warnings denied, and
322 native Rust tests (including the seven meaning-comparison example tests).
The JavaScript suite passed 38 tests. The native/WASM parity battery compared
168 requests with zero differences, and the conformance suites passed.
The npm archive was installed outside the checkout and exercised through
its kernel, CLI, and LiNo HTTP service. Its pack result parser supports both
npm 11's array and npm 12's package-keyed object.

Feature checks reproduced a catalog-only compilation failure after merging
the optional importer module: the shared surface still called it
unconditionally. The surface now uses the kernel API when importers are
disabled. A regression exercises both valid and malformed kernel requests
and a catalog query in that configuration. CI verifies kernel-only,
importer-only, catalog-only, codec-only, and CLI builds and checks that
kernel-only dependencies exclude the host services.
The dispatcher is selected by each crate, since WASM always includes importers.
Strengthening the existing WASM importer regression to call the actual ABI
reproduced a different hash and missing import provenance with native feature
gates in the shared surface. The ABI now returns the same imported result as
the direct importer, including when the WASM codec feature is disabled.

The checked npm archive includes all 58 public package files and raw network
files. It is installed in a fresh consumer and exercised through its SDK,
CLI, bootstrap proofs, and HTTP service. Packaging and upload-recovery
experiments pass. A mocked publisher regression fails with the previous
checkout publisher and verifies that publication selects the checked archive
and rejects a mismatched release version before invoking npm.

Chromium passed six browser scenarios at `/meta-ontology/app/`: catalog
navigation, cycles, search, translations, persistent links, a kernel proof,
and a local Turtle import on a mobile viewport. The current
[explorer](../../screenshots/ontology-explorer.png) and
[workbench](../../screenshots/kernel-workbench.png) screenshots were captured
with Playwright and visually inspected. Workflow syntax/security checks,
tracked Markdown links and anchors, change detection and file-limit
regressions passed. The hook launcher is unavailable and no Git hook is
installed; the configured checks ran directly before committing.

The merge initially introduced duplicate `javascript` and `pages` definitions
in `data/allowlist.lino`. The existing dictionary integration test reproduced
the error; removing the duplicate entries made it pass.

The final compatibility review found that the merge had removed the original
`kernel [file|-]` whole-JSON input, separate `serve --host/--port` options and
environment variables, and multiword search arguments. These forms are restored
alongside the new commands. `js/tests/cli-compatibility.test.mjs` reproduced the
regressions before the correction and passes afterward, including service startup
and HTTP health checks. The production library export names remain available.
The object-based compatibility service factory also reproduced an HTTP 500
because it received JSON text instead of a parsed object. A mocked regression
now passes, and both HTTP hosts retain their `Allow` headers on HTTP 405.

A comparison with the deployed browser also reproduced three UI regressions:
the consolidated graph lacked **Browse all**, ignored existing `?concept=…`
links, and omitted the translated **Links Notation** view. Browser tests failed
on each missing feature before the correction. The overview now displays all
113 catalog concepts and 239 directed links, retains selection, and returns
to **Focus concept**. Larger imports initially display 200 concepts with a
progressive **Show more** action. Iterative strongly connected component
traversals classify cycles once in linear time; small model tests distinguish
cycle edges from bridges and verify bounded overviews of a 5,001-node chain.
Old query links remain readable and migrate to hash links on navigation.
Returning home clears those legacy selections without reloading the app or
discarding local imports. A reproducing browser case also covers query-only
navigation: `history.replaceState` does not emit a hash-change notification,
so the router explicitly synchronizes when the hash itself stays unchanged.
The notation view normalizes the bundled concept network and renders its
Spanish/Russian lexicons using the existing worker. All six browser cases
pass, including translation back to English and mobile imports. Playwright
captured and verified the [before](../../screenshots/ontology-overview-before.png)
and [after](../../screenshots/ontology-overview-after.png) screenshots.

The default graph renderer also collapsed self-cycles into horizontal paths
behind their nodes. A geometry regression failed with a zero-height path
against the node's 41-pixel height. A custom cubic edge now extends above
the node in both focused and overview graphs; the same regression passes
with a 60-pixel path height. The overview leaves space between rows for
these loops. Both updated graph screenshots were captured in a real browser
and visually inspected.

The documentation, dependency-audit, and workflow-lint workflows inherited
from `main` now use the same cancellation policy as the other checks:
superseded synchronization runs stop, while ready, scheduled, manual, and
production runs remain independent. Workflow syntax and security checks
validate the combined configuration.

The [next main workflow](https://github.com/link-foundation/meta-ontology/actions/runs/47448922605)
completed successfully but skipped the installed-package matrix and packaging,
so it also skipped release creation. The PR-only changelog job was skipped
upstream. GitHub's [dependency-chain rules](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idneeds)
propagate such skips unless a job overrides the implicit success condition.
The installed-package job now explicitly evaluates after its prerequisites
and runs only when kernel parity succeeds and the workflow is not cancelled.
A workflow regression fails before this correction and passes afterward.
This also preserves the consolidated Pages path, which waits for packaging.

The first current-revision ARM64 image check failed before compilation:
[container job](https://github.com/link-foundation/meta-ontology/actions/runs/47410920241/job/145316299592).
Its downloaded log reports the missing `meaning_comparison` example on
lines 523–526. The restricted Docker context had omitted the example and
experiment sources introduced by `main`. Both the ignore rules and native
stage now include those Cargo targets. Running
`python3 experiments/issue-21/check-docker-context.py` reproduced missing
sources before the correction and verifies all 13 non-test targets afterward.
The check uses Docker's actual filtered context and Cargo metadata without
compiling Rust; it also runs in container CI before the full image builds.

Self-review also found that `main` documented the Docker targets
`rust-service` and `js-service`. These remain available as aliases with
their original service-only entry points, alongside the full-CLI `rust`
and `js` targets. The context check reproduced their absence before the
correction. Both architecture jobs build all four targets using shared
layers and probe the aliases with explicit `--bind` arguments, as well
as probing the default commands of the full-CLI images.

## Production criteria still requiring external verification

The [main deployment job](https://github.com/link-foundation/meta-ontology/actions/runs/47401500396/job/145288002801)
uploaded artifact `15878398024` successfully at 19:05:55 UTC, then failed at
19:05:56 UTC because its REST listing did not yet contain `github-pages`.
The downloaded job log records successful upload on lines 1647–1649 and
the missing-artifact error on lines 1670–1676. A subsequent API query lists
the artifact. The PR now waits for that exact uploaded ID, with 15 attempts
and two seconds between attempts. Mocked tests cover delayed visibility,
stale IDs, expired artifacts, exhausted retries, and permission errors.

An independently retried default-branch job also failed at 19:26:49 UTC:
[attempt 2](https://github.com/link-foundation/meta-ontology/actions/runs/47401500396/job/145304025674)
found two artifacts named `github-pages` (IDs `15878398024` and `15878949816`).
The second downloaded job log records the error on lines 1670–1676.
Upload, metadata verification, and deployment now share a name containing
both the workflow run ID and attempt. A mocked regression reproduces the
old helper's failure with distinct attempt names; workflow tests verify all
three steps select the same name. The retained old artifacts do not need
to be deleted.

The public explorer initially returned HTTP 404 during this continuation.
The [next main deployment](https://github.com/link-foundation/meta-ontology/actions/runs/47423420145/job/145383636216)
succeeded. At 21:54 UTC on 2026-12-04 the public app returned HTTP 200;
Playwright loaded its 113-concept catalog, filtered concepts, displayed
directed relationships and mappings, and proved the bundled statement.
A screenshot was captured and visually inspected. This deployed app is
from `c8b9afd`; the PR's consolidated browser is verified by its own tests
and previews. The Pages environment permits only `main`, so production
verification of this PR's revised bundle remains unfinished until an
authorized default-branch deployment.
Likewise, first npm publication requires a maintainer's creation token,
followed by trusted-publisher registration, and production OCI publication
requires verification on `main`. PR artifact/build checks establish
packaging readiness; they do not establish registry publication.

Current CI and review evidence is recorded on
[PR #24](https://github.com/link-foundation/meta-ontology/pull/24).
