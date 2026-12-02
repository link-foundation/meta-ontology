# Online research notes for issue #11 (duplet-link meta-ontology core)

**Research date: 2026-12-02.** All mutable facts in this document (crate/npm versions,
repository metadata, "latest" specification status, page revisions) are pinned to that date and
may have changed since. Immutable facts (published theorems, W3C Recommendation text, paper
bibliography) were checked against primary sources where possible; anything that could **not** be
verified against a primary source is marked explicitly as *unverified*.

Scope: thirteen topics requested for the case study. Each section gives a short factual summary,
the definitions/algorithms/axioms needed to implement or encode the idea as link data, and a
`Sources:` list of primary or authoritative URLs (W3C, papers, SEP, official documentation).

---

## 1. Non-well-founded sets, AFA and hypersets (Aczel 1988; Barwise & Moss 1996)

Aczel's *Non-Well-Founded Sets* (CSLI Lecture Notes 14, 1988) replaces the Foundation axiom of
ZFC by the **Anti-Foundation Axiom (AFA)**: *every (accessible pointed) graph has a unique
decoration*. A decoration of a graph is a function `d` from nodes to sets with
`d(g) = { d(h) : g → h }` (children become elements). ZFA (ZFC with FA replaced by AFA) is
equiconsistent with ZFC and has a canonical model obtained by quotienting the universe of graphs by
maximal bisimulation. The one-node loop graph `g → g` is decorated by the unique set `Ω = {Ω}`.
Under AFA, two nodes `x, y` decorate the same set iff some bisimulation relates them, so **set
equality becomes bisimilarity** — this is exactly the equivalence the issue asks for on circular
duplet links. Coalgebraically, AFA says `(V, ∈)` is a final coalgebra for the powerset functor
(on classes), which is the categorical reason coinduction is the right proof principle for
hypersets. Barwise & Moss, *Vicious Circles* (CSLI Lecture Notes 60, 1996) develop the theory,
including bisimulation-based reasoning about streams, self-referential propositions and the Liar.

Implementation-relevant definitions:

- Graph `G = (N, E)`; decoration `d : N → Sets`, `d(n) = { d(m) : (n, m) ∈ E }`.
- AFA: for every graph there is exactly one decoration. FA (Foundation) implies only
  *well-founded* graphs have (unique) decorations.
- Bisimulation on a graph: `R ⊆ N × N` such that whenever `x R y`: for every `x → x'` there is a
  `y → y'` with `x' R y'` (zig) and for every `y → y'` there is `x → x'` with `x' R y'` (zag).
  Maximal bisimulation `≡` is an equivalence; under AFA `d(x) = d(y) ⇔ x ≡ y`.
- For duplet links `(id: source target)` the natural graph has an edge from `id` to `source`
  and to `target` with *ordered positions*; bisimulation must therefore be taken on the
  2-sorted/labelled graph (label edges `src`/`tgt`), not the unlabelled one, otherwise
  `(a: b c)` and `(a: c b)` would collapse.

Sources:
- https://plato.stanford.edu/entries/nonwellfounded-set-theory/ (SEP, Lawrence S. Moss; first published 2008, revised 2018)
- https://web.stanford.edu/group/cslipublications/cslipublications/site/0937073229.shtml (CSLI page for Aczel, *Non-Well-Founded Sets*, 1988)
- Barwise & Moss, *Vicious Circles*, CSLI Lecture Notes 60 (1996): no stable publisher page could be verified on 2026-12-02; the SEP entry above gives the full bibliographic record.

---

## 2. Bisimulation and partition-refinement algorithms (Kanellakis–Smolka, Paige–Tarjan, Hopcroft, Dovier–Piazza–Policriti)

Computing the **maximal bisimulation** (= coarsest stable partition, = bisimulation contraction /
minimal hyperset representation) of a finite graph is a solved problem with well-understood
complexity. Kanellakis & Smolka (PODC 1983; *Information and Computation* 86(1):43–68, 1990) give
an `O(m·n)` partition-refinement algorithm. Paige & Tarjan, "Three Partition Refinement
Algorithms" (*SIAM J. Comput.* 16(6):973–989, 1987) solve the *relational coarsest partition
problem* in `O(m log n)` time and `O(m + n)` space using Hopcroft's "process the smaller half"
trick; Hopcroft's 1971 `O(n log n)` DFA minimization is the special case of a deterministic,
total labelled transition function. Dovier, Piazza & Policriti, "A Fast Bisimulation Algorithm"
(CAV 2001, LNCS 2102, pp. 79–90) and the journal version "An efficient algorithm for computing
bisimulation equivalence" (*Theoretical Computer Science* 311 (2004) 221–256) exploit the
set-theoretic **rank** of nodes: bisimilar nodes have equal rank, so the graph is processed
bottom-up rank by rank, running in `O(|N| + |E|)` on well-founded (acyclic) graphs and never worse
than Paige–Tarjan `O(|E| log |N|)` in general.

Key definitions (verified from the CAV 2001 text, Zenodo open-access copy):

- Stability: partition `P` is *stable* w.r.t. relation `E` if for all blocks `B, B' ∈ P`, either
  `B ⊆ E⁻¹(B')` or `B ∩ E⁻¹(B') = ∅`. The coarsest stable refinement of the initial partition is
  the maximal bisimulation.
- Paige–Tarjan refinement step: pick a *splitter* block `S` (smaller half of a compound block);
  for each block `B` that has some but not all elements with an edge into `S`, split `B` into
  `{x ∈ B : x → S}` and `{x ∈ B : x ↛ S}` (three-way split using edge counts in the
  `O(m log n)` version). Repeat until no splitters remain.
- Dovier–Piazza–Policriti rank (Def. 5, acyclic case): `rank(n) = 0` if `n` is a leaf;
  `rank(n) = 1 + max{ rank(m) : (n, m) ∈ E }` otherwise.
