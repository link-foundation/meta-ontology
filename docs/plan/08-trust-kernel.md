# 08 — Frozen trust kernel (issue #11, milestone M6)

Detailed instructions for the duplet-link trust kernel delivered in
[PR #12](https://github.com/link-foundation/meta-ontology/pull/12). The
specification is [`docs/case-studies/issue-11/architecture.md`](../case-studies/issue-11/architecture.md);
this file is the checklist.

## Kernel (`src/kernel/`)

- [x] `term.rs` — `Term`, `Duplet`, left-nested lists, lino round trip.
- [x] `network.rs` — facts with context and serial; id/source/target/head indexes; load from files, directories, `name=path`.
- [x] `pattern.rs` — unification, conjunctive joins, typing closure, pattern (shape) typing.
- [x] `rules.rs` — rules as data, semi-naive forward chaining, bounds, provenance of derived facts.
- [x] `bisimulation.rs` — partition refinement, structural/named modes, sha256 hash, equivalence proofs with trace.
- [x] `prover.rs` — Belnap FOUR evaluation, context restriction, `proven`/`refuted`/`unknown` with reasons.
- [x] `merge.rs` — policy from data, context isolation, provenance records.
- [x] `rewrite.rs` — lexicons from data, lossless/complete rendering checks.
- [x] `conformance.rs` — `.lino` suites with `case`/`given`/`include`/`bounds`/`expect`.
- [x] `api.rs` — JSON API, `API_VERSION`, `KERNEL_VERSION`.

## Data (`networks/`)

- [x] `kernel/bootstrap.lino` — English-seeded self-defining vocabulary and lexicon.
- [x] `rules/{typing,membership,lists}.lino`.
- [x] `theories/{rdf,owl2,zfc,afa,dtt}.lino`.
- [x] `policies/merge.lino`.
- [x] `lexicon/{ru,es}.lino`.
- [x] `semantics/operational.lino` — self-hosted description of the kernel.
- [x] `conformance/*.lino` — nine suites.

## Hosts

- [x] CLI `meta-ontology kernel …` (`src/kernel_cli.rs`).
- [x] WASM crate `wasm/` (`kernel_alloc`, `kernel_run_json`, `kernel_free_result`).
- [x] Node runner `js/` (`kernel.mjs`, `conformance.mjs`, `parity.mjs`, tests).
- [x] CI job "Kernel Parity (Rust/WASM/JS)".

## Follow-ups (not required by issue #11)

- [ ] Extend the Russian and Spanish lexicons to the theory vocabularies so
      `render` of a whole theory is `complete`.
- [ ] Publish the WASM module as an npm package once the API stabilises.
- [ ] Track upstream `links-notation` parser issues (comments, blank lines,
      colons in references) and drop the kernel's blank-line stripping when
      fixed.
