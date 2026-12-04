# Verification after integrating main

The issue has no comments or required sub-issues as of 2026-12-04. The
conversation, inline comments and review endpoints for [PR #22](https://github.com/link-foundation/meta-ontology/pull/22)
were read separately; none introduced additional acceptance criteria.
The [requirement matrix](README.md#requirements-alternatives-and-execution)
remains the acceptance inventory. The [follow-up snapshot](data/follow-up.json)
archives the current discussion and rechecked source findings.

## Integration

[PR #23](https://github.com/link-foundation/meta-ontology/pull/23) already
imported the original implementation through commit `d29c73e`. Main then
moved Rust source and tests into `rust/`. Integrating main into this branch
preserves that layout, the example's `test = true` Cargo target, and the
corrected case-study links. The duplicate test file at
`examples/meaning_comparison/tests.rs` is removed; the tests live in
[`rust/tests/internal/meaning_comparison.rs`](../../../rust/tests/internal/meaning_comparison.rs).
No changes to the frozen kernel or the comparison contract are needed.

While CI was running, main advanced to release commit `48a8d64`
(v0.16.0). That release is also integrated. The configured end-of-file
hook added the missing final newline in the generated changelog; no
changelog entries were changed. Rust formatting, Clippy, and all 318
tests were rechecked after this integration.

## Focused regression coverage

The seven example tests cover the original five scenarios and two
additional cases:

- `negative_closure_preserves_provenance_and_redundant_denials` compares an
  explicit animal denial with its redundant subclass denials and a subject
  alias. It checks all three negative claims and that both inferred claims
  cite `negative-subclass`.
- `fact_budget_requires_complete_positive_and_negative_closures` checks
  both inheritance directions. A budget of two derived facts permits the
  complete closure; budgets of zero or one leave both comparison directions
  undecided. This exercises the fact bound independently of the existing
  depth and round bound cases.

`cargo test --locked --example meaning_comparison` runs all seven cases;
ordinary `cargo test` also includes the example. The independent Python
reference still checks all six positive pairs against RDFLib 7.5.0 and
OWL-RL 7.1.4 and all 28 pair positions in the eight-expression corpus.
Its output is compared byte-for-byte with [the archived evidence](data/comparisons.json).

## Local check results

On 2026-12-04 the integrated tree passed:

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Passed. |
| `cargo test --locked` | 318 passed, including all seven example tests. |
| `cargo build --locked --example meaning_comparison` and the Python reference | Six positive pairs agree; all 28 pair positions are checked; output exactly matches the archive. |
| Configured pre-commit-hooks v5.0.0 generic checks | Passed on the changed PR files. |
| `npm --prefix js run check` | ESLint and Prettier passed. |
| The compiled `scripts/check-file-size.rs` checker | All tracked files fit their line limits. |

Rust compilation used one job with development and test debug information
disabled. The `pre-commit` driver was unavailable and no active Git hook
was installed, so its configured checks were invoked directly. Normal
Git commits were used without a bypass. The new changelog fragment uses
the existing automated release mechanism.

## Primary-source recheck

The following official pages were retrieved over HTTPS on 2026-12-04.
Their findings agree with the original competitor table:

| Source | Rechecked fact and resulting choice |
| --- | --- |
| [RDFLib compare module](https://rdflib.readthedocs.io/en/stable/apidocs/rdflib.compare/) | `graph_diff` returns common and two exclusive triple sets. Use it as the independent difference reference for this small corpus. |
| [W3C RDF Dataset Canonicalization 1.0](https://www.w3.org/TR/rdf-canon/) | Canonicalization supports comparison despite blank-node labels. The example uses explicit referents and separately evaluates its rule profile before comparison. |
| [Sentence Transformers semantic textual similarity](https://sbert.net/docs/sentence_transformer/usage/semantic_textual_similarity.html) | The documented pipeline compares sentence embeddings, with cosine as the default similarity measure. Keep it as a retrieval alternative; the example's equality answer follows from its finite signed claim sets. |

## Scope

The issue expressly permits an example. This PR supplies equality,
differences and similarity for multiple expressions under the declared
profile, together with the repository evidence, online research,
alternatives and execution plans. It does not claim general equivalence
for arbitrary natural language. The separate historical requirements
tracked in the issue #20 audit remain outside issue #19's acceptance
criteria.