- General case (Def. 7–8): let `G_scc` be the graph of strongly connected components, `c(n)` the
  SCC of `n`, and `WF(G) = { n : the subgraph reachable from n is acyclic }`. Then
  `rank(n) = 0` if `n` is a leaf in `G`; `rank(n) = −∞` if `c(n)` is a leaf in `G_scc` and `n` is
  not a leaf in `G` (such nodes are all bisimilar to `Ω = {Ω}`); otherwise
  `rank(n) = max( {1 + rank(m) : (c(n), c(m)) ∈ E_scc, m ∈ WF(G)} ∪ {rank(m) : (c(n), c(m)) ∈ E_scc, m ∉ WF(G)} )`.
  Proposition 3: `m ≡ Ω ⇔ rank(m) = −∞`, and `m ≡ n ⇒ rank(m) = rank(n)`.
- Algorithm skeleton (general case): compute SCCs and ranks; initialise partition with the rank
  components `B_−∞, B_0, …, B_ρ`; collapse `B_−∞`; for `i = 0..ρ` run Paige–Tarjan on the
  subgraph of rank `i` (or a linear-time variant when there are no "multiple" nodes), collapse
  the resulting blocks, and use the collapsed nodes as splitters for higher ranks. Worst case
  `O(|E| log |N|)`; linear when the graph is well-founded.
- For the issue: canonical form = bisimulation contraction (quotient by `≡`) followed by a
  deterministic ordering (e.g. by rank, then by hash of children) so that structurally equal
  circular definitions receive identical content-addressed hashes. The rank is itself a useful
  component of the hash of a node because it is a bisimulation invariant.

Not verified: the exact page range of Kanellakis–Smolka PODC 1983 and Hopcroft 1971
(*Theory of Machines and Computations*, pp. 189–196 is the commonly cited reference).

Sources:
- https://doi.org/10.1137/0216062 (Paige & Tarjan 1987)
- https://doi.org/10.1016/0890-5401(90)90025-D (Kanellakis & Smolka 1990)
- https://doi.org/10.1007/3-540-44585-4_8 (Dovier, Piazza, Policriti, CAV 2001; open-access copy: https://zenodo.org/records/14356246)
- https://doi.org/10.1016/S0304-3975(03)00361-X (Dovier, Piazza, Policriti, TCS 311, 2004)

---

## 3. Coinductive logic programming (co-LP, co-SLD resolution) and tabling

Simon, Mallya, Bansal & Gupta, "Coinductive Logic Programming" (ICLP 2006, LNCS 4079,
pp. 330–345) and the ICLP 2007 follow-up define **co-LP**: predicates may be declared
coinductive, and their meaning is the *greatest* fixed point over rational (finitely
representable, possibly cyclic) terms. Operationally, **co-SLD resolution** extends SLD with the
*coinductive hypothesis rule*: a coinductive goal succeeds if it unifies with one of its ancestor
calls in the current derivation (the call is "assumed true" because it is being proved), and the
unifier may bind variables to cyclic terms (`X = f(X)`). The co-SLD state is a pair
`(resolvent, set of term equations)`; soundness is proved w.r.t. the greatest fixed point;
completeness holds only for proofs that are rational (regular) trees. Inductive and coinductive
predicates are allowed in the same program only under **stratification**: they must not be
mutually recursive. Practical systems: YAP (original prototype), SWI-Prolog
`library(coinduction)` with `:- coinductive p/1.` (its documentation states that stratification is
*not* checked), Logtalk's `coinductive/1` directive, and XSB's SLG tabling (which gives the
well-founded semantics for negation and terminates on cyclic positive recursion by memoising
calls).

Implementation-relevant rules:

- `p :- p.` succeeds coinductively (greatest fixed point contains `p`).
- `stream([H|T]) :- stream(T).` succeeds with `X = [H|X]` (a rational infinite list).
- co-SLD step: given goal `G` and ancestor `A` (same coinductive predicate) with mgu `θ`, succeed
  with `θ` without expanding `G`. Otherwise resolve as in SLD.
- Rational-term unification requires occurs-check-free unification with cycle detection (a
  union-find over term graph nodes), which is exactly a bisimulation check between two term
  graphs — unifying `X = f(X)` with `Y = f(f(Y))` must succeed.
- Tabling (SLG): calls are memoised in a table keyed by the (variant of the) call; a repeated
  variant call consumes answers from the table instead of re-expanding, giving termination for
  Datalog-like programs and least-fixed-point semantics; co-LP instead *succeeds* on a repeated
  (unifiable) call, giving greatest-fixed-point semantics. Both mechanisms are needed for the
  issue: inductive queries over finite link sets (tabling / Datalog) and equivalence of circular
  definitions (coinduction).

Sources:
- https://doi.org/10.1007/11799573_25 (Simon, Mallya, Bansal, Gupta, ICLP 2006)
- https://www.swi-prolog.org/pldoc/man?section=coinduction (SWI-Prolog `library(coinduction)`)
- https://xsb.sourceforge.net/manual1/manual1.pdf (XSB manual, SLG tabling) — PDF; the tabling
  chapter describes variant tabling, local vs. batched scheduling and well-founded semantics.

---

## 4. Four-valued logic, bilattices and fixed-point theories of truth (Belnap, Ginsberg, Fitting, Kripke, Visser)

