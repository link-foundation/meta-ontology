# Trust kernel architecture (issue #11)

This document specifies the frozen kernel shipped in `src/kernel/`, the data
conventions every `.lino` network under `networks/` follows, the importers
that feed it (`src/import/`) and the three hosts (Rust CLI, WASM module, Node
package) that embed it. It is the normative reference for anyone porting the
kernel to another runtime: a port is correct when it passes
`networks/conformance/` and produces the same JSON responses as the Rust
build for the battery in `js/tests/parity.mjs`.

How the notation is spelled, and why, is argued in [`notation.md`](notation.md);
what was done wrong on the way, and what replaced it, is recorded in
[`lessons.md`](lessons.md); what was imported and merged, and what it cost,
is measured in [`popular-ontologies.md`](popular-ontologies.md).

## 1. Frozen surface

The kernel hardcodes exactly four capabilities. Everything else is data.

| Capability | Module | What is fixed |
|------------|--------|---------------|
| duplet storage and indexing | `term.rs`, `network.rs`, `notation.rs` | `Fact { duplet, context, ordinal, serial }`; indexes by id, source, target, head and whole duplet; Links Notation in and out |
| associative pattern matching | `pattern.rs`, `rules.rs` | unification with `$`-variables; conjunctive joins; semi-naive forward chaining with bounds |
| cycle-safe bisimulation and canonical normalisation | `bisimulation.rs` | partition refinement; stable colours; sha256 network hash; equivalence proofs |
| context-relative evaluation | `prover.rs` | evidence for and against a goal within chosen contexts; four evidence states; proofs of single goals and of universal statements |

Libraries over the kernel, with no theory knowledge (policy comes from
data): `foundation.rs` (which words the kernel reads its data with),
`merge.rs`, `rewrite.rs`, `conformance.rs`, `api.rs`.

**No word is hardcoded.** The kernel reacts to twenty-three *roles* (the
conjunction and disjunction of the notation, the negation head, the rule,
pattern and lexicon markers, the merge policy and record words, the context
of derived facts, three resource bounds, the names of the four evidence
states and the verdict each earns). Which word plays a role is a binding of
the active **foundation**, and a foundation is ordinary `.lino` data (§7).
The default foundation, `core`, binds every role to its plain English word,
and `networks/kernel/foundation.lino` states those bindings as links, so the
kernel's own vocabulary is part of the ontology it stores. The only fixed
piece of syntax is the variable prefix `$`.

What is deliberately *outside* the kernel: reading any format other than
Links Notation (`src/import/`, §11), and all knowledge of RDF, OWL, set
theory or type theory (`networks/`).

## 2. Terms and duplets

```
Term    ::= Name | Pair(Term, Term) | Link(Duplet)
Duplet  ::= { id: Term, source: Term, target: Term }
```

- A **name** is any UTF-8 string. Dotted names are the namespace convention
  (`owl.Class`, `theories.zfc.zfc.choice`). There are no numeric
  identifiers; `Fact.serial` is an insertion ordinal used only for
  semi-naive deltas and is never serialised.
- Lists are **left-nested**: `(a b c)` is `((a b) c)`. The leftmost leaf is
  the **head** (`(not p)` has head `not`). Every n-ary relation is a link of
  links, and unification stays structural.
- `id: v` denotes the point `(id: v v)`; `id: a b c` denotes
  `(id: a (b c))` (source, then the rest as one left-nested target).
- An **anonymous** duplet is a pair whose id *is* its own structure: the
  pair `(a b)` is stored as `((a b): a b)`. A **description** is such a
  pair, from the described link to what is said of it (`(x (p o))`, §3), and
  so are facts such as `(in a b)`. They are indexed by head and by property;
  `Duplet::is_anonymous` identifies them.
- The **typing idiom** is a self-loop: `x: t x`. `types_of(x)` returns the
  `t` of that definition and the `u` of every description `(x (u x))`, which
  is how an additional parent is written under the link; that is multiple
  inheritance without any special facts.

## 3. Notation

The kernel reads and writes Links Notation through the `links-notation`
crate (0.32). `notation.rs` adds the conventions below on top of the parser.

**A text says two different things about a name**, and the reader keeps
them apart:

| | what it is | how it is written | what is stored |
|-|------------|-------------------|----------------|
| **definition** | the link itself: what the name cannot exist without | `name: source target`, once | the duplet `(name: source target)` |
| **description** | a property of the link, which can be added or taken away | indented under the definition, or under the bare name | an anonymous link from the name, `(name (property value))` |

```lino
owl.DataRange: rdfs.Class owl.DataRange
  rdfs.subClassOf rdfs.Datatype
```

