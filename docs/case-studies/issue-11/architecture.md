# Trust kernel architecture (issue #11)

This document specifies the frozen kernel shipped in `src/kernel/`, the data
conventions that every `.lino` network under `networks/` follows, and the
three hosts (Rust CLI, WASM module, Node runner) that embed it. It is the
normative reference for anyone porting the kernel to another runtime: a port
is correct when it passes `networks/conformance/` and produces byte-identical
JSON responses for the parity battery in `js/parity.mjs`.

## 1. Frozen surface

The kernel hardcodes exactly four capabilities. Everything else is data.

| Capability | Module | What is fixed |
|------------|--------|---------------|
| duplet storage and indexing | `network.rs` | `Fact { duplet, context, serial }`; indexes by id, source, target and head |
| associative pattern matching | `pattern.rs`, `rules.rs` | unification with `$`-variables; conjunctive joins; semi-naive forward chaining with bounds |
| cycle-safe bisimulation and canonical normalisation | `bisimulation.rs` | partition refinement; stable colours; sha256 network hash; equivalence proofs |
| context-relative evaluation | `prover.rs` | evidence for/against a goal within chosen contexts; Belnap FOUR |

Libraries over the kernel (no theory knowledge, policy comes from data):
`merge.rs`, `rewrite.rs`, `conformance.rs`, `api.rs`. The reserved vocabulary
the kernel reacts to is `rule`, `and`, `not`, `pattern`, `lexicon`,
`exclusive`, `functional`, `provenance`, `isolated`, `conflict`, the variable
prefix `$`, and the conformance directives `case`, `given`, `include`,
`bounds`, `expect`. All of these are declared as duplets in
`networks/kernel/bootstrap.lino` or `networks/semantics/operational.lino`, so
the kernel's own vocabulary is part of the ontology it stores.

## 2. Terms and duplets

```
Term    ::= Name | Pair(Term, Term) | Link(Duplet)
Duplet  ::= { id: Term, source: Term, target: Term }
```

- A **name** is a UTF-8 string without whitespace or parentheses. Dotted
  names are the namespace convention (`owl.Class`, `theories.zfc.zfc.choice`).
  There are no numeric identifiers; `Fact.serial` is an insertion ordinal
  used only for semi-naive deltas and is never serialised.
- Lists are **left-nested**: `(a b c)` is `((a b) c)`. The leftmost leaf is
  the **head** (`(and p q)` has head `and`). This makes every n-ary relation
  a link of links and keeps unification structural.
- `id: v` denotes the point `(id: v v)`; `id: a b c` denotes
  `(id: a (b c))` (source, then the rest as one left-nested target).
- An **anonymous** duplet is a pair whose id *is* its own structure: the
  pair `(a b)` is stored as `((a b): a b)`. Indentation in lino produces such
  pairs (`(parent child)`), and so do premises such as `(in $x $y)`. They are
  indexed by head; `Duplet::is_anonymous` identifies them.
- The **typing idiom** is a self-loop: `x: t x`. `types_of(x)` returns every
  `t` so declared, giving multiple inheritance without any special facts.

### Parsing conventions (links-notation 0.13)

- No comment syntax exists; blank lines between statements are stripped by
  the kernel before parsing because the parser rejects them.
- Colons are not permitted inside references, hence `owl.Class`, not
  `owl:Class`.
- Compound ids (`(a b): c d`) are not supported by the parser; use a name.
- Both the `id: source target` form and indented nesting are supported; all
  shipped data prefers them over parentheses.

## 3. Network and indexes

`Network` stores facts in insertion order with four `BTreeMap` indexes:
`by_id`, `by_source`, `by_target`, `by_head`. Each fact carries its
**context** (the name of the file or `name=path` spec it came from, dotted
for directories: `theories.zfc`). `Network::from_lino(context, text)` and
`Network::load(specs)` build it; `to_lino()` and `to_sorted_lino()` serialise
it in insertion and canonical order respectively.

## 4. Pattern matching and rules

- `unify(pattern, term, subst)` binds `$x` variables consistently; a bound
  variable must match exactly on reuse.
- `Network::matches` picks the most selective index from whichever position
  of the pattern is ground, then unifies candidates. `query` joins a list of
  patterns through shared variables; `query_since` restricts one pattern to
  facts with `serial >= since` (semi-naive delta).