Belnap, "A Useful Four-Valued Logic" (in Dunn & Epstein, eds., *Modern Uses of Multiple-Valued
Logic*, 1977) proposes the truth values `{⊥ (none), T, F, ⊤ (both)}` ("how a computer should
think" when told inconsistent or incomplete things). Ginsberg ("Multivalued logics: a uniform
approach to reasoning in AI", *Computational Intelligence* 4:256–316, 1988) generalised this to
**bilattices**; Fitting ("Bilattices and the Theory of Truth", *J. Phil. Logic* 1989;
"Bilattices Are Nice Things", 2002) showed that Kripke's fixed-point theory of truth lives
naturally on the bilattice FOUR, with Knaster–Tarski guaranteeing fixed points because the
truth-revision operator is monotone in the *knowledge* ordering. Kripke, "Outline of a Theory of
Truth" (*J. Philosophy* 72(19):690–716, 1975) builds partial interpretations of a truth
predicate `Tr` as pairs `(E, A)` (extension, anti-extension), evaluates sentences with Strong
Kleene logic, and defines a fixed point as `(E, A)` such that `E` = the set of sentences true in
`(ℕ, (E, A))` and `A` = those false; the least fixed point exists and is reached by transfinite
iteration from `(∅, ∅)`. Sentences with a value in the least fixed point are **grounded**; the
Liar has no value in *any* fixed point (paradoxical), while the Truth-Teller is ungrounded but
consistent (unsettled in the least fixed point, true in some fixed points and false in others).
Visser (1984) is usually credited with the four-valued (Belnap/FOUR-based) version of Kripke's
construction; *this attribution and its bibliographic details were not verified against a primary
text in this research*.

Definitions verified from Fitting 2002 (Def. 2.1–2.5, 3.1):

- A **pre-bilattice** is `⟨B, ≤t, ≤k⟩` where `≤t` (truth) and `≤k` (knowledge/information) are
  partial orders each making `B` a lattice. Meet/join under `≤t` are `∧, ∨`; under `≤k` they are
  `⊗` (consensus) and `⊕` (gullibility). Bottom/top of `≤k` are `⊥` (no information) and `⊤`
  (over-information).
- *Interlaced* bilattice: each of `∧, ∨, ⊗, ⊕` is monotone w.r.t. *both* orders.
  *Distributive* bilattice: all 12 distributive laws among the four operations hold.
- **Negation** `¬` reverses `≤t`, preserves `≤k`, `¬¬x = x`. **Conflation** `−` reverses `≤k`,
  preserves `≤t`, `−−x = x`. In FOUR: `¬T = F`, `¬F = T`, `¬⊥ = ⊥`, `¬⊤ = ⊤`; `−⊥ = ⊤`, `−⊤ = ⊥`.
  `x` is *exact* if `x = −x` (in FOUR: exactly `T` and `F`); *consistent* if `x ≤k −x`.
- **Product bilattice** `L1 ⊙ L2` on pairs `⟨for, against⟩`:
  `⟨x1,x2⟩ ≤t ⟨y1,y2⟩ iff x1 ≤ y1 and y2 ≤ x2`; `⟨x1,x2⟩ ≤k ⟨y1,y2⟩ iff x1 ≤ y1 and x2 ≤ y2`.
  FOUR = `{0,1} ⊙ {0,1}`: `⊥=⟨0,0⟩, T=⟨1,0⟩, F=⟨0,1⟩, ⊤=⟨1,1⟩`. Every distributive bilattice is
  isomorphic to such a product (Fitting §3).
- Kripke jump for a link store: let `Φ(E, A)` = (sentences/links that evaluate to true under
  Strong Kleene given `(E, A)`, those that evaluate to false). `Φ` is monotone in `≤k`
  (`(E,A) ≤k (E',A') iff E ⊆ E' and A ⊆ A'`), so by Knaster–Tarski it has a least fixed point
  `lfp(Φ)` = grounded truths. Quarantine rule for the issue: a link is *grounded* iff it has a
  value in `lfp(Φ)`; *paradoxical* iff it has no value in any fixed point (equivalently, it
  receives `⊤` in the four-valued consistent-complete evaluation; cf. the LP/glut treatment in
  SEP §4.1.2); *ungrounded-but-consistent* (truth-teller-like) iff it is unsettled in `lfp` but
  settled in some fixed point.

Sources:
- https://doi.org/10.1007/978-94-010-1161-7_2 (Belnap 1977, "A useful four-valued logic")
- https://plato.stanford.edu/entries/liar-paradox/ (SEP "Liar Paradox", §4.1 Kripke's fixed points, §4.3.5 groundedness)
- https://doi.org/10.2307/2024634 (Kripke 1975, *J. Philosophy* 72(19):690–716; DOI verified via Crossref)
- https://id144254.securedata.net/melvinfitting/bookspapers/pdf/papers/BilatticesPhiLog.pdf (author-hosted PDF whose content is Fitting, "Bilattices Are Nice Things", dated 28 Dec 2002; its bibliography gives Ginsberg 1988 as *Computational Intelligence* 4:256–316)

---

## 5. Gödel, Turing and the "small trusted kernel" (de Bruijn criterion, LCF)

Gödel's incompleteness theorems apply to any consistent, recursively axiomatised theory that
interprets enough arithmetic; the SEP entry notes that the axioms must form a decidable set and
that *checking whether a finite sequence is a derivation is decidable* (primitive recursive
arithmetic suffices to formalise the syntax). Church (1936) and Turing (1936) showed the
Entscheidungsproblem unsolvable: there is no algorithm deciding first-order validity (SEP,
"The Church–Turing Thesis", revised 2023). The practical consequence adopted by proof assistants
is the **de Bruijn criterion** (term coined by Barendregt; see Barendregt & Geuvers,
"Proof-Assistants Using Dependent Type Systems", *Handbook of Automated Reasoning*, 2001,
pp. 1149–1238): a system satisfies it when proofs are concrete objects that can be checked by a
small, independent program; trust then rests on the checker, not on the search procedures. The
LCF architecture (Milner; see Gordon, "From LCF to HOL") achieves the same by making `thm` an
abstract type whose only constructors are the inference rules. Kernel sizes reported in the
literature/project documentation (2026-12-02): HOL Light's kernel is a few hundred lines of
OCaml; Lean 4's kernel is on the order of several thousand lines of C++ (and has independent
re-implementations, e.g. Lean4Lean in Lean and `nanoda_lib` in Rust); Milawa's checker is about
1,700 lines of Lisp; figures for the Rocq (Coq) kernel vary widely by what is counted
(~20–40K lines OCaml). *These size figures come from secondary descriptions and were not
re-counted here.*