stores the definition `(owl.DataRange: rdfs.Class owl.DataRange)` and the
description `(owl.DataRange (rdfs.subClassOf rdfs.Datatype))`. It does not
store a second link named `owl.DataRange`.

**Definition.** `x: a b`, `x:` with `a b` indented under it, and `(x: a b)`
are the same link. `x:` with nothing after it is an error. A definition may
carry its content: a rule is `r: rule premises conclusions`, a theorem
`t: theorem premises conclusions`, a pattern type `p: pattern shape` (§5, §8).

**Description.** These three layouts store the same anonymous link:

| layout | text |
|--------|------|
| under the definition (default) | `x: a b` and, indented, `p o` |
| under the bare name | `x` and, indented, `p o` |
| on one line | `x (p o)` |

A bare name on a line of its own asserts nothing; it is the place to indent
descriptions under, which is how one file describes a name that another file
defines. A description is a link, so it can be described in turn: a line
indented under `p o` stores `((x (p o)) (q r))`. A triple from another
ontology is a description of its subject (§11).

**Several parents.** A second parent is a description, `child: parent-a
child` with `parent-b child` indented under it, and the rule
`described-parent-is-typing` (`networks/rules/typing.lino`) derives the
typing, so `is-a`, `supertypes` and `prove` answer as for a definition.

**Conjunction.** Only when a name cannot exist without *several* links is
the definition a group under the conjunction word of the foundation:

```lino
square:
  and
    rectangle square
    rhombus square
```

This stores one duplet per member and leaves no trace of `and`. Three more
spellings read as exactly the same links and hash the same:

| spelling | text |
|----------|------|
| duplet | `square: and ((rectangle square) (rhombus square))` |
| prefix | `square: and (rectangle square) (rhombus square)` |
| infix (triplet) | `square: (rectangle square) and (rhombus square)` |

In `networks/` the conjunction is used for the premises and conclusions of
rules and theorems, and for nothing else; `data/` does not use it.

**A union type is `or`.** The disjunction word is written the same four ways
but cannot be eliminated: `shape: or (circle shape) (square shape)` is
stored as the single link `(shape: or ((circle shape) (square shape)))`,
which asserts neither alternative. The rules of
`networks/rules/alternatives.lino` take it apart (an alternative is settled
when the others are refuted). `and` and `or` nest in each other.

**Errors are explicit.** A slip must not silently become another network.
Refused, each with a message that says what to write: `x:` with no body; a
group under a bare name (the colon was forgotten); `and` or `or` between
plain names (`shape: circle or square`); values after a group; a flat group
that mixes the two words; a member that is not a parenthesised link; a group
with a single member; a line indented with a tab. Everywhere else the two
words are plain names: `and: connective and` defines the name `and`.

**Repeating a definition is reported.** Two sibling statements with the same
id (`x: a x` on one line, `x: b x` on the next) still read as two links, so
no existing text changes meaning, but `redefinitions` / `lint` report them
and exit with status 2. No file in `networks/` or `data/` contains one
(`kernel lint networks data`: `44 files, 0 names defined twice`), and a test
fails when two files of one corpus define a name differently.

**Writing.** `to_lino` and `write_definitions` produce the default layout: a
definition on one line, its descriptions indented under it, a described name
without a definition written bare, a description of a single word written
as `(x p)`. A statement about a *link* (the provenance of a definition, §9)
is a mention record, `((x: a b)) (p o)`.

What the parser itself accepts was measured, not remembered
(`experiments/lino_parser_limits.rs`, 29 cases):

- blank lines are accepted everywhere; a line starting with `#` is a
  comment, and so is ` # …` after a statement; `//` is not a comment;
- a colon inside a reference is accepted, but the networks keep the dotted
  convention (`owl.Class`) so that a name never needs quoting;
- a compound id (`(a b): c d`) is still a parse error: a definition is named
  by a name, or by a quoted reference (`'a b': c d`);
- a tab is not indentation for the parser. A tab-indented line would
  silently change shape, so `parse_document` rejects it with an error that
  names the line; `\r\n` line ends are normalised to `\n`.

**Names in writing.** A name that is not a bare reference is quoted
(`links_notation::quote_reference`); a name that no quoting can carry (the
empty name, one holding a line break or another control character) is
written as the versioned literal `~1{hex of its UTF-8}`. All three read back
to the same name, so every network round-trips.

## 4. Network and indexes

