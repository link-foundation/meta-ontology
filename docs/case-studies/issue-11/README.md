# Case Study: Issue #11 — Unrestricted, self-defining duplet-link core and ecosystem foundation audit

Issue: <https://github.com/link-foundation/meta-ontology/issues/11>
Pull request: <https://github.com/link-foundation/meta-ontology/pull/12>

## Summary

Issue #11 asks for two things at once:

1. a **frozen, microscopic trust kernel** (Rust and JS/WASM) that hardcodes only
   duplet storage/indexing, associative pattern matching, cycle-safe
   bisimulation with canonical normalisation, and context-relative evaluation,
   with *everything else* (set theories, type theories, OWL/RDF, merge
   policies, inference rules, lexicons) living as mutable `.lino` data; and
2. a **deep audit** of thirteen repositories across `link-foundation`,
   `linksplatform` and `link-assistant`, documented in
   [`../ecosystem-foundation-audit.md`](../ecosystem-foundation-audit.md),
   with concrete, cross-linked issues filed in every affected repository.

The result is `src/kernel/` (ten modules, about 3,600 lines, no new runtime
dependencies beyond `sha2`), `networks/` (twenty-four `.lino` files holding the
bootstrap, the theories, the rules, the merge policy, the lexicons, the
self-hosted operational semantics and the conformance corpus), `wasm/` (the
same kernel sources compiled to `wasm32-unknown-unknown` behind a
three-function ABI), `js/` (a dependency-free Node runner that executes the
corpus and checks Rust/JS parity request by request), and the `meta-ontology
kernel ...` CLI subcommands.

## Folder contents

| Path | Content |
|------|---------|
| [`requirements-and-solutions.md`](./requirements-and-solutions.md) | Every requirement extracted from the issue (K1–K22), prior art, the chosen solution, and the test or conformance case that verifies it |
| [`architecture.md`](./architecture.md) | Specification of the kernel: data model, parsing conventions, indexes, pattern matching, rules, bisimulation and hashing, evaluation, merge, rewriting, conformance format, JSON API, CLI, WASM ABI |
| [`research/online-research.md`](./research/online-research.md) | Online research: AFA and hypersets, partition refinement, coinductive logic programming, Belnap/bilattice fixed points, de Bruijn criterion, RDF canonicalisation, OWL 2 RL, ZFC, Martin-Löf type theory, associative model of data, ontology merging, BCP 47 labelling, pinned Rust/JS components |
| [`research/ecosystem-link-foundation.md`](./research/ecosystem-link-foundation.md) | Audit of `relative-meta-logic`, `meta-language`, `links-notation`, `links-client`, `ui` |
| [`research/ecosystem-linksplatform.md`](./research/ecosystem-linksplatform.md) | Audit of `Data.Doublets`, `doublets-rs`, `platform-rs`, `Documentation` |
| [`research/ecosystem-link-assistant.md`](./research/ecosystem-link-assistant.md) | Audit of `formal-ai`, `hive-mind`, `agent`, `law` |
| [`raw-data/`](./raw-data/) | Issue and pull request JSON as fetched from the GitHub API |
| [`filed-issues/`](./filed-issues/) | The twelve cross-repository issues filed from the ecosystem audit, one body per repository, with their URLs |

## Timeline

1. **2026-12-02, research.** The issue body was fetched to `raw-data/`. The
   thirteen ecosystem repositories were cloned read-only (nothing from them was
   executed) and audited against the six gap categories named in the issue:
   (a) triple-only schemas, (b) ZFC/tree-only restrictions, (c) numeric-ID
   coupling, (d) hardcoded primitives, (e) prose-dependent definitions,
   (f) cycle-intolerant traversals. Online research covered the theory behind
   each kernel capability and pinned the available Rust and JavaScript
   components.
2. **Kernel.** `src/kernel/` was written bottom-up: terms and duplets, the
   indexed network, pattern matching, bisimulation and hashing, then the rule
   engine, the four-valued evaluator, merge, rewriting, the conformance runner
   and the JSON API. The English-seeded bootstrap `networks/kernel/bootstrap.lino`
   and the first conformance suite followed immediately so that every later
   step was checked by data rather than by Rust tests alone.