Encoding guidance for the issue:

- Separate *proof objects* (links) from the *checker*: the checker is a small total function
  `check : Store × ProofLink → {ok, fail}` with a finite rule table; everything else (search,
  merging, inference engines) is untrusted and only produces proof links.
- Decidability boundary: equality of rational/finite link structures (bisimulation) is decidable
  in `O(m log n)`; first-order entailment over unrestricted axioms is not. The core should
  therefore make *checking* decidable and leave *finding* to untrusted provers.
- Self-definition of the core as links is fine; what Gödel/Tarski forbid is a *total* internal
  truth predicate — hence the Belnap/Kripke partial truth of §4.

Sources:
- https://plato.stanford.edu/entries/goedel-incompleteness/ (SEP, "Gödel's Incompleteness Theorems")
- https://plato.stanford.edu/entries/church-turing/ (SEP, "The Church–Turing Thesis")
- https://doi.org/10.1016/b978-044450813-3/50020-5 (Barendregt & Geuvers 2001, de Bruijn criterion)
- https://arxiv.org/abs/2403.14064 (Lean4Lean: independent Lean 4 kernel formalisation)

---

## 6. Canonical serialisation and content addressing: RDF Dataset Canonicalization (RDFC-1.0), RDF 1.1 Concepts, CIDs

W3C **RDF Dataset Canonicalization (RDFC-1.0)** became a Recommendation on 2024-05-21. It
assigns deterministic blank-node identifiers (prefix `c14n`, e.g. `_:c14n0`) to any RDF dataset
so that isomorphic datasets serialise to byte-identical **canonical N-Quads**, which can then be
hashed/signed. Implementations MUST support SHA-256 (default) and SHA-384. The algorithm first
hashes each blank node by its immediate quads (Hash First Degree Quads); nodes with unique hashes
are labelled immediately in hash order; remaining nodes are disambiguated by Hash N-Degree Quads,
which explores permutations of related blank nodes and chooses the lexicographically least
path. Because the permutation step is exponential on adversarial "poison" graphs, the spec
requires implementations to offer limits (iteration/time) and abort. RDF 1.1 Concepts (Rec
2014-02-25) defines graph isomorphism as the existence of a bijection `M` on nodes that maps
blank nodes to blank nodes, is the identity on IRIs and literals, and maps triples to triples;
datasets = one default graph plus named graphs (names are IRIs or blank nodes); Skolem IRIs may
replace blank nodes. IPFS **CIDs** are self-describing: `<cid-version><multicodec><multihash>`,
where multihash = `<hash-fn-code><digest-length><digest>`; CIDv1 is typically base32 (`b…`)
with `dag-cbor` or `raw` codec.

Algorithm details (RDFC-1.0, normative):

- **Hash First Degree Quads(n)**: for every quad mentioning blank node `n`, serialise it in
  canonical N-Quads form replacing `n` by `_:a` and every other blank node by `_:z`; sort the
  strings by Unicode code point, concatenate, hash; return lowercase hex.
- **Hash Related Blank Node(related, quad, issuer, position)**: input string = position
  (`s`, `o`, or `g`) + (if position ≠ `g`) `<predicate IRI>` + either `_:<canonical or temp id>`
  if `related` already has an identifier, else its first-degree hash; hash the result.
- **Hash N-Degree Quads(n, issuer)**: build `H_n` mapping related-hash → set of related blank
  nodes; for each key in code-point order, for each permutation of the related nodes build a
  path string (`_:<id>` for already-issued nodes, otherwise recurse and append `<hash>`), keep
  the code-point-least path and its issuer; final hash = hash(concatenation of
  `related-hash + chosen path` over keys); returns `(hash, issuer)`.
- **Canonical N-Quads**: one quad per line terminated by a single LF, lines sorted by code
  point, `\u`/`\U` escapes with uppercase HEX digits, lowercase `\u` prefix.
- Mapping to duplet links: a link `(id: s t)` with content-addressed ids is already blank-node
  free; RDFC-1.0 is needed only for (a) interop hashing of imported RDF with blank nodes, and
  (b) as a reference design: RDFC's first-degree hash is the "hash of children" step and the
  N-degree permutation search is replaced, for links, by the bisimulation contraction of §2
  (polynomial), because link identity is structural rather than label-based.

Sources:
- https://www.w3.org/TR/rdf-canon/ (RDFC-1.0, W3C Recommendation 2024-05-21)
- https://www.w3.org/TR/rdf11-concepts/ (RDF 1.1 Concepts and Abstract Syntax, Rec 2014-02-25; §3.6 graph isomorphism, §3.5 Skolemisation, §4 datasets)
- https://github.com/multiformats/cid (CID specification: version, multicodec, multihash) — pinned 2026-12-02

---

## 7. OWL 2 structural specification, punning, imports, OWL 2 RL rules and RDFS entailment