`Network` stores facts in insertion order with five indexes: `by_id`,
`by_source`, `by_target`, `by_head` and `by_duplet` (the hash of a whole
duplet, which makes `contains` and duplicate detection constant-time on
networks of millions of links). Each fact carries its **context**: the name
of the file it came from, dotted for directories (`theories.zfc`), or the
name given in a `name=path` spec. A network also carries the foundation it
is read under (`foundation`, `set_foundation`, `use_foundation`).

`from_lino(context, text)`, `load_file` and `load_dir` build a network;
`absorb` adds one network to another keeping contexts; `restrict(contexts)`
is the context-relative view; `map_names` is a consistent renaming;
`to_lino()` and `to_sorted_lino()` serialise in insertion and canonical
order.

## 5. Pattern matching and rules

- `unify(pattern, term, subst)` binds `$x` variables consistently; a bound
  variable must match exactly on reuse.
- `Network::matches` picks the most selective index from whichever position
  of the pattern is ground, then unifies candidates. `query` joins a list of
  patterns through shared variables; `query_since` restricts one pattern to
  facts with `serial >= since` (the semi-naive delta).
- **Pattern types.** `p: pattern shape` makes `p` a type whose instances
  are the links matching the shape (`typing.instance: pattern ($x: $t $x)`);
  `conforms(x, p)` checks it. `is_a` and `supertypes` walk the typing
  closure.
- **Rule shape (data).** A rule cannot exist without its premises and
  conclusions, so they are its definition: one link, `kind premises
  conclusions`.

  ```lino
  rdfs9: rule (and ($c (rdfs.subClassOf $d)) ($s (rdf.type $c))) ($s (rdf.type $d))
  ```

  Several premises, or several conclusions, are a conjunction. A premise may
  be negated with the negation word (`(not p)`, read against the facts
  derived so far), and is a definition pattern `($x: $t $x)`, a description
  pattern `($s ($p $o))` or any other anonymous pair `(in $x $y)`.
  Conclusions use the same shapes. A long rule is written as a block, by
  convention (the writer puts every definition on one line):

  ```lino
  alignments.sub-class:
    rule
    and
      $c (rdfs.subClassOf $d)
      $d (rdfs.subClassOf $e)
    $c (rdfs.subClassOf $e)
  ```
- **Engine.** `derive` / `saturate` run semi-naive forward chaining: each
  round applies every rule to the delta, instantiates conclusions, drops
  terms deeper than `max-depth` (counted in `truncated`), stops at a fixed
  point or at `max-facts` / `max-rounds`, and records for every derived fact
  the rule and premises that produced it (`Derivation::explain`). Derived
  facts live in the context named by the role `derived`. The default bounds
  are the foundation's (`core`: 10000 facts, 64 rounds, depth 16); a request
  may give its own.
- `Derivation.stop` is `fixed-point` or `bound`.

## 6. Bisimulation and canonical hashing

- `Partition::refine(network, mode)` colours every term and iterates until
  the colouring is stable, which yields the coarsest bisimulation
  (Kanellakis–Smolka style refinement). Self-referential and mutually
  recursive definitions terminate in at most one round per term. In
  `structural` mode names are invisible and only shape matters; in `named`
  mode a term's name seeds its colour.
- `network_hash()` is sha256 over the sorted class colours, so the hash does
  not depend on file order or contexts, and in structural mode not on names
  either: a network and its rendering into another language hash the same.
  `canonical_lino` writes the quotient.
- `prove_equivalent(a, b, mode)` returns `Proof { verdict, reason, trace }`:
  the witness class, or the first refinement round that separated the two
  terms together with the successor tuple that has no counterpart.

## 7. Foundations

A foundation binds each of the twenty-three roles to a word. The roles and
their kinds are declared in `networks/kernel/foundation.lino`:

| kind | roles | `core` binds them to |
|------|-------|----------------------|
| `role.notation` | `conjunction`, `disjunction` | `and`, `or` |
| `role.word` | `negation`, `rule`, `pattern`, `lexicon`, `exclusive`, `functional`, `provenance`, `isolated`, `conflict` | `not`, and each of the others to itself |
| `role.context` | `derived` | `derived` |
| `role.bound` | `max-facts`, `max-rounds`, `max-depth` | `10000`, `64`, `16` |
| `role.value` | `evidence-for`, `evidence-against`, `evidence-both`, `evidence-none` | `true`, `false`, `both`, `neither` |
| `role.verdict` | `verdict-for`, `verdict-against`, `verdict-both`, `verdict-none` | `proven`, `refuted`, `unknown`, `unknown` |

A foundation is defined once; what it extends and what it binds describe
it, so a binding can be added or overridden without touching the definition:

