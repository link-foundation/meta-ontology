# Grounded identity at execution time

The 104-occurrence R1 witness distinguishes occurrence addressability from grounded execution. With the same frame and admitted package, occurrence mode returns `BOUND` for `type` and `UNBOUND` for `another-root`. Semantic mode returns the same single class for both names. The network has 103 grounded classes before execution. The original source records remain independently addressable. [Issue #15](https://github.com/link-foundation/meta-ontology/issues/15) · [Baseline output](data/occurrence-baseline.json)

The pinned input includes a [snapshot of the issue](data/issue.md), [later feedback](data/discussion.md), and [revisions and trees](data/revisions.json). No required sub-issues were listed on the issue. [Requirements and verification](verification.md) · [API and mathematical contract](contract.md) · [Engine and ecosystem study](engines.md)

## Reproduction

Run these commands from the repository root. The baseline script also accepts the path to a native binary built at the archived pre-change revision.

```sh
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked --bin meta-ontology
node experiments/grounded-identity-baseline.mjs
CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 cargo test --locked --lib kernel::grounded
node examples/grounded/engines.mjs
node experiments/grounded-identity-metrics.mjs
```

With the `wasm32-unknown-unknown` target installed, run the shared runtime and interchange checks.

```sh
CARGO_BUILD_JOBS=1 cargo build --locked --release --target wasm32-unknown-unknown -p meta-ontology-kernel-wasm
node --test js/tests/*.test.mjs
node js/tests/conformance.mjs
node js/tests/parity.mjs
node js/tests/pack-check.mjs
```

The [performance sample](data/metrics.json) uses the same amended 104-occurrence package, context and alias query for 100 fresh requests per profile, sent to one native process per profile. Linux child-process CPU time and maximum RSS include JSON parsing, graph construction, rule execution and serialization. Each profile returns 14 facts with two inference steps. Occurrence mode allocates four additional occurrences. Semantic mode allocates four additional classes. The sample measures this fixture and host configuration. Its output volume differs between the two profiles because the semantic response also carries scoped admission evidence and class keys.

Local checks recorded 309 Rust tests and 21 JS tests passing, 168 Rust/WASM requests with identical responses, and 611 passing checks in 89 conformance cases. The npm pack smoke test loaded the package and proved a goal. The pinned Relative Meta Logic example returned the same document from the native and WebAssembly hosts. [Pull request and final CI](https://github.com/link-foundation/meta-ontology/pull/16)