OWL 2 (W3C Recommendation 2012-12-11, "Structural Specification and Functional-Style Syntax")
defines ontologies as sets of **axioms** over **entities** (classes, object/data properties,
individuals, datatypes, annotation properties) and **class expressions**. §5.9 ("Metamodeling")
explicitly permits **punning**: "An IRI I can be used in an OWL 2 ontology to refer to more than
one type of entity"; the different uses are "interpreted independently" (so `ex:Eagle` may be
both a class and an individual, as required for a self-defining meta-ontology). §3.4 defines
`Import(IRI)`, the *imports closure* as the transitive closure of "directly imports", and the
*axiom closure* as the union of all axioms in the closure. `owl:Thing` denotes the set of all
individuals and `owl:Nothing` the empty set (§5.1). OWL 2 RL is a profile whose semantics can be
implemented by a fixed set of first-order rules over RDF triples (OWL 2 Profiles, §4.3,
Tables 4–9); Theorem PR1 states that for RL ontologies, rule-based materialisation agrees with the
Direct Semantics. RDF 1.1 Semantics gives the RDFS entailment patterns `rdfs1`–`rdfs13`.

Structural grammar fragments (functional syntax, OWL 2 SS §8–§9), suitable as link templates:

```
ObjectIntersectionOf := 'ObjectIntersectionOf' '(' ClassExpression ClassExpression { ClassExpression } ')'
ObjectUnionOf        := 'ObjectUnionOf' '(' ClassExpression ClassExpression { ClassExpression } ')'
ObjectComplementOf   := 'ObjectComplementOf' '(' ClassExpression ')'
ObjectOneOf          := 'ObjectOneOf' '(' Individual { Individual } ')'
ObjectSomeValuesFrom := 'ObjectSomeValuesFrom' '(' ObjectPropertyExpression ClassExpression ')'
ObjectAllValuesFrom  := 'ObjectAllValuesFrom' '(' ObjectPropertyExpression ClassExpression ')'
ObjectHasValue       := 'ObjectHasValue' '(' ObjectPropertyExpression Individual ')'
ObjectHasSelf        := 'ObjectHasSelf' '(' ObjectPropertyExpression ')'
SubClassOf           := 'SubClassOf' '(' axiomAnnotations subClassExpression superClassExpression ')'
EquivalentClasses    := 'EquivalentClasses' '(' axiomAnnotations ClassExpression ClassExpression { ClassExpression } ')'
DisjointClasses      := 'DisjointClasses' '(' axiomAnnotations ClassExpression ClassExpression { ClassExpression } ')'
InverseObjectProperties := 'InverseObjectProperties' '(' axiomAnnotations ObjectPropertyExpression ObjectPropertyExpression ')'
ObjectPropertyDomain := 'ObjectPropertyDomain' '(' axiomAnnotations ObjectPropertyExpression ClassExpression ')'
ObjectPropertyRange  := 'ObjectPropertyRange' '(' axiomAnnotations ObjectPropertyExpression ClassExpression ')'
```

OWL 2 RL rules (exact names/patterns from OWL 2 Profiles §4.3; `T(s,p,o)` = triple):

| Rule | If | Then |
|---|---|---|
| eq-ref | T(s,p,o) | T(s, owl:sameAs, s), T(p, owl:sameAs, p), T(o, owl:sameAs, o) |
| eq-sym | T(x, owl:sameAs, y) | T(y, owl:sameAs, x) |
| eq-trans | T(x, sameAs, y), T(y, sameAs, z) | T(x, sameAs, z) |
| eq-rep-s | T(s, sameAs, s'), T(s,p,o) | T(s',p,o) (likewise eq-rep-p, eq-rep-o) |
| prp-dom | T(p, rdfs:domain, c), T(x,p,y) | T(x, rdf:type, c) |
| prp-rng | T(p, rdfs:range, c), T(x,p,y) | T(y, rdf:type, c) |
| prp-symp | T(p, rdf:type, owl:SymmetricProperty), T(x,p,y) | T(y,p,x) |
| prp-trp | T(p, rdf:type, owl:TransitiveProperty), T(x,p,y), T(y,p,z) | T(x,p,z) |
| prp-spo1 | T(p1, rdfs:subPropertyOf, p2), T(x,p1,y) | T(x,p2,y) |
| prp-inv1 | T(p1, owl:inverseOf, p2), T(x,p1,y) | T(y,p2,x) |
| cls-int1 | T(c, owl:intersectionOf, x), LIST[x, c1..cn], T(y, type, c1) … T(y, type, cn) | T(y, type, c) |
| cls-int2 | T(c, owl:intersectionOf, x), LIST[x, c1..cn], T(y, type, c) | T(y, type, ci) for each i |
| cls-uni | T(c, owl:unionOf, x), LIST[x, c1..cn], T(y, type, ci) | T(y, type, c) |
| cls-svf1 | T(x, owl:someValuesFrom, y), T(x, owl:onProperty, p), T(u,p,v), T(v, type, y) | T(u, type, x) |
| cls-avf | T(x, owl:allValuesFrom, y), T(x, owl:onProperty, p), T(u, type, x), T(u,p,v) | T(v, type, y) |
| cls-com | T(c1, owl:complementOf, c2), T(x, type, c1), T(x, type, c2) | false |
| cls-nothing2 | T(x, type, owl:Nothing) | false |
| cax-sco | T(c1, rdfs:subClassOf, c2), T(x, type, c1) | T(x, type, c2) |
| cax-eqc1 | T(c1, owl:equivalentClass, c2), T(x, type, c1) | T(x, type, c2) |
| cax-dw | T(c1, owl:disjointWith, c2), T(x, type, c1), T(x, type, c2) | false |
| scm-sco | T(c1, subClassOf, c2), T(c2, subClassOf, c3) | T(c1, subClassOf, c3) |
| scm-eqc1 | T(c1, equivalentClass, c2) | T(c1, subClassOf, c2), T(c2, subClassOf, c1) |
| scm-dom1 | T(p, domain, c1), T(c1, subClassOf, c2) | T(p, domain, c2) |
| scm-rng1 | T(p, range, c1), T(c1, subClassOf, c2) | T(p, range, c2) |
| scm-svf1 | T(c1, someValuesFrom, y1), T(c1, onProperty, p), T(c2, someValuesFrom, y2), T(c2, onProperty, p), T(y1, subClassOf, y2) | T(c1, subClassOf, c2) |

