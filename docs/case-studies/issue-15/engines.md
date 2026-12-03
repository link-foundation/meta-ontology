# Execution engines and interoperability

## Shared network

The example stores the R1 theory, its duplicate root and five program descriptions in one merge of 487 duplets. The runtime first proves and replays two grounded relations in one admitted context. Then it decodes the program descriptions from that same network and hands the admitted class values to each evaluator. Each program computes first projection on an ordered two-element application. The executable checks reverse the arguments and replace the first argument with its equivalent root occurrence. This witnesses agreement on those observations for the selected programs and input domain. [Executable example](../../../examples/grounded/engines.mjs) · [Native output](data/engines.json)

| Engine | Stored program and convention |
| --- | --- |
| Lambda calculus | The curried function `λa. λb. a`, evaluated by weak-head beta reduction on closed class values. |
| SKI | `S (K K) I` reduces on two arguments using the standard application rules. |
| Iota | `ι (ι (ι ι))`, with `ι x = x S K`, supplies first projection on the same applications. |
| Stored substitution | A stored tuple pattern binds variables, then applies the stored replacement to the binding. Its local operation borrows the match/substitute division of [link-cli](https://github.com/link-foundation/link-cli/blob/d4ec55bf79941aac2ef16d2f4077cc73798832d1/rust/src/query_processor_substitution.rs). |
| Markov normal algorithm | A fixed ordered table of seventeen string rules erases the second hexadecimal class key one digit at a time. A terminal rule removes the delimiter. Each step uses the leftmost match of the first applicable rule. |

The ontology carries values, context, admissions and program descriptions. The caller chooses an interpreter with its own operation vocabulary and limits. A finite network can hold any finite collection of descriptions within the size cap. Engine equivalence requires an observation contract for the domain in question, including termination and resources when they are observable. The example uses bounded evaluation and agreement on named finite inputs. This leaves general equivalence of arbitrary programs outside the witness.

## Relative Meta Logic comparison

We examined `link-foundation/relative-meta-logic` at `14372da81b10a934b1b18895f2ef293c3e111cd5`. Its JavaScript API exposes `evaluate` and proof substrate functions. The Rust and JavaScript implementations use a LiNo corpus. It provides selectable foundations, rules, proof objects and probabilistic or many-valued interpretation. Its source manifest depends on `links-notation` and `meta-language`. The current proof object and foundation interfaces lack an occurrence-to-grounded-class projection parameter and the grounded API's context and digest contract. A common notation by itself establishes syntax compatibility. [RML package and dependencies](https://github.com/link-foundation/relative-meta-logic/blob/14372da81b10a934b1b18895f2ef293c3e111cd5/js/package.json) · [RML proof and foundation reports](https://github.com/link-foundation/relative-meta-logic/blob/14372da81b10a934b1b18895f2ef293c3e111cd5/docs/FOUNDATIONS.md)

| Capability | Verified comparison |
| --- | --- |
| Occurrence storage and identity | Both accept LiNo through their own loaders. Meta-ontology publishes an explicit reverse map and preserves source ordinals. The bridge preserves the selected values by passing opaque validated keys. |
| Execution and identity | Meta-ontology provides projection and positive derivation. RML evaluates its language and selected truth-value operations. The bridge maps two decided inputs into an explicit two-valued RML theory. |
| Proof and admission | The bridge replays the grounded receipt before making the data available. RML has a separate proof checker and its own dependency and trust reports. A single checker for both proof formats requires a shared scope and calculus contract. |
| Result exchange | The bridge evaluates a query through the pinned upstream `evaluate` implementation, converts the result into a grounded document, and recovers it with the original selected context, package, receipt digest and class keys. A zero in this example is an explicit RML assignment. |
| Runtime and full adoption | The Rust and JS implementations of RML have an upstream parity pipeline. This repository verifies its own Rust/WASM/JS responses. A bidirectional bridge is executable here. Full upstream adoption requires changes and verification in the other repository. |

Reproduce the boundary with an RML checkout and Node. The actual bridge yielded probabilities 1 and 0, with no RML diagnostics. We also ran four upstream JS test files for foundations, kernel, proof substrate and probability, with 76 passing tests at the pinned revision. [Bridge source](../../../examples/grounded/relative-meta-logic.mjs) · [Observed output](data/relative-meta-logic.json)

```sh
git clone https://github.com/link-foundation/relative-meta-logic.git /tmp/relative-meta-logic
git -C /tmp/relative-meta-logic checkout 14372da81b10a934b1b18895f2ef293c3e111cd5
npm ci --omit=dev --ignore-scripts --prefix /tmp/relative-meta-logic/js
node examples/grounded/relative-meta-logic.mjs /tmp/relative-meta-logic/js/src/rml-links.mjs
node examples/grounded/relative-meta-logic.mjs /tmp/relative-meta-logic/js/src/rml-links.mjs --wasm
```

For repository-wide adoption, share versioned scoped fixtures first, use a class-key value adapter at the RML boundary, then define and cross-check proof exchange for selected fragments. Port RML's remaining loaders, proof paths, Rust/JS parity suites and authoring tools only after pinning the supported contexts and interpretations. In the reverse direction, accept probabilistic outputs as signed or scoped observations with their own provenance before defining any rule that turns them into grounded facts. This PR and its permitted branch live in meta-ontology. It contains the exchange example and comparison. Production adoption and proof-verification changes in the RML repository remain unverified.

## Existing components and research

- Filliâtre and Conchon's hash-consing algorithm interns ordered terms by unique keys and supports structural sharing. The existing grounded worklist could be reused directly because its keys already observe ordered SELF edges. A general term interner would still need these signatures and the context boundary. [Primary paper](https://usr.lmf.cnrs.fr/~jcf/publis/hash-consing2.pdf)
- Soufflé is an alternative for a finite constructor-free relational fragment. It would need a lossless export of the selected class values, admissions and rule witnesses. Generated pair terms and grounded receipts remain handled by the shared runtime in this PR. [Soufflé documentation](https://souffle-lang.github.io/tutorial)
- Church's undecidability result gives context for using a specified finite observation contract in the multi-engine example. Agreement on the selected applications is decidable by running the supplied bounded examples. [Church's original paper](https://doi.org/10.2307/2371045)
- The existing `meta-language` and `links-notation` packages supply graph and notation infrastructure. `link-cli` shows how stored restrictions and substitutions can address existing data. The semantic pair constructor needs the additional ordered Child/SELF contract. [meta-language](https://github.com/link-foundation/meta-language) · [links-notation](https://github.com/link-foundation/links-notation) · [link-cli](https://github.com/link-foundation/link-cli)
- The MTS source provides the different assumptions behind root uniqueness and ordered-pole extensionality, and the associated v0.16 issues discuss meaning and the ontological anchor. This experiment's explicit counterexample and admission policy make concrete which of those assumptions an application would need. [Pinned MTS foundation](https://github.com/netkeep80/anum_docs/blob/12d300add3eab133679675ba5f491e13794d8a9f/proofs/lean4/MtsFoundation.lean) · [Research program](https://github.com/netkeep80/anum_docs/issues/2126) · [Meaning and anchor](https://github.com/netkeep80/anum_docs/issues/2444)
