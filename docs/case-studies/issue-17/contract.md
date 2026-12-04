# Theory fragment 1

A consumer first calls `grounded / decode-document` with a LiNo network and an explicit entry occurrence. The existing document transport represents each ordered list as a chain of duplets. Object members, record fields, strings and tagged arrays are also composed of binary links. The theory reader consumes those records as a typed AST. It resolves every reference and checks term and formula sorts without invoking either theory. [Document codec](../../../rust/src/kernel/grounded/document.rs) · [Fragment reader](../../../examples/theory-fragment/protocol.mjs)

## Records and scope

The document's `protocol` field is `theory-fragment/1`. Its arrays hold source, sort, symbol, shared expression, theory and mapping declarations. Within a theory, laws and models are separate local tables. A theory declares one version and context, admitted sort and symbol IDs, and an empty frame or two ordered unary projections. Each law and model carries the theory's context. A law can only depend on IDs in its own law table. In particular, two different theories can each own law 5. A model selects which laws its finite carrier is intended to witness through its `checks` list.

Identifiers are document-local references, assigned independently of serialization order. Source labels and annotations are metadata. A symbol declaration gives its ordered input sorts, result sort, and an optional `when` pointing to an admitted predicate of the same input signature. A model must give a value carrier for every admitted sort. Function and predicate tables have one row per argument tuple. For an operation with a `when` predicate, the table must contain exactly the rows where the predicate is true. Quotient values have IDs local to a model and sort. Separate source occurrences carry source references, denotations and ordered occurrence poles. Multiple source occurrences can denote one value.

S and M explicitly admit the same declaration IDs for start, finish, form, its admission predicate and R. Their Grounded declarations have the same label and different identities. Both admit one shared closed AST for `form(R,R)`. They interpret it using their own model tables. In particular the AST address and each declaration ID in the expression are common, while the result value depends on the selected model. A context selects the reading of the ordered frame. The five-value witness distinguishes the two mirror pairs.

## Expressions

The wire uses tagged arrays. Argument and binder lists retain their order.

| Wire structure | Rule |
| --- | --- |
| `["var", id]` | Resolve an active lexical binder with this ID |
| `["nat", sort, value]` | Natural literal of the declared natural sort |
| `["use", expression]` | Use a shared closed expression admitted by the theory |
| `["call", symbol, args]` | Apply an admitted declaration to an ordered list of terms of the declared sorts |
| `["eq", a, b]`, `["neq", a, b]` | Value equality and inequality on terms of the same sort |
| `["lt", a, b]` | Strict natural order on terms of the same natural sort |
| `["not", f]`, `["and", f, g, ...]`, `["or", f, g, ...]` | Boolean connectives with at least two operands for and/or |
| `["implies", f, g]`, `["iff", f, g]` | Implication and equivalence |
| `["forall", [{id,sort}, ...], f]` | Quantify in order, then evaluate the formula under the extended lexical scope |

`Bool` is the formula result, separate from object sorts. Abstract sorts stand for arbitrary declared carriers. Each finite witness supplies a finite selection of values, including for any natural sorts it uses. The reader rejects missing or duplicate active binder IDs and canonicalizes each reference to its distance from the innermost binder. It preserves operand order, scope, symbol identity, law ownership and dependencies. Round-trip equality compares those canonical records, the model and mapping tables, and separately the provenance and labels. Ordering of declaration sets and table rows is immaterial. The finite evaluator enumerates the supplied carriers, short-circuits Boolean guards and reports an error if evaluation reaches a partial call outside its table. It evaluates selected closed formulas and does no proof search.

## Identity and constructor

In S, the law for a grounded value compares the complete ordered one-step signature. A pole agrees with another pole if both are SELF, or both are Child and their child values agree. Any non-SELF edge of a grounded value leads to a grounded value of strictly lesser natural height. This gives recursive comparison of the finite signatures by induction on height. SELF edges project to the value itself. In the full finite-signature profile a grounded argument pair admits an ordinary constructor result with two Child tags. The two-value table checks only the admitted call `(R,R)`. Its two poles both project to R and its signature differs from the full SELF signature in both positions.