(Note: there is no rule named "cax-dc1" in OWL 2 RL; the disjointness rule is `cax-dw`, and
`cax-adc` handles `owl:AllDisjointClasses`.)

RDFS entailment patterns (RDF 1.1 Semantics §9.2.1): `rdfs2` (domain), `rdfs3` (range),
`rdfs5` (subPropertyOf transitivity), `rdfs7` (subPropertyOf application), `rdfs9`
(subClassOf application), `rdfs11` (subClassOf transitivity), plus `rdfs1,4a,4b,6,8,10,12,13`
for literals/Resource/Class/Datatype axioms. The patterns are safe Datalog rules and can be
stored as link templates; `scm-*` rules are the schema-level closure the issue's "self-defining"
layer needs.

Sources:
- https://www.w3.org/TR/owl2-syntax/ (OWL 2 Structural Specification and Functional-Style Syntax, Rec 2012-12-11; §3.4 imports, §5.1, §5.9 metamodeling/punning, §8–§9 grammar)
- https://www.w3.org/TR/owl2-profiles/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules (OWL 2 Profiles §4.3, RL rule tables and Theorem PR1)
- https://www.w3.org/TR/rdf11-mt/#rdfs-entailment (RDF 1.1 Semantics, RDFS entailment patterns)

---

## 8. ZFC axioms as data (Zermelo–Fraenkel with Choice)

The SEP supplement "Zermelo-Fraenkel Set Theory (ZF)" (Joan Bagaria) lists the axioms in the
first-order language with `∈` only. ZF = Extensionality, Null Set, Pairs, Power Set, Unions,
Infinity, Separation (schema), Replacement (schema), Regularity (Foundation); ZFC adds Choice.
For the issue, each axiom becomes a link-encoded formula (a term graph over the connectives), and
the two schemata are *rule templates* with a formula parameter `φ`. Replacing Regularity by AFA
(§1) yields ZFA; the core should store both and let an ontology choose which foundation axiom
it imports.

Axioms (as given in the SEP supplement, lightly normalised):

- Extensionality: `∀x ∀y [ ∀z (z ∈ x ↔ z ∈ y) → x = y ]`
- Null Set: `∃x ¬∃y (y ∈ x)`
- Pairs: `∀x ∀y ∃z ∀w ( w ∈ z ↔ (w = x ∨ w = y) )`
- Power Set: `∀x ∃y ∀z ( z ∈ y ↔ ∀w (w ∈ z → w ∈ x) )`
- Unions: `∀x ∃y ∀z ( z ∈ y ↔ ∃w (w ∈ x ∧ z ∈ w) )`
- Infinity: `∃x [ ∅ ∈ x ∧ ∀y (y ∈ x → y ∪ {y} ∈ x) ]`
- Separation (schema, for each `φ(z, p₁..pₙ)` not containing `y` free):
  `∀p₁…∀pₙ ∀x ∃y ∀z ( z ∈ y ↔ (z ∈ x ∧ φ) )`
- Replacement (schema, for each `φ(x, y, p₁..pₙ)`):
  `∀p₁…∀pₙ [ ∀x ∃!y φ → ∀a ∃b ∀y ( y ∈ b ↔ ∃x (x ∈ a ∧ φ) ) ]`
- Regularity (Foundation): `∀x [ x ≠ ∅ → ∃y (y ∈ x ∧ y ∩ x = ∅) ]`
- Choice (ZFC; SEP "The Axiom of Choice"): every set of non-empty pairwise disjoint sets has a
  choice set; equivalently every family of non-empty sets has a choice function
  `∀X [ ∅ ∉ X → ∃f : X → ⋃X, ∀A ∈ X (f(A) ∈ A) ]`.

Sources:
- https://plato.stanford.edu/entries/set-theory/ZF.html (SEP supplement, ZF axioms)
- https://plato.stanford.edu/entries/axiom-choice/ (SEP, "The Axiom of Choice")

---

## 9. Dependent type theory as link data: Martin-Löf type theory, Pure Type Systems, `Type : Type`

Martin-Löf's intuitionistic type theory (SEP, "Intuitionistic Type Theory", 2016, rev.
2024-09-23) has four judgement forms — `A type`, `A = B type`, `a : A`, `a = b : A` — under a
context `Γ`, and type formers Π, Σ, +, identity `Id`, finite types, ℕ, W-types and universes.
The original 1971 theory had a single universe with `Type : Type` and was shown inconsistent
by Girard's paradox (a type-theoretic Burali-Forti); the fix is a predicative cumulative
hierarchy `U₀ : U₁ : U₂ : …`. Barendregt's "Lambda calculi with types" (*Handbook of Logic in
Computer Science* vol. 2, 1992, pp. 117–309) presents **Pure Type Systems** (PTS, after Berardi
and Terlouw): a specification `(S, A, R)` of sorts, axioms `s₁ : s₂` and rules `(s₁, s₂, s₃)`
governing Π-formation; the λ-cube's eight systems and the inconsistent `λ*` (`* : *`) are all
PTSs. Agda documents `--type-in-type` as "Ignore universe levels (this makes Agda inconsistent)"
and `--safe` rejects such pragmas; this is the exact model for the issue's "unrestricted mode
vs. safe mode" split.

Rules to encode as links (MLTT, SEP presentation):