```lino
closed-world: foundation closed-world
  extends core
  evidence-none false
  verdict-none refuted
```

A binding is a description `role word` of the foundation's name; anything
else written under a foundation is an error that names it. The registry
follows `relative-meta-logic`'s `(foundation ...)` form: descriptions of one
foundation in several documents merge, `extends` inherits
(cycle-safe), and the binding closest to the selected foundation wins. A
binding counts only in a context that defines the foundation, so a word
that happens to share its name (`small (category english.adjective)` in a
grammar) neither rebinds nor breaks it; another network rebinds a shipped
foundation by stating the same definition, `small: foundation small`, and
describing it there (cases `a-word-of-the-same-name-does-not-rebind-a-foundation`
and `another-network-rebinds-a-foundation-by-defining-it-again`).
Every binding reports where it comes from: `host-seed` (nothing in the data
declares it), `links-defined` (declared in data, agreeing with the host
seed) or `user-overridden` (declared in data, replacing the seed).

Rules that keep a redefinable foundation honest:

- the default is `core`, and it is itself redefinable: a network that
  declares `core` overrides the host seed binding by binding;
- selecting a foundation that is not declared is an error that lists the
  known ones, never a silent fallback to the default;
- a binding to an unknown role, a bound that is not a positive whole number,
  a verdict other than `proven` / `refuted` / `unknown`, or the same word
  for conjunction and disjunction is an error;
- one network is read under one foundation: text is parsed, rules are run
  and verdicts are named with the same bindings;
- a derivation cut by a resource bound is `unknown` under every foundation
  (§8). No binding can turn "I stopped looking" into a proof or a
  refutation.

`networks/foundations/` ships five foundations beside the default:
`closed-world`, `kleene` (gaps and gluts are both `unknown`),
`paraconsistent` (contradictory evidence still proves), `small` (tight
bounds) and `symbolic` (`&`, `|`, `~` for the notation and the negation).

## 8. Evaluation and proof

- `evaluate(goal, bounds)` saturates the rules, then collects evidence
  **for** the goal (it is asserted or derived) and **against** it (its
  negation `(not goal)` is asserted or derived). The four evidence states
  are fixed; the foundation names them (`true`, `false`, `both`, `neither`
  by default).
- `evaluate_in(contexts, goal, bounds)` first restricts the network to the
  given contexts, which is how a theory's truth is kept relative to that
  theory.
- `prove(goal, bounds)` maps the evidence to the verdict the foundation
  binds, with a reason and a trace:

  | evidence | reason | verdict under `core` |
  |----------|--------|----------------------|
  | for only | `derived` | `proven` (the trace lists the rule applications) |
  | against only | `negation-derived` | `refuted` |
  | both | `both` | `unknown` |
  | none, complete closure | `not-derivable-within-axioms` | `unknown` |
  | none, closure cut by a bound | `resource-bound` | `unknown`, under every foundation |

- `entails(premises, conclusions, bounds)` proves a **universal statement**:
  whenever the premises match, the conclusions hold. The statement has the
  shape of a rule, and proving it is checking that the rule is admissible in
  the closure. Variables that occur only in a conclusion are existential:
  `($x: $t $x) ($t: $u $t)` reads "every type in use is itself defined".
  Facts that still contain variables (rule bodies, pattern shapes) are
  schemas, not instances, and are skipped. The trace counts the instances
  and lists the first of them (eight unless the caller asks otherwise); a
  failing statement lists its counterexamples. A statement about *all*
  instances can only be read off a complete closure, so a bounded one
  answers `unknown` / `resource-bound`.
- A statement may be stored as data and proved by name: `marked(word)`
  collects every definition of the form `t: word premises conclusions`
  (`every-type-is-a-term: theorem ($x: $t $x) ($t: $u $t)`; a link
  `t: word t` only types `t` and carries no statement), which is how
  `networks/theorems/self.lino`
  states eleven theorems about the ontology itself and `entails --marked
  theorem` proves them all.

## 9. Merge

`merge(inputs: [(context, Network)], policy) -> Merged`.

1. Read the policy (`Policy::read`; `networks/policies/merge.lino`). A
   policy *describes* the two policy words: a pair of names indented under
   `exclusive`, a property indented under `functional`.

   ```lino
   exclusive
     zfc.regularity afa.anti-foundation
   functional
     capital
   ```

   A policy written as a definition (`exclusive: a b`) defines the word and
   states nothing, so it is refused instead of merging with no policy.
