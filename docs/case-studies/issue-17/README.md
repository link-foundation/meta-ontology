# Scoped ontology laws in one duplet network

The same stored `form(R,R)` expression evaluates to `X` in the finite SELF/Child witness for theory S and to `R` in the grounded pole-identity witness for theory M. Both S values have ordered poles `R,R`. The finite map h from S to M commutes with the two poles and the admitted constructor call, but identifies R with X. The reverse map g preserves the poles and fails to commute with the constructor. [Issue #17](https://github.com/link-foundation/meta-ontology/issues/17) · [Pull request #18](https://github.com/link-foundation/meta-ontology/pull/18)

| Artifact | Contents |
| --- | --- |
| [Contract](contract.md) | Grammar, identity scopes, model and mapping semantics, recovery and trust boundary |
| [Verification](verification.md) | OI01–OI16, chronology, existing components, and inherited open criteria |
| [Authoring corpus](../../../examples/theory-fragment/corpus.mjs) | Declarations, laws, witnesses, map claims and the reading protocol's self-description |
| [Report](data/report.json) | Native and WebAssembly observations, both map counterexamples, and counts |
| [Carrier](data/theories.lino.gz) and [entry](data/entry.json) | Binary-link network and its document entry |
| [Source issue](data/issue.md) and [maintainer feedback](data/discussion.md) | Archived requirements and discussion |
| [Baseline revisions](data/revisions.json) and [CI evidence](data/README.md) | Revisions, trees and pre-change workflow logs |

## Reproduce

From the repository root, with the `wasm32-unknown-unknown` target installed:

```sh
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked --bin meta-ontology
CARGO_BUILD_JOBS=1 cargo build --locked --release --target wasm32-unknown-unknown -p meta-ontology-kernel-wasm
node examples/theory-fragment/verify.mjs --out target/theory-fragments > target/theory-report.json
node --test js/tests/*.test.mjs
node js/tests/conformance.mjs
node js/tests/parity.mjs
```

With only the native binary, pass `--native-only` for OI01–OI15. The default runs the same checks against independently encoded and decoded carriers on both hosts. The CI parity job attaches the carrier, entry and report with both the PR head and the tested merge commit and tree.

The [older template issue #17 notes](template-notes.md) retain the separate CI/CD history imported from the pipeline template.