- Π-formation: `Γ ⊢ A type`, `Γ, x:A ⊢ B type` ⟹ `Γ ⊢ (Πx:A) B type`.
- Π-introduction: `Γ, x:A ⊢ b : B` ⟹ `Γ ⊢ λx.b : (Πx:A) B`.
- Π-elimination: `Γ ⊢ f : (Πx:A) B`, `Γ ⊢ a : A` ⟹ `Γ ⊢ f a : B[a/x]`.
- Π-β: `(λx.b) a = b[a/x] : B[a/x]`; optional η: `f = λx. f x`.
- Σ: pairs `(a, b) : (Σx:A) B` with projections (or the eliminator `E`).
- Identity: `I(A, a, a')` with constructor `r : I(A, a, a)` and eliminator `J` (path induction).
- Universe `U` closed under the type formers; `A : U ⟹ A type` (Russell style) or via `El`.
- PTS: `(S, A, R)`. Axiom `(s₁ : s₂) ∈ A` gives `⊢ s₁ : s₂`. Rule `(s₁, s₂, s₃) ∈ R` gives
  `Γ ⊢ A : s₁`, `Γ, x:A ⊢ B : s₂` ⟹ `Γ ⊢ Πx:A.B : s₃`. Plus start, weakening, application,
  abstraction and conversion (β). `λ*`: `S = {*}`, `A = {* : *}`, `R = {(*, *, *)}` —
  inconsistent (every type inhabited) but still has decidable type checking only up to
  non-termination.
