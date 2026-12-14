# Repository Quality restart

The [issue investigation](../README.md) records the original CI/CD failures and their verification. The restart checked the current issue and pull request. Issue #30 has no extra comments or sub-issues. PR #31 had three conversation comments covering the previous verification, the generated session log and the restart. There were no inline comments or reviews at the start of the restart.

| UTC on 2026-12-13 | Event |
| --- | --- |
| 23:06 | Main merged PR #32 at `e0c2fe6`. Repository Quality passed there. [Main quality](https://github.com/link-foundation/meta-ontology/actions/runs/49176580352) |
| 23:17 | The six workflows on `328dc50` had passed when Hive Mind pushed `077e2c8`, a generated-log commit. GitHub started a fresh set of checks. [Earlier quality pass](https://github.com/link-foundation/meta-ontology/actions/runs/49174953779) · [Generated-log commit](https://github.com/link-foundation/meta-ontology/commit/077e2c8f0050c8dc686942e4771135a1cf0c85ca) |
| 23:18 | The new quality run exited 2 before Gitleaks. Log lines 199–1758 contain 780 trailing-whitespace diagnostics in the generated `solve.log`. Line 1760 records the exit code. [Failing check](https://github.com/link-foundation/meta-ontology/actions/runs/49177763775/job/151283141374) |
| 23:40 | The main pipeline created `09a23f6` for v0.20.0. That release commit is included in the refreshed PR base. [Release commit](https://github.com/link-foundation/meta-ontology/commit/09a23f625eba7cd0cc755481c200d0cecdcb8420) |
| 23:45 | The main pipeline failed when npm returned no existing package and `NPM_TOKEN` was missing. The original log shows file-size fixture annotations at lines 3632–3633, the recovered crates.io OIDC error at line 17928, and the npm failure at lines 18530–18539. [Main pipeline](https://github.com/link-foundation/meta-ontology/actions/runs/49176580481) |

## Requirements and findings

| Requirement | Finding and verification |
| --- | --- |
| Repair the current PR quality failure | Hive Mind preserves subprocess output in the sanitized publication copy. Its generated commit was the first change with the offending whitespace. The local fix uses Git's per-path whitespace attribute for `solve.log` under issue/PR session directories. The focused regression reproduces the failure without the attribute and checks both source and ordinary evidence files after applying it. The original transcript stays byte-for-byte identical. [Git whitespace attribute](https://git-scm.com/docs/gitattributes#_whitespace) |
| Preserve whitespace and secret checks across the codebase | The attribute disables end-of-line whitespace diagnostics only for the generated transcript path. The quality job still scans the same Git commit range for secrets. A local scan of the original PR history found no leaks. The existing per-path setting also applies to the next Hive Mind session without editing the saved logs. |
| Repair default-branch failures | Existing PR changes make the fixture assertions quiet, select crates.io authentication explicitly, preserve GitHub release assets, and check npm credentials before npm publication work. The current main failure confirms that first npm publication still requires an authorized npm owner to add a granular package-creation token as the Actions secret `NPM_TOKEN`, then dispatch `bootstrap-npm` from `main`. Those production jobs are guarded to run on main. The PR still runs package builds and consumer tests and exercises the registry paths with fixtures. [npm setup](../../../../../../../docs/ci-cd/javascript-releases.md) |
| Compare and report shared causes | The original comparison covers the three template trees. This restart traced the extra commit to Hive Mind's development-log publisher and reported the reproduction, local attribute workaround, and a proposal to validate the staged log against the target's Git policy before publishing. Alternatives are normalizing a publication copy or archiving the sanitized log losslessly. [Hive Mind issue](https://github.com/link-assistant/hive-mind/issues/4297) |

## Evidence

The two failing workflow downloads are stored here as gzip archives. The main release copy replaces two credential-rule matches with line-preserving markers. To read the main transcript, run `cat main-e0c2fe6-pipeline-49176580481.log.gz.part-* | gzip -dc` from this directory. The checksum list records the GitHub downloads before redaction. The run inventory and review exports were captured independently from the check rollups. [Local focused checks](local-quality.log)