- **Rule shape (data):**

  ```
  r: rule r
  r: (premises) (conclusions)
  ```

  Premises are `(and p q)` (left-nested, so `(and (and p q) r)` for three),
  `(not p)` (stratified negation on the current fact set), a typing premise
  `($x: $t $x)`, a mentioned link `($s: $p $o)` or an anonymous pair
  `($p $x)`. Conclusions use the same shapes; `demand` facts drive
  demand-driven rules (used by the dependent type theory encoding).
- **Engine.** `derive(network, bounds)` runs semi-naive forward chaining: each
  round applies every rule to the delta, instantiates conclusions, drops
  terms deeper than `max_depth` (counted in `truncated`), stops at a fixed
  point or at `max_facts`/`max_rounds`, and records for every derived fact
  the rule and premises that produced it (`Derivation::explain`).
  Default bounds: `max_facts 10000`, `max_rounds 64`, `max_depth 16`.
- `Derivation.stop` is `fixed-point` or `bound`.

## 5. Bisimulation and canonical hashing

- `Partition::new(network, mode)` colours every term; `refine()` iterates
  until the colouring is stable, which yields the coarsest bisimulation
  (Kanellakis–Smolka style refinement). In `structural` mode names are
  ignored and only shape matters; in `named` mode a term's name is part of
  its initial colour.
- `network_hash()` is sha256 over the sorted multiset of stable colours, so
  the hash is invariant under file order, context names (structural mode) and
  renaming (structural mode). `canonical` returns the normal form.
- `prove_equivalent(a, b, mode)` returns `Proof { verdict: proven | refuted,
  reason, trace }`, where `trace` lists each refinement round's colour pairs.

## 6. Evaluation

- `evaluate(network, goal, bounds)` derives to the fixed point, then collects
  evidence **for** the goal (the goal is asserted or derived) and **against**
  it (`(not goal)` asserted or derived, or a `conflict` fact names it).
- Value: `true` (for only), `false` (against only), `both`, `neither`.
- `evaluate_in(network, goal, contexts, bounds)` first restricts the network
  to facts whose context is in `contexts` (prefix match on dotted names),
  which is how a theory's truth is kept relative to that theory.
- `prove(network, goal, bounds)` reports `proven`, `refuted` or `unknown`
  with reasons `derived`, `negation-derived`, `both`,
  `not-derivable-within-axioms` (fixed point reached without evidence) or
  `resource-bound` (a bound stopped the derivation).

## 7. Merge

`merge(inputs: [(context, Network)], policy: &Network) -> Merged`.

1. Read `exclusive: a b` and `functional: p` from the policy network.
2. Walk inputs in order. A fact whose id is `a` when some earlier input
   already contributed `b` (or vice versa) for an `exclusive` pair, or a
   second `(x: p y)` for a `functional` `p`, is **isolated**: it is stored
   under `context.id` (`theories.afa.afa.anti-foundation`) and the records
   `isolated: (fact) context` and `conflict: (left) (right)` are added.
3. Every kept fact gets `provenance: (fact) context`.

The output is deterministic (inputs in given order, facts in insertion
order). Nothing about ZFC or AFA is known to the code; the pairs come from
`networks/policies/merge.lino`.

## 8. Lexicons and rewriting

- A lexicon is `base: lexicon base` plus entries `base.key: word concept`.
  Entry ids are namespaced by base so several lexicons coexist; the
  `label` pattern type checks the shape.
- `render(network, lexicon, base)` renames every name that has an entry to
  its word (variables are left alone). `check` renders back with the
  inverse lexicon and compares structural hashes.
- `lossless`: round-trip identity and no two concepts mapped to the same
  word (`ambiguous` lists any). `complete`: no non-variable name lacks an
  entry (`missing` lists any). `renamed` counts applied substitutions.

## 9. Conformance corpus format

```
case: name
  include: kernel.bootstrap
  include: theories.zfc
  given: ctx
    a: b a
  bounds: 200 8 4
  expect: (query args) expected-value
```

- `include` names a network loaded from the base (`-n networks`), by dotted
  context. `given` adds inline facts under a context. `bounds` sets facts,
  rounds and depth for the case.
- Query vocabulary: `bound`, `conforms`, `contains`, `count`, `derived`,
  `equivalent`, `fixed-point`, `hash`, `is-a`, `lossless`, `merge-conflicts`,
  `merge-contains`, `missing`, `none`, `prove`, `reason`, `render`,
  `same-shape`, `stop`, `supertypes`, `truncated`, `value`, `value-in`.