- Design consequence: representing both a universe hierarchy *and* an explicit "unsafe"
  `Type : Type` link lets the meta-ontology be self-describing (the issue's "unrestricted" goal)
  while the Belnap quarantine (§4) and the checker (§5) keep contradictions local.

Sources:
- https://plato.stanford.edu/entries/type-theory-intuitionistic/ (SEP, "Intuitionistic Type Theory"; judgement forms, rules, universes, Girard's paradox)
- https://agda.readthedocs.io/en/latest/language/universe-levels.html and https://agda.readthedocs.io/en/latest/tools/command-line-options.html (`--type-in-type`, `--omega-in-omega`, `--safe`)
- https://doi.org/10.1093/oso/9780198537618.003.0002 (Barendregt, "Lambda Calculi with Types", *Handbook of Logic in Computer Science* vol. 2, 1992; DOI verified via Crossref, which lists pp. 118–310 whereas the chapter is commonly cited as pp. 117–309)

---

## 10. Associative model of data and Links Theory (Williams; doublets)

Simon Guy Williams (Lazy Software Ltd.) proposed the **Associative Model of Data** (*The
Associative Model of Data*, 2000; US patent 6,735,593): a database consists of **items**
(independent things, with identity and names) and **links** (associations of the form
`source – verb – target`), where a link may itself be the source or target of another link;
verbs are items. The link-foundation "Links Theory" (konard, Habr) refines this to **doublet
links**: a network `λ : L → L × L` assigning to every link a source and a target that are
themselves links (no separate item type); a "vertex" or point is a self-referential link
`(a: a a)`. The issue's `(id: source target)` is exactly a doublet link, and the AMD "verb" is
recovered by nesting: `(r: (s: subj verb) obj)` or by a typed-link convention. Content-addressed
ids (issue requirement) differ from AMD and Doublets, which use surrogate numeric ids.

Definitions:

- AMD: `Item(id, name)`; `Link(id, source, verb, target)` where each of `source`, `verb`,
  `target` is an item *or a link*. Chapter/claim detail of the patent not re-read here.
- Doublet links: set `L`; functions `src, tgt : L → L`; `λ(l) = (src(l), tgt(l))`. Point:
  `src(l) = tgt(l) = l`. Any directed multigraph embeds by mapping vertices to points and edges
  to links between points. Equality of circular structures is bisimulation on `(L, src, tgt)`
  with *two labelled successor functions* (cf. §1, §2) — this is a deterministic 2-successor
  system, so Hopcroft-style `O(n log n)` minimisation applies directly.

Sources:
- https://patents.google.com/patent/US6735593B1/en (Williams, "Systems and methods for storing data", US 6,735,593)
- https://habr.com/en/articles/895896/ ("The Links Theory 0.0.2", English) and https://habr.com/en/articles/804617/ ("Deep Links Theory 0.0.1", Russian) — titles verified 2026-12-02
- https://github.com/linksplatform/Documentation (LinksPlatform / Doublets documentation) — pinned 2026-12-02

---

## 11. Ontology merging with provenance: PROMPT, SKOS mapping properties, PROV-O, RDF datasets

Noy & Musen's **PROMPT** (AAAI 2000, pp. 450–455) is the classic semi-automatic merge/align
algorithm: generate initial match suggestions from lexical similarity of names, let the user
pick an operation (merge classes, merge slots, copy, …), execute it, compute conflicts (name
conflicts, dangling references, redundancy in the class hierarchy, slot-value restriction
violations) and new suggestions from the structure around the just-merged frames, iterate.
Anchor-PROMPT adds structural similarity along paths between user-supplied anchors. In W3C
vocabularies, **SKOS** (Rec 2009-08-18) supplies the mapping relations and label constraints
needed for lossless multi-vocabulary merges, and **PROV-O** (Rec 2013-04-30) supplies the
provenance vocabulary (`prov:Entity`, `prov:Activity`, `prov:Agent`, `prov:wasDerivedFrom`,
`prov:wasGeneratedBy`, `prov:wasAttributedTo`, `prov:used`). RDF 1.1 datasets (TriG) give a
standard way to keep each source ontology in its own named graph so that merged assertions can
be traced to their origin graph.

SKOS integrity/semantic conditions (SKOS Reference §5, §10):

- S13: `skos:prefLabel`, `skos:altLabel`, `skos:hiddenLabel` are pairwise disjoint on a
  resource.
- S14: a resource has at most one `skos:prefLabel` per language tag.
- S42/S44/S45: `skos:exactMatch` is symmetric and transitive; `skos:closeMatch` is symmetric;
  `skos:broadMatch ⊑ skos:broader`, `skos:narrowMatch ⊑ skos:narrower`,
  `skos:relatedMatch ⊑ skos:related`.
- S46: `skos:exactMatch` is disjoint with `skos:broadMatch` and `skos:relatedMatch`.
- Merge recipe for the issue: never rewrite source links; add *mapping links*
  (`exactMatch`/`closeMatch`/`broadMatch`) between canonical hashes, each carrying a PROV
  activity link (`(m: (src: a b) provenance)`), and let the bisimulation quotient of §2 treat
  `exactMatch` as an equivalence to be *optionally* collapsed (view), not destructively applied.

Sources:
- https://aaai.org/papers/00450-aaai00-069-prompt-algorithm-and-tool-for-automated-ontology-merging-and-alignment/ (Noy & Musen, PROMPT, AAAI 2000) — *page URL form as of 2026-12-02*
- https://www.w3.org/TR/skos-reference/ (SKOS Simple Knowledge Organization System Reference, Rec 2009-08-18)
- https://www.w3.org/TR/prov-o/ (PROV-O: The PROV Ontology, Rec 2013-04-30)

---

## 12. Lossless multilingual labels: BCP 47 language tags and Wikidata labelling practice

**BCP 47** = RFC 5646 "Tags for Identifying Languages" (2009) + RFC 4647 "Matching of Language
Tags" (2006). A tag is `language[-script][-region][-variant]*[-extension]*[-privateuse]`, e.g.
`en`, `zh-Hant-TW`, `sr-Latn`, with case-insensitive matching (conventionally lowercase
language, titlecase script, uppercase region) and well-formedness vs. validity defined
separately; RDF 1.1 language-tagged literals require well-formed BCP 47 tags and compare them
case-insensitively. **Wikidata** separates identity from naming: every item has an opaque
`Q`-id (e.g. `Q42`) and properties have `P`-ids; labels, descriptions and aliases are
per-language strings. Help:Label states that multiple items can share the same label, but no
two items may have both the same label and the same description in the same language; Wikidata
also supports a `mul` ("multiple languages") default label used as a fallback (introduction date
not verified here). This
is the model the issue needs: labels are *links attached to* a content-addressed id, never part
of the id, so renaming or adding a language is lossless and non-destructive.

Encoding rules:

- `(label: (concept lang) "string")` where `lang` is itself a link whose canonical name is the
  BCP 47 tag in canonical case; at most one *preferred* label per `(concept, lang)` (SKOS S14),
  unlimited alternative labels.
- Language-tag matching (RFC 4647): *basic filtering* = prefix match on subtags (`de` matches
  `de-CH`); *lookup* = progressively truncate the requested tag until a label exists
  (`zh-Hant-TW → zh-Hant → zh → mul`).
- Store the raw string as written (NFC normalisation only if declared), so round-trips are
  byte-exact; comparisons for de-duplication may use case-insensitive tags but must not
  rewrite the stored value.

Sources:
- https://www.rfc-editor.org/info/bcp47/ (BCP 47: RFC 5646 and RFC 4647)
- https://www.w3.org/TR/rdf11-concepts/#section-Graph-Literal (RDF 1.1 Concepts §3.3, language-tagged strings)
- https://www.wikidata.org/wiki/Help:Label (Wikidata Help:Label) — pinned 2026-12-02

---

## 13. Rust / JavaScript ecosystem components (versions pinned 2026-12-02)

Registry metadata was read from the crates.io and npm registry JSON APIs on 2026-12-02; all
version numbers below are "latest at that date".

- Hashing: `sha2` 0.11.3 (RustCrypto; SHA-256/384 as required by RDFC-1.0), `blake3` 1.8.9
  (fast tree hash; not in RDFC-1.0's MUST list, so use only for internal content addressing,
  never for interop canonical hashes).
- Graph algorithms: `petgraph` 0.8.3 provides SCC (Tarjan/Kosaraju), topological sort and VF2
  `subgraph_isomorphisms_iter`; it does **not** ship partition refinement/bisimulation.
  `merc_reduction` 3.0.0 implements strong and branching bisimulation via signature refinement
  (BSL-1.0 licence) and is the closest off-the-shelf Rust bisimulation implementation found;
  for the issue a dedicated Paige–Tarjan / Dovier–Piazza–Policriti implementation on the
  2-successor link graph (§2, §10) is small enough to write directly and is recommended.
- Link-foundation crates/packages: `links-notation` 0.32.0 (Rust) and `links-notation` 0.32.0
  (npm, Unlicense) parse/print the `(id: source target)` notation; `doublets` 0.21.0 (Rust) and
  `doublets-web` 0.1.3 (npm) provide the doublet-link store. These match the issue's required
  wire format for conformance tests across Rust and JS.
- WebAssembly bridge: `wasm-bindgen` 0.2.130 and `wasm-pack` (official docs
  rustwasm.github.io/wasm-pack) allow a single Rust core to be exercised by the JS
  conformance suite, which is the simplest way to guarantee bit-identical canonical hashes in
  both languages.
- Datalog/rule engines for OWL 2 RL / RDFS materialisation: Soufflé (C++ compiler for Datalog,
  official docs souffle-lang.github.io) is the reference-quality engine; it can run the §7
  rules unchanged. (No Rust-native Datalog engine was evaluated in this pass.)

Not verified: licences of `sha2`, `blake3`, `petgraph`, `wasm-bindgen` were not re-read from the
registry (they are commonly MIT/Apache-2.0 dual-licensed, but confirm before vendoring).

Sources:
- https://crates.io/crates/petgraph , https://crates.io/crates/merc_reduction , https://crates.io/crates/links-notation , https://crates.io/crates/doublets , https://crates.io/crates/sha2 , https://crates.io/crates/blake3 , https://crates.io/crates/wasm-bindgen
- https://www.npmjs.com/package/links-notation , https://www.npmjs.com/package/doublets-web
- https://rustwasm.github.io/docs/wasm-pack/ and https://souffle-lang.github.io/