3. **Theories as data.** RDF/RDFS and OWL 2 RL, then ZFC, AFA and dependent
   type theory were encoded under `networks/theories/`, each with a conformance
   suite, plus a paradox suite (liar, Russell, Gödel/Turing bounds).
4. **Merge policy and self-hosted semantics.** The merge policy became a
   `.lino` network, and the operational semantics of the kernel itself was
   written as `networks/semantics/operational.lino` with its own suite.
5. **CLI, WASM, JS.** The `kernel` subcommands were added on top of the JSON
   API; the WASM crate and the Node runner reuse the same API, and a parity
   checker compares every response from both runtimes. A CI job runs the
   corpus through Node and the parity check on every push.
6. **Audit report and issues.** The three research files were consolidated
   into `docs/case-studies/ecosystem-foundation-audit.md`, and issues were
   filed in the affected repositories (see the table in the audit).

## Key decisions

- **Left-nested lists.** `links-notation` parses `(a b c)` as a flat list; the
  kernel folds it as `((a b) c)` (function application style), so an n-ary
  relation is a link of links and no unary node ever exists. Patterns such as
  `(and $p $q)` are matched by the same unifier as duplets.
- **Typing is a self-loop.** `x: t x` is the single typing idiom
  (`concept: type concept`); multiple inheritance is two such facts with the
  same id. The kernel does not know what `type` means; `networks/rules/typing.lino`
  says how `rdf.type` and `rdfs.subClassOf` map onto it.
- **Rules are duplets.** `r: rule r` marks a rule and `r: (premises) (conclusions)`
  gives its shape. The engine is semi-naive forward chaining with explicit
  bounds (facts, rounds, term depth) so it always terminates and reports
  *why* it stopped.
- **Truth is four-valued and context-relative.** Evidence for and against a
  goal are read off separately, giving Belnap's `true`, `false`, `both`,
  `neither`; restricting the evaluation to contexts gives `relative-meta-logic`
  style relative truth without any kernel knowledge of the theories.
- **Identity is structural, names are labels.** Partition refinement to the
  coarsest bisimulation yields canonical colours that double as a content
  hash. Lexicons (`ru.type: тип type`) rename consistently; a rendering is
  lossless when it round-trips and does not merge two names.
- **One JSON entry point.** CLI, WASM and JS all call `run_json`; the Rust/JS
  parity check is therefore a byte-for-byte comparison of responses.
- **Fewer parentheses.** All shipped `.lino` uses the `id: source target`
  and indented forms; parentheses appear only around nested terms.

## Verification evidence

| Check | Where | Result at the last run |
|-------|-------|------------------------|
| Rust unit tests (`src/kernel/*`) | `cargo test --all-features` | 44 passed |
| Kernel integration (`tests/integration/kernel.rs`) | every `networks/**/*.lino` parses; whole conformance corpus passes | passed |
| CLI integration (`tests/integration/kernel_cli.rs`) | `version`, `hash`, `prove`, `value`, `merge`, `render`, `conformance`, `api` | 8 passed |
| Conformance corpus | `meta-ontology kernel conformance networks/conformance -n networks` | 9 suites, all checks passed |
| JS tests | `node --test js/test/*.test.mjs` | 7 passed |
| JS conformance | `node js/conformance.mjs` | same 9 suites, all passed |
| Rust/JS parity | `node js/parity.mjs` | 25 requests, 0 differences |
| WASM module | zero imports, exports `memory`, `kernel_alloc`, `kernel_run_json`, `kernel_free_result` | 406 KB release build |

## Known limitations and assumptions

- The theories are encoded as **rule systems checkable by the kernel**, not
  as complete proof assistants: OWL 2 is covered at the OWL 2 RL profile,
  ZFC/AFA axioms are formulas-as-data with membership rules, and dependent
  type theory is a demand-driven bidirectional checker for Π/λ/application,
  Nat and Bool. Every claim about them is pinned by a conformance case.
- `links-notation` 0.13 has no comment syntax and rejects blank lines between
  statements and colons inside references; the kernel strips blank lines, and
  the data uses `owl.Class` rather than `owl:Class`. Both parser limitations
  are reported upstream (see the audit).
- Lossless rendering requires the lexicon to cover every non-variable name;
  the shipped Russian and Spanish lexicons cover the bootstrap vocabulary.
  Coverage of theory vocabularies is a data task, not a kernel change.
