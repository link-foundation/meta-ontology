# Requirements and verification

The issue supplies fourteen distinguishing checks and six implementation stages. The later comment requests an audit of outstanding earlier work, multiple engine examples, Relative Meta Logic compatibility, and a researched case study. [Issue archive](data/issue.md) · [Later comment](data/discussion.md)

## Issue #15

| Requirement | Implementation and evidence |
| --- | --- |
| S0, SE01 | Archive the base and replay the compiled native occurrence interpreter before changing the kernel. The baseline reports 104 occurrences, 103 classes, and BOUND/UNBOUND. `semantic_root_alias_and_type_inheritance` and the WASM suite assert equal semantic results. |
| S1, SE04 | Finite quotient with reverse provenance, independently checked on all 729 three-node graphs. The constructor interns ordered child classes, and `constructor_keeps_self_incidence_distinct_and_interns_equivalent_input_poles` covers the self-collision, generated pairs, and the five R/O/C/L/U forms. |
| S2, SE02 | Decode and admit on raw occurrences before projecting literal values. `literal_and_repeated_variable_tests_use_the_selected_identity` distinguishes the literal match across profiles and exercises the earlier behavior explicitly. |
| S2, SE03 | Bind through projected values with the raw variable key. The same test checks repeated variables against equal and distinct classes. |
| S2, SE05 | Project R1 type declarations, membership and subtype roles. Native tests verify both inherited memberships, an equivalent declaration target, no extra facts, and disjoint role observations. |
| S2, SE06 | Fix the occurrence frame and package before canonicalization. `observed_context_alias_cannot_admit_packages_or_rules` checks two distinct meanings, forged scope, withdrawal of an admitted binding, and withdrawal of the inheritance rule. |
| S1–S2, SE07 | Use class keys independent of occurrence names and declaration order. `renaming_mirroring_and_representation_counts_are_independent` compares results and confirms the receipt changes on renaming. Class reverse maps preserve occurrence names and ordinals. |
| S1–S2, SE08 | Normalize ordered poles in the selected frame. Native and WASM checks include coordinated mirroring, ambiguous and invalid markers, and prior behavior for opposite orientations. |
| S1–S2, SE09 | Stop the projection at non-self cycles and diagnose ungrounded semantic operands. `ungrounded_values_are_diagnosed_only_when_the_execution_uses_them` covers a three-link cycle as unrelated storage, query operand, initial fact and decoded literal. The earlier explicit-grammar regression still exercises occurrence execution with mutual recursion. |
| S3, SE10 | Bind receipts to native scope and reconstruct classes before replay. `semantic_receipt_replay_pins_class_substitution_context_and_admission` checks valid replay and tampered class, binding, rule, context, profile, package, normalization and admission. |
| S4, SE11 | Work, round, pattern, source and link caps. `semantic_resource_limits_do_not_publish_partial_results` exercises growing rules, cyclic syntax and a 2,048-level shared graph. Failure responses carry no intermediate facts or receipts. |
| S4–S5, SE12 | The [transfer argument](contract.md#when-execution-transfers) gives sufficient conditions. A native literal rule crosses both profiles before replacing one representative, and the R1 alias witness distinguishes the profiles at query time. |
| S1, S4, SE13 | `merged_classes_preserve_original_source_names_and_ordinals` merges two named R1 copies, checks the reverse map, reads the shared root via an alias, replays the receipt, and rejects the other source's package. Existing occurrence merge and alignment tests remain in the suite. |
| S4, SE14 | Existing native suites, Rust/WASM/JS parity and conformance, packaged runtime, and comparative time, memory, occurrence, class, fact and proof-step measurements. See the [reproduction commands](README.md#reproduction), [baseline and implementation revisions](data/revisions.json), and [measurements](data/metrics.json). |
| S5 | The [contract](contract.md) records the mathematical scope, proof and limits. The [engine study](engines.md) documents the runnable alternatives, compatibility audit and primary sources. |
| Later comment · many engines | One merged network supplies replayed class values and stored forms to iota, SKI, lambda, stored substitution and Markov engines. The Node example and WASM test exercise equivalent aliases and swapped inputs. |
| Later comment · Relative Meta Logic | Pinned upstream checks and live round trip. Full adoption and proof-format parity in the upstream repository are open. See the [compatibility matrix](engines.md#relative-meta-logic-comparison). |
| Later comment · research | Archived requirements, data and comparative measurements. The [research notes](engines.md#existing-components-and-research) identify reusable components. The table below records the previous open requirements and the work each would need. |

The Rust cases are in [mod_semantic_tests.rs](../../../rust/tests/internal/kernel/grounded/mod_semantic_tests.rs), with cross-runtime cases in [requests.mjs](../../../examples/grounded/requests.mjs) and [grounded.test.mjs](../../../js/tests/grounded.test.mjs).

## Earlier requirements revisited

PR #14's [requirement register](../issue-13/requirements.tsv) records its finite witnesses and open criteria. The initial text of issue #15 limits this experiment to execution identity. The later comment asks to revisit all undelivered earlier requirements. The table identifies the work actually advanced by the experiment and the evidence still needed for those broader claims.

| Earlier IDs | Evidence here | Remaining criterion and plan |
| --- | --- | --- |
| S3, S4 | The grounded class model covers a bounded explicit grammar and R1, with a proof of pole preservation, positive replay and a conditional transfer argument. | A mechanically verified refinement to an agreed complete MTS machine model needs the complete model, explicit domain assumptions and formal correspondence to the interpreter. |
| S5 | The same semantic class is visible across a namespaced union after selecting admissions. Positive grounded proofs independently replay. | External theory embeddings and checker replay for OWL profiles, ZFC, AFA and dependent type theory remain open. Specify each source calculus and target proof translation, then validate each fragment with its reference checker. A complete decision procedure across arbitrary theories is unavailable. |
| S6, W7 | Five small execution conventions and RML exchange on one graph extend the prior typed AST witness. | The complete Universal Translator pipeline and cross-language semantics are still open. Define admitted graph encodings for grammar, analysis, transformations and emission, then verify semantics per supported source-target pair. |
| S7 | The Relative Meta Logic audit and adapter test a real external implementation in both data directions. | Complete adoption across the ecosystem, including in Relative Meta Logic itself, requires coordinated changes in those repositories and executable compatibility results at pinned revisions. |
| W3 | Programs and scoped source data survive as one graph, and several interpreters recover named descriptions and use the same semantics. | Verified semantic self-hosting for the full selected theories needs executable encodings and a bootstrap and preservation proof for each theory. |
| W4 | Semantic identity and provenance survive namespaced merge without changing admission. | General compatibility decisions need interpretation-specific logical mappings and satisfiability or consistency criteria. Specify the requested logic and conflict policy before extending merge. |
| W5 | Both profiles supply practical link, class, time and memory measurements on the same corpus. | A global minimality/readability claim requires a specified family of encodings, allowed host knowledge, preserved observations, a cost model, and a lower bound. Compare only parameterized fragments with those inputs fixed. |
| W6, W8 | Alias, rename, declaration order and consistent mirror transport are exercised on a finite framed interpretation. | General natural-language fidelity and topology-only semantic recovery remain open. Identical topologies can encode different intended referents. Establish an interpretation and context, then measure preservation within the stated vocabulary. |
| W10 | This PR supplies the distinguishing issue #15 checks and identifies the earlier gaps. | Full completion under the later comment's broad reading is open for the criteria above. |

The older reference witnesses remain reproducible through the [issue #13 verification commands](../issue-13/verification.md). The open entries above retain their status independently of passing CI.