2. Walk the inputs in order. Facts that cannot stand together (the
   definitions of the two names of an `exclusive` pair stated by different
   inputs, or two descriptions that give one link different values of a
   `functional` property) are **isolated**, not dropped: each is kept under
   a name scoped by its context (`theories.zfc.zfc.regularity`,
   `a.capital`) and is described by `isolated context`; the side that met
   it is also described by `conflict other-name`. What describes an
   isolated link follows it: a description of the isolated description is
   rewritten to point at the scoped link, and every fact of the context
   that defined an isolated name uses the scoped name, so nothing of the
   set-aside side is left attached to the side that stayed.
3. Every kept fact is described by `provenance context`; a fact stated by
   two inputs is stored once with two provenance records. The record of a
   description is nested under it, the record of a definition is a mention
   record:

   ```lino
   schema.Person
     rdfs.subClassOf schema.Thing
       provenance schema
   ((zfc.pairing: axiom zfc.pairing)) (provenance zfc)
   ```

The output is deterministic (inputs in the given order, facts in insertion
order) and the conflicts found do not depend on the order of the inputs.
Conflicts are found through an index from names to facts, so the cost is
proportional to the size of the inputs plus the number of conflicts.
Nothing about ZFC or AFA is known to the code; the pairs come from the
policy network. Without a policy everything is kept, and contradictory
statements simply evaluate to `both` in the merged network and to their own
value in each context.

**On disk** (`kernel merge --spill DIR [--buckets N]`, `src/import/spill.rs`).
The merge above holds every input, the merged network and its provenance in
memory. The on-disk merge holds one input at a time, in three passes: each
input is read (a foreign one imported a piece of whole statements at a
time), written to `DIR` as Links Notation and reduced to the facts the
policy concerns, from which the conflicts and isolations are planned
(`Policy::concerns`, `Plan`); each input is read back, the plan applied, and
each fact with its provenance written to one of `N` buckets chosen by a
stable hash of the name it is about; each bucket is read as one network and
written out. Everything about one name is in one bucket, so the output
defines every name once. It is the same set of links, with the same
conflicts, as the merge in memory, in another order; memory holds the
largest input, the concerned facts and one bucket.

## 10. Lexicons and rewriting

- A lexicon is `base: lexicon base` plus entries `base.name: word name`.
  An entry is a definition: the entry *is* the link from the word to the
  name. Entry ids are namespaced by base so several lexicons coexist.
- `render(network, lexicon)` renames every name that has an entry to its
  word. A dotted name is rendered part by part (`role.value` is
  `роль.значение`), variables are left alone, and the words the foundation
  binds are renamed with it, so the rendered network is read under the
  rendered foundation and its rules still run.
- `check` renders, renders back with the inverse lexicon and compares.
  `lossless`: the round trip is the identity, no two names share a word
  (`ambiguous` lists any) and the structural hash is unchanged. `complete`:
  no name lacks an entry (`missing` lists any). `renamed` counts the names
  that changed.

`networks/lexicon/ru.lino` and `es.lino` name every word of the repository's
own vocabulary (482 entries each). Identifiers that belong to a published
standard (`rdf.type`, `owl.Class`, `schema.Person`, `sumo.Entity`,
`wd.Q5`, the W3C rule names) are not translated: they are that standard's
names in every language.

## 11. Importers (outside the kernel)

`src/import/` turns the formats ontologies are published in into Links
Notation. An importer can only produce text; the kernel then reads that text
like any other network, so a mistake in an importer cannot make the kernel
prove something about links that were never written.

A statement of a foreign ontology says something *about* its subject and
does not say what the subject is, so every importer writes a **description**
of the subject and never a definition (the only definitions an import
contains are its namespace links):

```lino
schema.Person
  rdf.type rdfs.Class
  rdfs.subClassOf schema.Thing
```

| format | read by | statement → link |
|--------|---------|------------------|
| `ntriples`, `nquads`, `turtle` | `turtle.rs` | `s p o` → the description `(s (p o))` |
| `rdfxml` | `rdfxml.rs`, `xml.rs` | the same triples |
| `jsonld` | `jsonld.rs` | the same triples (inline contexts only) |
| `kif` | `kif.rs` | `(subclass Human Hominid)` → `sumo.Human` described by `sumo.subclass sumo.Hominid`; more arguments are curried; formulas are anonymous `kif.=>` links |
| `wikidata` | `wikidata.rs` | truthy claims: `wd.Q42` described by `wdt.P31 wd.Q5` |
| `conceptnet` | `conceptnet.rs` | `cn.c/en/human` described by `cn.r/IsA cn.c/en/primate` |
| `framenet` | `framenet.rs` | frames, frame elements, lexical units, frame relations, semantic types |
| `text` | `text.rs` | each line `doc.n` is described by `begins doc.n.0` and `ends doc.n.k`; each token is `doc.n.i (token w doc.n.i+1)`, the inner link nested to the left like every n-ary link, `((token w) doc.n.i+1)`; each word has its `shape` (`word`, `numeral`, `symbol`); a lowered word keeps its `surface` (§11a) |