- A result is a lino term rendered to text and compared with the expected
  text; lists are compared as sorted lists where the query is set-valued
  (`supertypes`, `missing`).

## 10. JSON API

One entry point: `run_json(&str) -> String` (also `run_value`). Every request
is `{ "command": ..., ...args }`; every response contains `ok`. Network
arguments accept a lino string or `[{ "name", "text" }]`. Bounds are
`max_facts`, `max_rounds`, `max_depth`. `api` is `"1"`.

| command | arguments | response fields |
|---------|-----------|-----------------|
| `version` | — | `api`, `kernel`, `host` |
| `normalize` | `network` | `lino`, `sorted`, `facts` |
| `hash` | `network`, `mode` | `hash`, `mode`, `classes`, `rounds`, `canonical` |
| `equivalent` | `network`, `a`, `b`, `mode` | `verdict`, `reason`, `trace` |
| `bisimilar` | `a`, `b` (networks) | `verdict`, `reason`, `trace` |
| `prove` | `network`, `goal`, bounds | `verdict`, `reason`, `trace` |
| `value` | `network`, `goal`, `contexts`, bounds | `value`, `for`, `against`, `derived`, `stop` |
| `derive` | `network`, bounds | `derived`, `rounds`, `stop`, `lino` |
| `merge` | `inputs`, `policy` | `lino`, `facts`, `conflicts[{kind,left,left_context,right,right_context}]`, `isolated[{fact,context}]` |
| `render` | `network`, `lexicon`, `base` | `lino`, `lossless`, `complete`, `renamed`, `missing`, `ambiguous`, `structural_hash`, `source_hash`, `rendered_hash`, `entries` |
| `conformance` | `name`, `suite`, `base` | `all_passed`, `passed`, `failed`, `summary`, `cases` |

Errors are responses, never panics: `{ "ok": false, "error": "..." }`.
`KERNEL_VERSION` (`1.0.0`) is a constant in `api.rs`; `host` is the
embedding crate's version and is the only field allowed to differ between
runtimes.

## 11. Hosts

### Rust CLI

`meta-ontology kernel <version|merge|prove|value|equivalent|hash|normalize|derive|render|conformance|api>`.
Network specs: a file (context = file stem), a directory (context = dotted
relative path), or `name=path`. `--json` prints the raw API response. Exit
codes: `2` when a goal is not proven or a rendering is not lossless/complete,
`1` on errors or failed conformance, `0` otherwise. `kernel api` reads one
JSON request per stdin line and writes one response per line.

### WASM module (`wasm/`)

The crate compiles `src/kernel/mod.rs` by path (`#[path]`), so there is one
source of truth. Target `wasm32-unknown-unknown`, no binding generator, zero
imports. ABI:

```
kernel_alloc(len: u32) -> ptr
kernel_run_json(ptr: u32, len: u32) -> out_ptr   // [u32 LE length][utf-8 json]
kernel_free_result(out_ptr: u32)
```

### Node runner (`js/`)

- `kernel.mjs`: `loadKernel(path?)` instantiates the module and exposes
  `runJson(text)` / `run(object)`.
- `networks.mjs`: the same spec rules as the CLI (`file`, `dir`, `name=path`).
- `conformance.mjs`: runs every suite with the base network and exits 1 on
  failure.
- `parity.mjs`: a battery of 25 requests covering every command and every
  suite, sent to both `meta-ontology kernel api` and the WASM module;
  responses must be identical apart from `host`.
- `test/kernel.test.mjs`: `node:test` cases for version, hash constant,
  rendering, merge, paradoxes, error handling and the whole corpus.

CI job "Kernel Parity (Rust/WASM/JS)" runs clippy for the WASM crate, builds
the module, runs the Node tests, the Node conformance run and the parity
check on every push.

## 12. Porting checklist

1. Implement §2–§6 exactly (left nesting, typing idiom, bounds, Belnap
   values, refinement, sha256 of sorted colours).
2. Implement §7–§8 as libraries over the kernel.
3. Implement the JSON API of §10 with the same field names.
4. Run `networks/conformance/` with `networks/` as the base: every case must
   pass.
5. Run the parity battery against `meta-ontology kernel api`: zero
   differences apart from `host`.
