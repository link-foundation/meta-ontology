# Issue #19 · Operations on meaning

[Issue #19](https://github.com/link-foundation/meta-ontology/issues/19) asks for exact equality, differences, and similarity across multiple expressions, delivered in code or an example. It also asks for a case study with repository and online evidence, an inventory of requirements, and alternatives and plans for each. The [intake record](data/intake.json) captures the full issue and the discussion state. The working example and study are tracked in [PR #22](https://github.com/link-foundation/meta-ontology/pull/22).

## What the repository already supports

| Component | Available operation | Implication for this case |
|---|---|---|
| [Cycle-safe bisimulation](../../../rust/src/kernel/bisimulation.rs) | Compares duplet shapes in structural mode or preserves names in named mode. | Inspect the carrier or a term after alignment. Structural mode can identify renamed shapes even when the referents differ. |
| [Grounded class projection](../../../rust/src/kernel/grounded/semantic.rs) and [PR #16](https://github.com/link-foundation/meta-ontology/pull/16) | Interns grounded ordered pair signatures and exposes occurrence provenance. | Reuse for frame-relative term identity. Aliasing two phrases and identifying their subject still require a declared vocabulary. |
| [Grounded pattern equivalence](../../../rust/src/kernel/grounded/mod.rs) and [PR #18](https://github.com/link-foundation/meta-ontology/pull/18) | Compares patterns up to bijective variable renaming. PR #18 also uses one constructor term that gives different values in two scoped interpretations. | Carry the same interpretation and axioms for both sides of any equality claim. |
| [Text importer](../../../rust/src/import/text.rs), [chart parser](../../../networks/grammar/parser.lino), and [English grammar](../../../networks/grammar/en.lino) | Imports tokens, derives parses, and represents ambiguous parses separately. | A general parser is a possible entry point. This example uses a small declared phrase table and exposes multiple candidate meanings when grounding is ambiguous. |
| [RDFS theory](../../../networks/theories/rdf.lino) and [rule evaluator](../../../rust/src/kernel/rules.rs) | Infer class membership from a subclass edge and keep the rule responsible for a derived fact. Evaluation enforces resource bounds. | Run the existing `rdfs9` rule and a profile rule for explicit negative evidence to saturation for each expression. |

## Standards and existing tools

The review considered exact representation equality, inference-aware comparison, and ranked similarity. The checked-in experiment runs two of the library paths on a shared corpus. The remaining rows are documentation and paper findings.

| Source | What it compares | Use in this project |
|---|---|---|
| W3C RDF 1.1 and RDFC-1.0 | RDF entailment is defined relative to an entailment regime. RDFC-1.0 canonicalizes RDF datasets, including blank node identifiers, for dataset comparison and hashing. | Use canonicalization when blank-node renaming matters. Equal consequences under a subclass rule require evaluating the regime first. [RDF semantics](https://www.w3.org/TR/rdf11-mt/) · [Dataset canonicalization](https://www.w3.org/TR/rdf-canon/) |
| RDFLib and OWL-RL | `graph_diff` returns the common graph and two exclusive graphs after blank node canonicalization. The `owlrl` package can independently materialize RDFS entailments with `DeductiveClosure(RDFS_Semantics)`. | Use as an independent reference for the positive fragment. Project onto the example’s vocabulary before diffing so built-in RDF facts cannot dilute the score. [RDFLib compare module](https://rdflib.readthedocs.io/en/stable/apidocs/rdflib.compare/) · [OWL-RL documentation](https://owl-rl.readthedocs.io/en/latest/owlrl.html) |
| W3C OWL 2 and Ecco | OWL defines entailment and constructs such as `EquivalentClasses` and `SameIndividual` for explicitly modeled meaning. Ecco classifies ontology edits by their effect on entailment and identifies affected concepts under several finite grammars. | Use a reasoner when comparing OWL axioms under OWL semantics. Borrow the distinction between an asserted edit and an observable consequence. [OWL 2 Direct Semantics](https://www.w3.org/TR/owl2-direct-semantics/) · [Ecco project](https://github.com/rsgoncalves/ecco) |
| W3C SKOS and NLTK WordNet | SKOS defines different mapping properties for exact and close concept matches. WordNet groups senses in synsets and NLTK offers taxonomy-based `path_similarity` for selected synsets. | Supply candidate senses or explicit concept mappings. A sense-level match alone leaves subject identity, scope, and sentence polarity to the grounding step. [SKOS mapping properties](https://www.w3.org/TR/skos-reference/#mapping) · [NLTK WordNet guide](https://www.nltk.org/howto/wordnet.html) |
| AMR and Smatch | Smatch scores overlap of semantic graph triples after aligning variables, using precision, recall and F1. | Use graph matching to rank parsed sentence candidates. Establish domain entailments and report signed differences separately from graph overlap. [Cai and Knight, 2013](https://aclanthology.org/P13-2131/) |
| Sentence-BERT and Sentence Transformers | Encodes text as vectors and scores similarity, commonly with cosine similarity. | Use for retrieval when the candidate set is large. A score measures proximity in the embedding space. Exact equality and contradiction require evidence from a meaning model. [Reimers and Gurevych, 2019](https://aclanthology.org/D19-1410/) · [Similarity documentation](https://sbert.net/docs/sentence_transformer/usage/semantic_textual_similarity.html) |

Canonicalization asks whether two representations encode the same graph up to an allowed renaming. Entailment asks what each representation commits to in a specified theory. Similarity asks how much they share under a specified measure. For example, “the robin is a bird” and “the robin is a bird. The robin is an animal” yield different asserted graphs under direct encoding. Once subclass inference runs, the extra animal assertion is redundant. The sentences “the robin is a bird” and “the robin is not a bird” have high word overlap while disagreeing on the same proposition.

## Comparison contract

An expression is a conjunction of one or more controlled English clauses. One CLI argument supplies one expression. The profile explicitly binds subject phrases to referents and predicate phrases to positive or negative class claims. It assigns no class membership to a referent in advance. It resolves all clauses before inference. Zero candidates, multiple distinct candidates, and incomplete derivations leave affected pairs undecided. Other pairs in the same batch can still be compared.

For each grounded expression `E`, let `C(E)` be the set of its stated claims plus their finite closure under the profile. A claim is an ordered subject and class with explicit polarity. The background subclass hierarchy is shared but excluded from the observed set. Only asserted and derived class claims about the expression enter the comparison.

| Operation | Rule |
|---|---|
| Exact meaning | `C(A) = C(B)`. Identical finite closures entail the same claims under this profile. |
| Directional entailment | `A` entails `B` if `C(B) ⊆ C(A)`. A proper subset identifies the more informative side. When neither contains the other, the relation is incomparable. |
| Difference | Report `C(A) ∩ C(B)`, `C(A) ∖ C(B)`, and `C(B) ∖ C(A)` as explicit claims, preserving sign and referent. |
| Similarity | `card(C(A) ∩ C(B)) / card(C(A) ∪ C(B))`, where `card` is set cardinality. A grounded expression always contributes at least one claim. The score is reported without a threshold. |
| Conflict | A claim conflicts with explicit evidence of the opposite polarity for the same subject and class in the other closure. Absence of a claim supplies no negative evidence. |

The two rules are monotone on signed facts. Positive membership travels up the subclass links and explicit negative evidence travels down. Both can coexist without producing unrelated conclusions. In that case equality compares the evidence sets, and a pair can be both equivalent and in conflict. A score of 1 means equal claim sets within this profile. The score will change if the shared vocabulary or rules change, because each implied claim contributes equally. The score of a zero-overlap pair says only that the signed claims have no elements in common. It supplies no evidence about the words, subjects or classes outside the compared propositions.

The example assumes supplied referents and a finite domain. The short phrase “the crane” has two referents in the profile, so even “the crane is a bird” stays ambiguous. Inferring the intended referent from the assertion would require independent context. The example likewise leaves arbitrary prose, syntax outside its clause grammar, quantifiers, and cross-profile comparisons undecided or outside the input contract.

## Requirements, alternatives, and execution

| Issue requirement | Alternatives and implementation plan | Evidence |
|---|---|---|
| Compare multiple similar expressions | An open text parser could propose candidates or a formal input could bypass text grounding. Use a finite profile for reproducible surface variation. Ground and saturate each expression once, then emit every pair in input order. | Three-input batch test verifies all pairs and stable indices. The reference experiment runs eight expressions and checks all 28 pair positions. |
| Answer exact meaning equality | Named or structural graph equality can check representation identity. Mutual entailment can also collapse redundancy. Compare complete signed closures and verify paraphrase, case and whitespace, a repeated clause, and a redundant consequence. | `paraphrases_and_redundant_consequences_have_equal_meaning`. The expanded RDF reference agrees, while the asserted reference detects one extra triple. |
| Identify differences | A surface diff can find edits; graph and entailment diffs reveal different claims. Report the shared and exclusive claims and explicit conflicts. Verify both directions and distinct referents. | `broader_claim_has_directional_difference_and_fractional_similarity` and `absence_distinct_referents_and_explicit_conflict_are_distinguished`. RDF comparison also checks each positive claim in the difference. |
| Answer similarity and related questions | Lexical overlap, embeddings or Smatch can rank approximate matches. Use Jaccard on consequences so the score can be explained by the displayed claims. Give entailment and conflict as separate fields and abstain for unknown or partial closures. | Tests verify full, partial and zero overlap, reversed direction, contradictory evidence, ambiguity and resource bounds. The lexical control below ranks an explicit denial above an exact paraphrase. |
| Gather repository data and search online for related tools and facts | Use prior PRs and their kernel components to establish available primitives. Check primary standards, tool documentation and research papers, then run a small external reference rather than adopting it as a runtime dependency. | Component and competitor tables above, the [intake record](data/intake.json), and [reference results](data/comparisons.json). |
| Publish the case study and plan, and deliver the operations in one PR | A kernel command would expand the shared API. An example can reuse the existing Rust API while keeping the profile as Links Notation data. Add the example tests to ordinary `cargo test`. Publish reproduction instructions, method, results and this matrix in the same PR. | [Example and instructions](../../../examples/meaning_comparison/README.md), [configured Cargo example](../../../Cargo.toml), and [PR #22](https://github.com/link-foundation/meta-ontology/pull/22). |

## Measured comparisons

The archived corpus is synthetic so each expected referent, sign and axiom is inspectable. The reference script supplies positive assertions independently as RDF triples, then diffs them before and after RDFS closure. The RDFS projection keeps only the example’s class assertions in its own namespace. All six positive pairs are checked against the Rust example for common claims, directional differences, relation, and score. Signed and unresolved rows exercise the Rust example and the lexical control. They use no OWL negative-assertion interpretation.

| Compared with “The robin is a bird” | Result under the profile | Reference observation |
|---|---|---|
| “The redbreast is an animal. The redbreast is avian.” | Equivalent, 1. | RDFLib finds one extra asserted triple on the right. After RDFS closure, all three claims are shared. |
| “The robin is an animal.” | Left entails right, 1/3. Both document animal membership, while bird and vertebrate membership are left-only. | The asserted RDF diff has no shared triple. Expansion exposes the shared animal claim. |
| “The sparrow is a bird.” | Incomparable, 0. No conflicts. | Both sides entail the same classes for different subjects. The expanded graphs share no projected triple. |
| “The robin is not a bird.” | Incomparable, 0. One explicit conflict. | Five of six distinct words are shared. The equivalent redbreast expression shares two of nine distinct words. |
| “The robin is not an animal.” | Incomparable, 0. Three explicit conflicts. | Negative inheritance supplies denied vertebrate and bird membership in addition to the stated denial. |
| “The crane is a bird” and “The robin can fly” | Unknown in both cases. | The crane yields two candidates. The profile lacks a flying predicate. |

Run the application and its automated tests using the [example instructions](../../../examples/meaning_comparison/README.md). To reproduce the external comparison from the repository root, use Python 3.10+ and an isolated environment:

```sh
cargo build --locked --example meaning_comparison
python3 -m venv /tmp/meta-ontology-19-python
/tmp/meta-ontology-19-python/bin/pip install rdflib==7.5.0 owlrl==7.1.4
/tmp/meta-ontology-19-python/bin/python experiments/issue-19/compare_rdf.py \
  target/debug/examples/meaning_comparison > /tmp/meta-ontology-19-comparisons.json
diff -u docs/case-studies/issue-19/data/comparisons.json /tmp/meta-ontology-19-comparisons.json
```

The [integration verification](verification.md) records the current main integration, all seven regression cases, and a fresh check of primary sources.

The pre-existing case-study template and its evidence concern a CI failure in another repository and are available in [legacy-ci-template.md](legacy-ci-template.md).