Descriptions of one subject from any number of documents accumulate under
its name, and a rule over imported data matches a description,
`($s (rdfs.subClassOf $o))`.

- **Names.** An IRI becomes `prefix.local`. The prefix of a namespace is
  what the caller asked for (`--prefix p=IRI`), else the table of prefixes:
  the built-in one is the network `networks/prefixes/well-known.lino`
  (compiled in), and `--prefix-table FILE` (API `prefix_table`) replaces it
  with another network of the same shape, `p` described by
  `namespace 'IRI'`; what a document itself declares is private to that document
  and is not used unless asked (`--declared-prefixes`). The name of an IRI
  therefore does not depend on which document mentions it, which is what
  lets two imports meet on `rdfs.subClassOf`. Every prefix used is written
  as a link (`rdfs: namespace 'http://www.w3.org/2000/01/rdf-schema#'`). A
  request in which one prefix would stand for two namespaces is refused.
- **Literals and blank nodes.** A literal is the pair of its datatype and
  its text (`(xsd.integer 42)`, `(@en Person)`); a blank node carries the
  name of its import (`_.schema.b.x`).
- **Nothing is fetched.** A remote `@context` or an external XML entity is
  reported, not followed; XML nesting and entity expansion are bounded.
- **What is left out is counted.** Every import reports its statements, its
  links, the prefixes it used and notes for what it did not read (Wikidata
  qualifiers and references, ConceptNet weights, FrameNet bookkeeping).
  Turtle quoted triples and TriG graph blocks are errors that say so.

`networks/alignments/upper.lino` states, as data, where the upper levels of
the imported ontologies meet (`owl.Thing` is `schema.Thing`, `sumo.Entity`,
`wd.Q35120`, `dul.Entity`, `obo.BFO_0000001`; `sumo.subclass` and `wdt.P279`
are `rdfs.subClassOf`; `sumo.instance` and `wdt.P31` are `rdf.type`), with
four rules that carry instances and subclasses across.

**Export** (`src/import/export.rs`, `kernel export --format F`). The
inverse of an import, for `ntriples`, `nquads`, `turtle` and `jsonld`:

- a description `(s (p o))` whose parts are names is the triple `s p o`;
- a name is written as the IRI an import gave it: `prefix.local` by the
  table of prefixes and the network's own `p: namespace 'IRI'` links, a
  literal `(@en cat)` or `(xsd.integer 4)` as a tagged or typed literal, a
  blank node `_.ctx.b0` as `_:b0`, and any other name percent-encoded under
  `https://link-foundation.github.io/meta-ontology/name#`;
- every other link (a definition, a rule, a nested description) is written
  whole: the triple `lino:links lino:link "the link as Links Notation"`,
  which an import reads back into the one link it spells (and counts in its
  notes when the text is not one link); the `p: namespace 'IRI'` links an
  import adds for the prefixes it used are such links, so exporting the
  import of `schema.ttl` writes 16 triples, 4 of them links written whole,
  and reading the export back gives the same links and the same prefixes;
- the context given by `--context` (default: that of the first link) is the
  default graph; the others are named graphs in N-Quads and JSON-LD, and
  are merged into the one graph of N-Triples and Turtle, which the notes
  say;
- the notes also give the `--context` and `--prefix` arguments under which
  importing the export gives back the same names.

So any format that is read can be written as any of the four, and the links
survive the round trip; the tests compare the links before and after for
each format.

## 11a. Parsing as rules

Parsing is not a host feature. `kernel import --format text` (above) only
cuts lines into tokens; what a token is, what the tokens form and whether a
line parses are rules and data:

- `networks/grammar/parser.lino`, six rules of a chart parser:
  `shape-category` (a word has the category of its shape),
  `lexical` (a token spans its category: `i (span c j (c w))`),
  `unary`, `binary`, `ternary` (a category that `expands` to one, two or
  three categories spans what they span, adjacent, with the tree
  `(c x y z)`), and `whole` (a line whose `begins` and `ends` are spanned by
  a category a grammar `start`s with has that tree as a `parse`);