In M, the admitted FND_13 theorem states that for two grounded values equality is equivalent to agreement of both ordered poles. The normalization operation, its composition operation, the recursive equation and grounded completeness are stored as distinct declarations and assumptions. The source theorem proves the forward direction by substitution and the reverse direction by the recursive equation on both values and grounded completeness. The separate FND_02 result uses the A1 separation premise and a root witness. FND_02 and A1 are outside FND_13's dependencies. [Pinned Lean normalization and FND_13](https://github.com/netkeep80/anum_docs/blob/12d300add3eab133679675ba5f491e13794d8a9f/proofs/lean4/MtsFoundation.lean#L190-L281) · [Pinned FND_02](https://github.com/netkeep80/anum_docs/blob/12d300add3eab133679675ba5f491e13794d8a9f/proofs/lean4/MtsFoundation.lean#L167-L175)

For the M root consequence, assume that R is grounded, has both poles at R, and the admitted call `form(R,R)` returns a grounded value. The projection laws give both poles of the result as R. Applying FND_13 gives `form(R,R)=R`. The singleton model checks the assumptions, consequence and observation separately. Two distinct self-closure occurrence addresses denote its one value. The nondegenerate five-value fragment has distinct ordered pole pairs `(R,R), (O,R), (R,C), (O,C), (C,O)`. It supplies only the R/R and the O/C and C/O constructor calls. Neither witness purports to realize the full MTS contract.

## Mappings and claims

A mapping identifies each endpoint as `[theory, context, model]`, an explicit value correspondence between named source and target sorts, a symbol table, and claims with a status. The function check visits source rows whose inputs lie in the stated mapping domain, checks that their outputs have images, and compares the mapped result with the target call. The predicate check compares both truth values, including failure to reflect a predicate. Injectivity, preservation of disequality, and reflection of equality each fail on a pair with a common image. Reported counterexamples carry the concrete values or call. Status `finite-check` triggers these checks. Other statuses record an assertion, an external certificate status or an open property.

For h, the two distinct S values R and X both map to R in M. This preserves both projections and commutes with the common admitted constructor call. It loses disequality, equality reflection and reflection of full self-incidence. For g, the single M value R maps to the S value R, so it preserves each pole. The S constructor on the image instead returns X, giving an explicit counterexample to constructor preservation. These properties apply to the stated finite endpoints. [Machine-readable results](data/report.json)

## Self-description and trust

The same reader decodes a third theory that describes the expression roles, payload slot counts, reference resolution and admission, lexical binding, and identity by occurrence address within one carrier. Its grammar table links each normative wire tag to a constant whose arity laws are ordinary formulas. In particular the theory describes two required payload slots and variable arity for both conjunction and disjunction.

An independent consumer must know the LiNo and grounded document formats, the entry address, the version and record grammar above, and the rules of the selected interpretation. The external reader supplies structural validation, sorting and binder normalization. The finite interpreter supplies equality of model values, Boolean operations, natural order, and quantification over the supplied model carriers. Decoding the third theory supplies a description of these choices. Executable bootstrap and a correctness proof for a generated reader would require separate evidence.

A stored law has a status and provenance. Representation by itself supplies neither execution nor proof of the law. This example evaluates finite witnesses. The cited Lean source supplies an external theorem reference. Its proof was inspected and was not replayed by the example. There is no global admission of stored theory laws into the occurrence or semantic execution API.

Relative Meta Logic can consume a selected theory and model via the decoded declarations, canonical formula AST, context and direction, operation domains, local dependencies and claim statuses. Translation to its own syntax, proof checking and certificate exchange need a versioned agreement for each target calculus.