- a grammar is a network of `w (category c)` and `c (expands a b)` links,
  and its context link names its start category
  (`grammar.en: context grammar.en` described by `start english.sentence`):
  `networks/grammar/en.lino`, `ru.lino`, `es.lino` and `arithmetic.lino`
  share the rules; categories are namespaced (`english.`, `russian.`,
  `spanish.`, `arithmetic.`; not `en.`, `ru.` or `es.`, which name the
  kernel's English words and the lexicons' entries) so grammars load
  together and with every other network.

A derived parse is a link with a derivation, so `prove` gives the proof of a
reading, an ambiguous line has one `parse` per reading (`instances`), and
`entails '($s (begins $i)) ($s (parse $t))'` proves that every line parses
or names one that does not. The parser is bounded like any closure (§8).

## 12. Conformance corpus format

```
case every-type-is-defined
  include kernel.bootstrap
  include theories.zfc
  given facts
    a: b a
  foundation closed-world
  bounds 200 8 4
  expect (prove (a: b a)) proven
```

- `case name` opens a case. `include ctx` pulls a context from the base
  network (`networks/`, by dotted name). `given ctx` asserts the indented
  statements under a context. `foundation name` switches the foundation the
  following statements are read and evaluated under. `bounds facts rounds
  depth` sets the bounds. `expect (query …) value` states what the kernel
  must answer. None of these lines defines a name, so none carries a colon.
- The thirty-five queries: `count`, `contains`, `equivalent`, `same-shape`,
  `hash`, `prove`, `reason`, `entails`, `entails-reason`, `instances`,
  `statements`, `unproven`, `stated`, `value`, `value-in`, `derived`,
  `truncated`, `stop`, `is-a`, `conforms`, `supertypes`, `render`,
  `lossless`, `missing`, `merge-conflicts`, `merge-contains`,
  `render-prove`, `render-value`, `foundation`, `word`, `status`,
  `self-defined`, `reads`, `reads-as`, `redefinitions`. Each is itself
  declared in `networks/semantics/operational.lino`, and a test keeps the
  two lists equal.
- An answer is text and is compared with the expected text. A query that
  fails answers `error: …`; notation the reader rejects answers `invalid`.

The corpus has fifteen suites, eighty-nine cases and 611 checks. It is discovered by
listing the directory, so adding a suite needs no code change in any host.

## 13. JSON API

One entry point: `run_json(&str) -> String`. Every request is
`{ "command": ..., ...args }`; every response contains `ok`. `api` is `"1"`.

Shared arguments:

- **Documents** (`network`, `a`, `b`, `base`, `lexicon`, `foundations`,
  `inputs`) are a string (context `input`), an object `{ context: text }`,
  or an array of `{ "name", "text" }`. In an array, a document that carries
  `format` or `file` is a foreign document: it is imported first (§11) and
  the response lists `imports`.
- **Bounds** are `max_facts`, `max_rounds`, `max_depth`; without them the
  foundation's are used.
- **Foundation**: every command that reads a network accepts `foundation`
  (a name, default `core`) and `foundations` (documents that declare
  foundations, read beside the network). A network may also declare the
  foundation it selects. Responses that depend on it name it.

| command | arguments | response fields |
|---------|-----------|-----------------|
| `version` | — | `api`, `kernel`, `host` |
| `formats` | — | `formats`, `exports` |
| `import` | `text`, `format` or `file`, `context`, `namespace`, `prefixes`, `prefix_table`, `declared_prefixes`, `base`, `languages`, `rules`, `keep_case` | `lino`, `context`, `format`, `statements`, `links`, `prefixes`, `declared`, `notes`, `documents` |
| `export` | `network`, `format`, `context`, `prefixes`, `prefix_table` | `text`, `format`, `context`, `triples`, `links`, `prefixes`, `notes`, `imports` |
| `foundation` | `network` | `name`, `lineage`, `registered`, `bindings[{role,kind,word,status,defined_by}]`, `lino`, `report` |
| `lint` | `network` | `clean`, `redefinitions[{context,parent,id,count}]` |
| `normalize` | `network` | `lino`, `sorted`, `facts` |
| `hash` | `network`, `mode` | `hash`, `mode`, `classes`, `rounds`, `canonical` |
| `equivalent` | `network`, `a`, `b`, `mode` | `verdict`, `reason`, `trace` |
| `bisimilar` | `a`, `b` (networks), `mode` | `bisimilar` |
| `prove` | `network`, `goal`, bounds | `verdict`, `reason`, `trace`, `foundation` |
| `entails` | `network`, `statement` or `marked`, `stated`, `listed`, bounds | `verdict`, `reason`, `trace`, `stated`, `foundation`; with `marked` also `proven`, `total`, `statements[{name,statement,verdict,reason,trace}]` |
| `value` | `network`, `goal`, `contexts`, bounds | `value`, `evidence`, `for`, `against`, `derived`, `stop`, `foundation` |
| `derive` | `network`, bounds | `derived`, `rounds`, `stop`, `lino` |
| `merge` | `inputs`, `policy` | `lino`, `facts`, `conflicts[{kind,left,left_context,right,right_context}]`, `isolated[{fact,context}]` |
| `render` | `network`, `lexicon`, `base` | `lino`, `foundation`, `foundation_lino`, `lossless`, `complete`, `renamed`, `missing`, `ambiguous`, `structural_hash`, `source_hash`, `rendered_hash`, `entries` |
| `conformance` | `name`, `suite`, `base` | `all_passed`, `passed`, `failed`, `summary`, `cases[{name,passed,checks[{query,expected,actual,ok}]}]` |

Errors are responses, never panics: `{ "ok": false, "error": "..." }`.
`KERNEL_VERSION` (`1.0.0`) is a constant in `api.rs`; `host` is the
embedding crate's version and is the only field allowed to differ between
runtimes. `import`, `export` and `formats` are answered by `src/import/api.rs` before
the kernel is asked anything; a request with no foreign document reaches
the kernel unchanged.

## 14. Hosts

### Rust CLI

`meta-ontology kernel <COMMAND>`, one command per API command plus `api`:
`version`, `formats`, `import`, `export`, `foundation`, `lint`, `normalize`,
`hash`, `equivalent`, `prove`, `entails`, `value`, `derive`, `merge`,
`render`, `conformance`, `api`.

- Networks (`-n`): a file (context = file stem), a directory (context =
  dotted relative path), or `name=path`. A file in a foreign format is
  imported on the way in, so `merge`, `prove`, `hash` and the others take
  Turtle, RDF/XML, JSON-LD, KIF, Wikidata JSON, ConceptNet tables,
  FrameNet XML and plain text wherever they take `.lino`.
- `--foundation NAME` and `--foundations PATH…` select and declare the
  foundation; `--max-facts`, `--max-rounds`, `--max-depth` set the bounds;
  `--json` prints the raw API response.
- Exit codes: `2` when a goal, a statement or an equivalence is not proven,
  a rendering is not lossless and complete, or `lint` finds a redefinition;
  `1` on errors and failed conformance; `0` otherwise. With `--json` the
  response carries the answer and the exit code only reports errors.
- `kernel api` reads one JSON request per stdin line and writes one response
  per line.

### WASM module (`wasm/`)

The crate compiles `src/kernel` and `src/import` by path (`#[path]`), so
there is one source of truth. Target `wasm32-unknown-unknown`, no binding
generator, zero imports. ABI:

```
kernel_alloc(len: u32) -> ptr
kernel_run_json(ptr: u32, len: u32) -> out_ptr   // [u32 LE length][utf-8 json]
kernel_free_result(out_ptr: u32)
```

### Node package (`js/`)

- `kernel.mjs`: `loadKernel(path?)` instantiates the module and exposes
  `runJson(text)` / `run(object)`.
- `networks.mjs`: the same spec rules as the CLI (`file`, `dir`,
  `name=path`, foreign formats by extension).
- `conformance.mjs`: runs every suite with the base network and exits 1 on
  failure.
- `parity.mjs`: eighty-six requests covering every command, every suite,
  every foundation and every import format, sent to both
  `meta-ontology kernel api` and the WASM module; the responses must be
  identical apart from `host`.
- `test/kernel.test.mjs`: `node:test` cases.
- `pack-check.mjs`: packs the package as `npm publish` would
  (`meta-ontology-kernel`: the loader, `networks.mjs` and `kernel.wasm`),
  unpacks the tarball elsewhere and asks the packed kernel a question.

CI job "Kernel Parity (Rust/WASM/JS)" lints and tests the WASM crate, builds
the module, and runs the Node tests, the Node conformance run, the parity
check and the pack check on every push.

## 15. Porting checklist

1. Implement §2–§6 exactly (left nesting, the typing idiom, definition and
   description, the four spellings of a group, the refused texts, bounds,
   refinement, sha256 of sorted colours).
2. Implement §7–§8: the twenty-three roles, the registry rules, the four
   evidence states, and `unknown` on every bounded derivation.
3. Implement §9–§10 as libraries over the kernel.
4. Implement the JSON API of §13 with the same field names.
5. Run `networks/conformance/` with `networks/` as the base: every case must
   pass.
6. Run the parity battery against `meta-ontology kernel api`: zero
   differences apart from `host`.
