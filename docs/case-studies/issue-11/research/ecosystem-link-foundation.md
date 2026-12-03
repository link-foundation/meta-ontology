# Ecosystem audit: link-foundation repositories vs. the duplet-link meta-ontology (issue #11)

Read-only architectural audit of five `link-foundation` repositories, performed on
2026-12-02 against local clones of the `main` branch (no code was executed, no
remote was modified). Every path below is relative to the repository root; line
numbers refer to the commits listed in the table. Permalinks use
`https://github.com/link-foundation/<repo>/blob/main/<path>`; because they point
at `main` rather than a pinned SHA, line numbers may drift as the repositories
evolve.

| Repo | Commit audited | Default branch |
|------|----------------|----------------|
| relative-meta-logic | `14372da` (2026-11-22) | main |
| meta-language | `9d34061` "chore: release v2.1.1" (2026-11-30) | main |
| links-notation | `0f92313` (2026-11-26) | main |
| links-client | `f778627` (2026-11-16) | main |
| ui | `6935d03` (2026-11-29) | main |

Gap categories used throughout (from issue #11):

- **(a)** triple-only / fixed-arity schemas
- **(b)** ZFC / tree-only (well-founded, acyclic) restrictions
- **(c)** numeric-ID coupling (insertion-order integers as identity)
- **(d)** hardcoded primitives in host code that should be data
- **(e)** prose-dependent / informal definitions
- **(f)** cycle-intolerant traversals (recursion without visited sets)

The target the audit compares against: every entity is a duplet link
`(id: source target)` in lino; circular/self definitions are legal (`link: link link`,
`type: type type`); human words are only attachable labels; identity is
name-first / structure-addressed; cycles are handled by bisimulation /
coinduction; everything except a tiny host kernel lives as `.lino` data.

---

## 1. relative-meta-logic (RML)

### Purpose

A prototype logic framework "that can reason about anything relative to given
probability of input statements" (`README.md`), written in lino with equivalent
JavaScript and Rust implementations (`js/`, `rust/`), a many-valued/probabilistic
truth model, a configurable "foundation" registry, a typed kernel, proof objects,
and a self-bootstrap layer (`lib/self/*.lino`).

### Key facts

- Versions: `rust/Cargo.toml` -> `relative-meta-logic` 0.21.0, depends on
  `links-notation = "0.31.8"` and optional `meta-language = "1.0.0"`;
  `js/package.json` -> 0.21.0, `"links-notation": "^0.31.8"`,
  `"meta-language": "^0.46.0"` (JS and Rust pin different meta-language majors).
- Core Rust implementation is a single file `rust/src/full.rs` (14,315 lines);
  core JS is `js/src/rml-links.mjs` (9,097 lines).
  - <https://github.com/link-foundation/relative-meta-logic/blob/main/rust/src/full.rs>
  - <https://github.com/link-foundation/relative-meta-logic/blob/main/js/src/rml-links.mjs>
- AST: `rust/src/full.rs:527` `pub enum Node { Leaf(String), List(Vec<Node>) }`
  -- a pure string tree. The JS side uses nested arrays/strings.
- Identity of expressions: `rust/src/full.rs:703` `pub fn key_of(node: &Node) -> String`
  returns the canonical printed form; `Env.assign: HashMap<String, f64>` is keyed
  by that string (`rust/src/full.rs:1066`; JS `js/src/rml-links.mjs:153`
  `function keyOf(node)`, `:212-214` `this.terms = new Set(); this.assign = new Map(); this.symbolProb = new Map();`).
  There are **no numeric IDs** anywhere in the model; terms are declared by name
  via the self-definition form `(x: x is x)` (checked at `rust/src/full.rs:11421`
  `if r1 == "is" && r0 == head && r2 == head`).
- Truth-value model (`rust/src/full.rs:1010` `EnvOptions { lo: f64, hi: f64, valence: u32 }`,
  defaults `0.0`, `1.0`, `0`): a truth value is an `f64` inside the configurable
  range `[lo, hi]`; `valence = 0` means continuous, `valence = n` quantizes to
  `n` levels. Symbols without an explicit probability default to the midpoint.
  Probability is attached with `((expr) has probability p)` and queried with
  `(? expr)`; operators are bound to aggregators, e.g. `(and: avg)`, `(or: max)`.
  Aggregator names are hardcoded at `rust/src/full.rs:829-833`
  (`"avg" | "min" | "max" | "product"|"prod" | "probabilistic_sum"|"ps"`).
- How `(foundation ...)` works (verified in code and `docs/FOUNDATIONS.md`):
  - A foundation is a named descriptor
    (`rust/src/full.rs:1224` `FoundationDescriptor { name, description, uses, defines: Vec<(String,String)>, extends, numeric_domain, truth_domain, carrier, strict_carrier, truth_tables, experimental, root, abits }`)
    parsed from `(foundation <name> <clauses...>)` by `parse_foundation_form`
    (`rust/src/full.rs:3943`). Recognised clauses: `description`, `numeric-domain`,
    `truth-domain`, `extends`, `defines <op> <aggregator>`, `carrier`,
    `strict-carrier`, `truth-table <op> (in1 in2 -> out)`, `experimental`, `root`, `abit`.
  - Registration: `register_foundation` (`:1868`) merges into
    `Env.foundations`; the built-in `default-rml`, `mtc-anum` (experimental, root `∞`,
    abits `[ ] 1 0`) and `boolean-links` are seeded by
    `register_default_foundation` (`:1638`; JS `_registerDefaultFoundation` at
    `js/src/rml-links.mjs:530`).
  - Scoping: `(with-foundation <name> body...)` is handled by
    `eval_foundation_body_form` (`:12970`); `enter_foundation` (`:1885`) pushes a
    `FoundationFrame` (`:1191` -- snapshot of previous operator bindings,
    carrier, strict flag) and applies each `(defines op agg)`; `exit_foundation`
    (`:2029`) restores in reverse. `docs/FOUNDATIONS.md` states "Scoping is purely
    lexical". Errors E061/E062/E063 cover unknown foundation, bad body, and
    carrier violations.
  - `(foundation-report)` (`:2092` `foundation_report`) prints every root
    construct with its trust status (`host-primitive`, `host-derived`,
    `external-trusted`, `user-configurable`, `links-encoded`, `links-defined`,
    `user-overridden`, `planned`) and semantic status (`host-trusted`,
    `links-described`, `links-checked`, `links-evaluated`, `self-hosted`).
  - `(strict-foundation pure-links)` (`parse_strict_foundation_form`, `:4705`)
    rejects constructs whose status is not links-level.
  - Exact lino example (`examples/foundation-with-min.lino`):
    ```lino
    (foundation classical-min (defines and min))
    (with-foundation classical-min (? ((a = true) and (b = true))))
    ```
  - Links-level declaration of the same registry (`lib/self/foundations.lino:646-660`):
    ```lino
    (foundation boolean-links
      (description links-defined-two-valued-boolean-logic)
      (numeric-domain boolean-zero-one)
      (truth-domain boolean-two-valued)
      (extends default-rml)
      (carrier 0 1)
      (strict-carrier)
      (truth-table and
        (1 1 -> 1)
        (1 0 -> 0)
        (0 1 -> 0)
        (0 0 -> 0))
    ```
- Self-reference is first-class in examples: `examples/self-reasoning.lino`
  (`(Type: Type Type)`, `(Logic: Type Logic)`, `(RML: Logic RML)`, `(? (type of RML))  # -> Logic`),
  `examples/liar-paradox.lino` (`(s: s is s) ... ((s = false) has probability 0.5) (? (s = false))`),
  `examples/demo.lino` (`(a: a is a) (!=: not =) (and: avg) ((a = a) has probability 1) (? ((a = a) and (a != a)))  # -> 0.5`).
- Parity: `examples/expected.lino` holds `(<file>.lino: <result> ...)` lines
  (e.g. `(demo.lino: 0.5 1)`); `test-corpus/expected.lino` does the same for the
  shared corpus; both implementations must print identical results.
- `docs/META-THEORY-MAPPING.md:33-45` maps RML forms onto Links Theory doublets
  and triplets ("every one of which is either a doublet, a triplet, or a triplet
  whose subject/object is itself a link").
- `rust/src/meta_language_support.rs` wraps `meta_language::LinkNetwork::parse(source, "RML", ParseConfiguration::default())`
  and reports round-trip / link / evaluation parity; `docs/case-studies/issue-181/meta-language-integration.md`
  documents the plan to put a `LinkNetwork` *under* the `Node` AST (not yet done: the
  AST and hand-written matchers "remain the compatibility path").
- 54 `.lino` files across `examples/`, `lib/`, `experiments/`, `test-corpus/`.

### Foundational gaps

- **(a) fixed arity** -- *low*. Lists are n-ary (`List(Vec<Node>)`), but the
  evaluator pattern-matches on positional triples everywhere, e.g. the
  self-definition check `r1 == "is" && r0 == head && r2 == head`
  (`rust/src/full.rs:11421`) and truth tables that are binary-only
  (`TruthTableRow { inputs: Vec<String>, output: String }` parsed from
  `(in1 in2 -> out)`). Not a schema restriction, but the duplet form
  `(id: source target)` is not the canonical shape; `(x: x is x)` is a triplet.
- **(b) tree-only model** -- *high*. `Node` is a value tree with no sharing and
  no identity other than its printed string (`key_of`). Two structurally equal
  subterms are the same key, but a term cannot refer to itself except through a
  *name* that the host resolves; there is no graph object, so bisimulation /
  coinductive equality is not expressible. Cycles are tolerated only by name
  indirection (`(s: s is s)`), and the host treats such declarations as
  "declare term" rather than as links with structure.
- **(c) numeric-ID coupling** -- *none found*. Identity is name-first throughout
  (`HashSet<String>`, `HashMap<String, _>`).
- **(d) hardcoded primitives** -- *high*. The aggregator table
  (`rust/src/full.rs:829-833`), the root-construct seed table
  (`rust/src/full.rs:3690-3698`, e.g. `("avg","aggregator","host-primitive",...)`,
  `("and","truth-operator","user-configurable",vec!["avg"],...)`), the three
  built-in foundations (`register_default_foundation`, `:1638`) and the reserved
  form names (`js/src/rml-links.mjs:2527` `'foundation', 'with-foundation', 'foundation-report', ...`)
  all live in host code and are *duplicated* in `lib/self/foundations.lino`,
  `lib/self/evaluator.lino` and `lib/self/grammar.lino`. The repository's own
  trust statuses admit this: most constructs are `links-described` ("represented
  as links but interpreted by host"), not `self-hosted`.
- **(e) prose-dependent definitions** -- *medium*. `(description ...)` clauses,
  `(trust-status host-primitive reads implemented-by-host-kernel)` and the
  `reads` relation in `lib/self/foundations.lino:30-45` are human-readable labels
  that the evaluator does not interpret; the semantics of each foundation is
  fixed by `docs/FOUNDATIONS.md` and `docs/CONFIGURABILITY.md` ("textual order,
  last writer wins, scope-global") rather than by links.
- **(f) cycle-intolerant traversals** -- *low*. Most traversals are guarded:
  `closure_for` (`rust/src/full.rs:3494`) is a BFS with a `seen` set; proof
  dependencies (`:4598-4600` "cyclic proof dependency"), template expansion
  (`:5647-5651`, E040) and imports (`:12849`) detect cycles explicitly;
  `normalize_eval_nat_term` uses a depth cap (`:5466` `if depth > 10_000`;
  JS `:2433`). The guards reject cycles as errors rather than treating them as
  legitimate coinductive structure, which is the correct behaviour for proofs
  but is a restriction for a self-defining ontology.

### Best ideas to reuse

- `(foundation <name> (defines op agg) ...)` + `(with-foundation <name> body)`:
  a lexical-scope mechanism for swapping the meaning of primitives, with
  snapshot/restore frames -- a ready-made model for "contexts" in the
  meta-ontology.
- `(foundation-report)` and the trust/semantic status ladder
  (`host-primitive` ... `self-hosted`) as a measurable migration metric for
  "everything except a tiny host kernel is data".
- The `(x: x is x)` / `(Type: Type Type)` self-definition idiom and the
  `examples/expected.lino` parity contract `(<file>.lino: results...)`.
- `(truth-table and (1 1 -> 1) ...)` -- operator semantics as pure links.
- `(strict-foundation pure-links)` -- a mode that *refuses* host-only constructs.
- Probability as a link: `((expr) has probability p)`, truth as `f64` in a
  user-chosen carrier `[lo, hi]` with optional quantisation.

### Proposed migration path onto meta-ontology

- Replace `Node::{Leaf, List}` with references into a shared link store so that
  `key_of` becomes structure-addressing of duplets rather than string printing;
  express n-ary forms as nested duplets (`(a b c)` -> `(a (b c))` or an explicit
  sequence link).
- Move the aggregator table, root-construct seeds and default foundations out of
  `full.rs` / `rml-links.mjs` and load `lib/self/foundations.lino` as the single
  source of truth (the JS/Rust parity harness already makes this testable).
- Give `(description ...)` and `reads` a formal status: labels attached by
  `(label: thing "text")` duplets, never used for identity.
- Treat `(s: s is s)`-style cycles as coinductive links (bisimulation equality)
  instead of "declare term" side effects; keep the existing cycle *errors* only
  for proof dependency graphs.
- Keep `(with-foundation ...)` as the context mechanism of the meta-ontology.

---

## 2. links-notation (lino)

### Purpose

The parser/formatter for Links Notation in ten languages (C#, JS, Rust, Python,
Go, Java, PHP, C++, Swift, Kotlin), with a shared golden fixture corpus
(`parity/`), a CST mode, streaming parsers, a binary encoding and a `lino!` Rust
macro.

### Key facts

- Versions: `rust/links-notation/Cargo.toml` -> crate `links-notation` 0.32.0
  (lib name `links_notation`); `rust/links-notation-macro` 0.1.2; `js/package.json`
  -> npm `links-notation` 0.32.0. RML pins `0.31.8`.
- Grammar as implemented (`js/src/grammar.pegjs`, 339 lines; Rust hand-written
  parser `rust/links-notation/src/parser.rs`):
  - <https://github.com/link-foundation/links-notation/blob/main/js/src/grammar.pegjs>
  - `referenceSymbol = [^ \t\n\r(:)]` -- any char except whitespace, `(`, `:`, `)`.
  - `simpleReference` allows **inner colons** (`:255` `innerColons`), so `12:30`,
    `std::string`, `a:b: c` -> `(a:b: c)` are legal references.
  - `:217` `singleLineLink = __ id:reference __ ":" v:singleLineValues` -> `{ id, rawId, values }`;
    `:219` `singleLineValueLink` -> `{ values }` (anonymous link);
    `:221` `indentedIdLink = id:reference __ ":" eol` (id followed by indented children).
  - `:196` `nestedGroup` checks depth; JS default `maxDepth` is 64
    (`js/src/Parser.js:20,26`), Rust `pub const DEFAULT_MAX_DEPTH: usize = 64`
    (`rust/links-notation/src/parser.rs:110`).
  - Quoting: N-quote delimiters `"`, `'`, `` ` `` (procedural parsing); quoting is
    required for `:()'"` ` ``, whitespace, leading `#`, or a `~N{` prefix
    (`js/src/references.js` `escapeReference`).
  - Comments: `#` to end of line when preceded by a separator
    (`js/src/comments.js:33` `SEPARATORS = [' ', '\t', '\n', '\r', '(', ':', ')']`).
  - Reference literals `~1{hex}` (binary notation, since 0.24.0).
  - N-ary values: `(3: papa loves mama)`; sequences of any length.
  - Indentation: `3:` followed by indented `papa / loves / mama` equals
    `(3: papa loves mama)`; a `value (` ... `)` block opens a nested context:
    `(value ((id 1) (label one)))` (README).
  - Indented children under a non-empty head are expanded into path combinations
    `new Link(null, [parent, current])` (`js/src/Parser.js:132-185` `collectLinks`
    / `combinePathElements`).
- Data model:
  - JS `js/src/Link.js:20` `constructor(id = null, values = null)`; `equals()`
    (`:152`) is structural (id + values); `format(lessParentheses, isCompoundValue)`
    (`:184`); `simplify()`, `combine()`.
  - Rust `rust/links-notation/src/lib.rs:345`
    `pub enum LiNo<T> { Link { id: Option<T>, values: Vec<Self> }, Ref(T) }`;
    parser-internal `rust/links-notation/src/parser.rs:16`
    `pub struct Link { id: Option<String>, values, children, is_indented_id, nested, id_span }`.
  - `ParseError::{EmptyInput, SyntaxError, NestingTooDeep, InternalError}` (`lib.rs:45`).
- Format options (`js/src/FormatOptions.js:10-19`): `lessParentheses=false`,
  `maxLineLength=80`, `indentLongLines=false`, `maxInlineRefs=null`,
  `groupConsecutive=false`, `indentString="  "`, `preferInline=true`.
  Less-parentheses contract (`parity/README.md`): `(a b)` -> `a b`,
  `(a (b c))` -> `a (b c)`, `((b c) (d e))` -> `(b c) (d e)`; `((b c))`, `()`
  unchanged; outside the contract: `(())`, `(() a)`, `(a:)` (reads back as `(a)`).
- The grammar is itself written in lino: `docs/grammar/grammar.lino`
  (`(grammar: links-notation (version: 0.21.1) ...)`, e.g.
  `(reference_symbol: (not (alternative whitespace_char "(" ":" ")")))`); EBNF in
  `docs/grammar/GRAMMAR.md` (version 0.24.0). The two versions differ from the
  package version (0.32.0) -- *uncertain* whether they are kept in sync.
- Self-reference is accepted by tests: `rust/links-notation/tests/multiline_parser_tests.rs:129`
  (`(Type: Type Type)` with indented children), `binary_notation_tests.rs:70`
  (`"(type: type type)"`), `js/tests/NestedSelfReference.test.js`,
  `js/tests/MultilineParser.test.js:57`.
- No uniqueness of ids: `multiline_parser_tests.rs:120` `duplicate_identifiers_test`
  parses `"(a: a b)\n(a: b c)"` and round-trips both.
- Parity process: `parity/README.md` -- JS defines behaviour first;
  `text-fixtures.json` and `syntax-fixtures.json` are golden corpora used by all
  bindings.

### Foundational gaps

- **(a) fixed arity** -- *none*. Values are `Vec`; arity is unrestricted.
- **(b) tree-only model** -- *medium*. Parse output is a forest of trees
  (`LiNo`, `Link`); references are unresolved strings. `(Type: Type Type)` is
  representable as text, but after parsing `Type` inside `values` is a `Ref`
  string with no edge back to the link whose `id` is `Type`. Identity
  resolution, graph construction and cycle semantics are out of scope for the
  library. This is a model limitation, not a restriction on the data.
- **(c) numeric-ID coupling** -- *none*. Ids are strings (`Option<String>`,
  `id = null`), name-first by construction.
- **(d) hardcoded primitives** -- *low*. The separator set and quoting rules are
  in host code (`comments.js:33`, `references.js`), but the grammar is also
  published as `docs/grammar/grammar.lino`. The only semantic primitive is
  `id:`; there is no built-in vocabulary.
- **(e) prose-dependent definitions** -- *low/medium*. Behaviour is normatively
  defined by the JS implementation plus golden fixtures (`parity/README.md`);
  the EBNF and `grammar.lino` lag the package version (0.24.0 / 0.21.1 vs 0.32.0).
- **(f) cycle-intolerant traversals** -- *low*. Parser and formatter are
  recursive over the syntax tree (`nested_format.rs` `write()`, PEG `nestedGroup`),
  bounded only by `maxDepth = 64`. Since input is text, cycles cannot occur at
  this layer; the risk appears only if a consumer feeds a cyclic in-memory graph
  to `format_links`, which has no visited set.

### Best ideas to reuse

- The `id: source target` surface itself, including the indented
  "less parentheses" form:
  ```lino
  link:
    link
    link
  type: type type
  ```
  (both parse today; see `multiline_parser_tests.rs:129` and `binary_notation_tests.rs:70`).
- Inner colons in references (`a:b: c`), N-quote delimiters, `#` comments gated
  on separators, and `~1{hex}` reference literals for binary-addressed identity.
- `rawId` / `quote` / CST metadata for lossless round-trips.
- The less-parentheses formatting contract and `FormatOptions`.
- `docs/grammar/grammar.lino` -- a grammar described in the notation it defines.
- Golden-fixture parity across ten languages (`parity/text-fixtures.json`).

### Proposed migration path onto meta-ontology

- Add (in a consumer layer, not the parser) a resolver that interns every
  `id`/`Ref` string into a link store and returns a graph, so `(type: type type)`
  becomes a self-edge rather than a tree with a dangling string.
- Define the duplet normal form in the formatter: `(id: a b c)` <-> `(id: a (b c))`
  or an explicit sequence link, and expose it as a `FormatOptions` flag.
- Bring `docs/grammar/grammar.lino` up to the current version and make it the
  normative grammar (the fixtures already exist to validate it).
- Keep ids as strings; never introduce numeric ids in the notation layer.

---

## 3. links-client

(Audit performed by a delegated read-only agent; all line citations below were
spot-checked against the clone.)

### Purpose

"Client library for link-cli -- implementation of Links Theory database"
(`README.md`): three ports (JS, Rust, Python) of a thin wrapper that shells out
to the .NET `clink` CLI and layers menu/auth storage services on top of numeric
doublets.

### Key facts

- Versions: `js/package.json` `@link-foundation/links-client` 1.2.0;
  `rust/Cargo.toml` `links-client` 1.0.0; `python/pyproject.toml` `links-client`
  1.0.1 (integration tests "require the external clink 2.2.2 binary").
- Transport is a shell command, not an API: `js/src/services/link-db-service.js:42`
  ``const command = `clink '${query}' --db "${this.dbPath}" ${flags.join(' ')}`;``
  (same pattern in `rust/src/services/link_db_service.rs`,
  `python/links_client/services/link_db_service.py`).
  <https://github.com/link-foundation/links-client/blob/main/js/src/services/link-db-service.js>
- Queries are link-cli substitution queries: create `() ((${source} ${target}))`
  (js:108), read everything `((($i: $s $t)) (($i: $s $t)))` (js:129), delete
  `(((${id}: $s $t)) ())` (js:170).
- Record shape is strictly numeric: `js/src/index.d.ts:1-5`
  `interface Link { id: number; source: number; target: number; }`;
  `rust/src/services/link_db_service.rs:28-34` `pub struct Link { pub id: u64, pub source: u64, pub target: u64 }`.
  clink output is parsed with `/\((\d+):\s+(\d+)\s+(\d+)\)/` (js:88); any
  non-numeric (named) link is silently dropped.
- Sentinel `Any = 0` (`js/src/api/ilinks.js:12`, `python/.../ilinks.py:15`);
  the ILinks wrapper reads all links and filters client-side.
- N-ary input is flattened to anonymous binary chains with synthetic ids:
  `js/src/api/recursive-links.js:15` `this.idCounter = 1000000;`, `:161`
  `currentId = await this.links.create([currentId, item]);`.
- Hardcoded type ids: `js/src/services/link-db-service.js:190`
  `const menuTypeId = 1000;`; `js/src/services/auth-storage-service.js:20-22`
  `USER_TYPE_ID = 2000; TOKEN_LINK_PARENT = 3000; PASSWORD_LINK_PARENT = 4000;`
  (mirrored in Rust and Python). Menu payloads are JSON files under
  `data/menu-items`, not links.
- No `.lino` files and no dependency on `links-notation` in any of the three
  ports; `toLinksNotation` / `parseLinksNotation`
  (`js/src/api/recursive-links.js:213-299`) are hand-rolled and `parseInt`-only.

### Foundational gaps

- **(a) fixed arity** -- *high*. Duplets only, and n-ary input is destructively
  rewritten into anonymous chains (`recursive-links.js:114-167`); the output
  regex `(\d+): (\d+) (\d+)` cannot read anything else.
- **(b) tree-only** -- *high*. `rust/src/api/recursive_links.rs:26-31`
  `pub struct LinkNode { pub link: Link, pub children: Vec<LinkNode> }`; menu
  structure is a tree rooted at `parentId = 0`
  (`js/src/services/menu-storage-service.js:143-148`).
- **(c) numeric-ID coupling** -- *high*. Every signature is `number` / `u64` /
  `int`; ids are insertion-order (`nextId = 1`, `idCounter = 1000000`) or
  hash-derived integers (`auth-storage-service.js:84`). There is no name layer.
- **(d) hardcoded primitives** -- *high*. Type constants `1000/2000/3000/4000`
  and `Any = 0` live in host code in three languages. Whether clink interprets
  `0` as wildcard or as NULL is *uncertain* (not verified here).
- **(e) prose-dependent** -- *medium*. `UNIVERSAL_API.md`, `README.md` and
  docstrings are the only place where `target === 1000` is given a meaning.
- **(f) cycle-intolerant traversals** -- *high*. `delete_link_impl`
  (`recursive_links.rs:145-159`) recurses over `get_children` with neither depth
  guard nor visited set; `build_tree_impl` (`:103-127`) has only `max_depth: 100`;
  JS `getMenuStructure` (`menu-storage-service.js:161`
  `const children = await this.getMenuStructure(itemId);`) and `deleteMenuItem`
  (`:211-214`) recurse without guards. A link `(1: 1 1)` or a two-cycle among
  menu links would not terminate.

### Best ideas to reuse

- The universal read form `((($i: $s $t)) (($i: $s $t)))` and the
  restriction/substitution pair as the only mutation language.
- The ILinks-compatible surface (count/each/create/update/delete with
  restriction arrays) as a minimal kernel API.
- Test gating when the external binary is absent (`itIfClink`,
  `#[ignore = "requires clink to be installed"]`, pytest fail-fast fixture).
- Otherwise this repository is the anti-pattern issue #11 wants to escape.

### Proposed migration path onto meta-ontology

- Replace the numeric `Link {id, source, target}` with name-first references
  parsed by `links-notation` (the parser already accepts `(a: b c)` with any
  string ids); drop the `\d+` regex.
- Move `menu`, `user`, `token`, `password` type markers into a `.lino` file
  loaded at start-up, e.g. `(menu-item: type menu-item)`, instead of
  `1000/2000/3000/4000`.
- Replace recursive `delete`/`getMenuStructure` with worklist traversals that
  carry a visited set, and treat self/cyclic links as legal data.
- Keep n-ary input as explicit sequence links rather than anonymous chains with
  synthetic ids.

---

## 4. ui

(Audit performed by a delegated read-only agent; all line citations below were
spot-checked against the clone.)

### Purpose

"`@link-foundation/ui` is an associative UI framework whose documents,
configuration, styles and animations are written in Links Notation"
(`README.md`); `docs/ARCHITECTURE.md` principle 1: "Links first ... Links
Notation is its only canonical text form." A monorepo (root `package.json`
0.11.31, private) with ~20 packages; the ones relevant here are `ui-links`
0.1.2 (doublet storages), `ui-components` 0.6.1 (contains `links-view`),
`ui-core` 0.1.6 (the UI dialect) and `ui-store` 0.1.0. 469 `.lino` files.

### Key facts

- **ui-links storage is numeric doublets** (`packages/ui-links/src/links.js:72-86`):
  ```js
  export const linkOf = (id, source, target) =>
    Object.freeze({ id, from_id: source, to_id: target });
  export const isAddress = (id) =>
    Number.isSafeInteger(id) && id >= 1 && id <= MAX_ADDRESS;
  ```
  `checkParts` throws `bad-reference` for non-integers. Constants mirror
  doublets-web (`src/constants.js`: `NULL=0`, `ANY=4294967292`, ...).
  <https://github.com/link-foundation/ui/blob/main/packages/ui-links/src/links.js>
- Memory backend `packages/ui-links/src/memory.js:41-47` `Map<number,[number,number]>`,
  `let next = 1;`; `delete` (`:134-148`) `if (id === next - 1) { next--; } else { free.push(id); }`
  -- insertion-order addresses with freed-address reuse, deliberately "as link-cli does".
- **Names are a sidecar**: `src/names.js:10-18` `isName` (excludes `''`, `*`,
  `$...`, pure digits), a two-way Map, one name per link. Alternatively names
  are encoded as doublets in `src/links-names.js` (markers `(r: 0 r)`, `(z: r r)`,
  `(o: r z)`, UTF-16 bits as a right-list; `readText` guarded by `seen`).
- **Types as links** (`src/types.js:1-16`, quoted): "a type points at itself:
  the root `(Type: Type Type)` is a point, a sub-type is `(S: T S)` ... `isA`
  follows sources and `Extends` links, cycles included." `point()` (`:194-200`)
  is `links.update(id, id, id)`; `typeMarkers` (`:186-191`) creates points named
  `'Type'` and `'Extends'`. `isOf` (`:77-96`) is iterative with a `seen` Set.
- Triplets are encoded as doublets with marker points `'Pair'` / `'Nothing'`
  (`src/triplets.js:1-19, 50-53`); Deep (GraphQL/Hasura) rows map to triplets,
  values are "self-typed triplet `(r: r r r)`" (`src/deep-values.js:1-7`).
- Substitution query engine `src/query.js:45-64` `patternOf`: "A pattern is a
  reference or a pair" -- anything other than arity 0 or 2 is `bad-request`.
- `src/lino.js:131-174` `linksFromLino` rejects `values.length !== 2`
  ("Expected (index: source target)") and turns unknown names into points
  (`links.update(id, id, id); names.setName(id, ref)`).
- **links-view (ui-components) is a graph, not a tree**:
  `src/links-view/network-model.js:1` "A network keeps link IDs distinct from
  implicit endpoint point IDs"; `:51` "Incidence edges: links are also vertices,
  allowing cycles and self-reference." Ids are strings, name-first.
  `src/links-view/lino-to-network.js:166-181` documents: `(a: b c)` -> link a;
  `(a: b c d)` -> `a: a->b, a/1: b->c, a/2: c->d`; "`(a: a a)` / cycles |
  References retained without recursive expansion"; "ordinary words are valid
  labels (LiNo has no distinct reference syntax)"; generated ids get `~1, ~2`
  on collision; `maxDepth = 64` for the parser.
  Fixture `packages/ui-components/tests/links-view/fixtures/cycle.lino` is
  literally:
  ```lino
  1: 1 2
  2: 2 1
  ```
- **UI documents (ui-core / ui-store) are trees**: `ui-core/src/check.js:128-157`
  `reachesItself` reports `reference-cycle` as an error; `ui-core/src/walk.js:16`
  "An explicit stack, not recursion"; `ui-store/src/ops.js:202-203` rejects
  moving an element into its own descendants (`'cycle'`); element ids are
  case-sensitive strings unique per document; generated ids `_1, _2, ...` never reused.
- Vocabulary: `docs/spec/vocabulary.lino` (648 lines, 53 kinds) defines the UI
  dialect in lino, but property types (`string`, `boolean`, `any`, `element`,
  `action`, `number`, `dimension`, `url`, `color`, `duration`, `enum`) are
  host-interpreted atoms (`ui-core/src/vocabulary.js`); 57 `description '...'`
  prose strings. `links-view/network-vocabulary.js:4-18` embeds its vocabulary
  as a JS template string.
- `docs/spec/open-questions.md:98-106` explicitly leaves open "how element ids
  and the element tree map onto links-theory doublets": "(a) Each element is a
  doublet `(id kind)` ... (b) keep a separate id-to-address index."

### Foundational gaps

- **(a) fixed arity** -- *medium*. ui-links stores pairs only (`query.js:60-63`,
  `lino.js:136`); triplets exist only via marker encoding. links-view chains
  n-ary values into `a/1`, `a/2` sub-links -- a host-chosen derived encoding.
- **(b) tree / acyclic** -- *low in the link layer, medium in documents*. The
  link layer (`types.js`, `network-model.js`) accepts cycles and self-reference;
  UI documents forbid them (`check.js` `reference-cycle`, `ops.js` `'cycle'`,
  `deep-values.js:51` throws `'Cyclic Deep value'`; `links-names.js` treats a
  cyclic name list as "no name").
- **(c) numeric-ID coupling** -- *high* (ui-links). `isAddress` requires
  `Number.isSafeInteger` >= 1; `memory.js` reuses freed addresses; `index.d.ts`
  types `id/from_id/to_id: number`; names are a side table or bit-encoded lists,
  never the address. links-view's string ids are name-first but disambiguated
  positionally (`~1`, `a/1`). `docs/spec/doublet-provider.md`: "sequential
  1-based ids".
- **(d) hardcoded primitives** -- *medium*. `'Type'`, `'Extends'`, `'Pair'`,
  `'Nothing'` are chosen in JS; `network-vocabulary.js` is a string literal;
  value kinds `string/boolean/any/...` are interpreted in `ui-core/src/vocabulary.js`,
  not defined by links; `deepValueKinds = ['string','number','object']`.
- **(e) prose-dependent** -- *medium*. The encodings `(r: 0 r)`, `(z: r r)`,
  `(o: r z)`, `(S: T S)`, `(r: r r r)` are specified in JSDoc headers and
  `ui-links/README.md`, not as `.lino` definitions stored with the data;
  `vocabulary.lino` leans on `description` strings.
- **(f) cycle-intolerant traversals** -- *low*. Mostly guarded (`seen` sets,
  explicit stacks); residual: `maxDepth = 64` is a cutoff, not a bisimulation;
  `readText` in `links-names.js` / `deep-values.js` abort on cycles.
  *Uncertain*: `ui-links/src/client.js` and `server.js` were not fully read.

### Best ideas to reuse

- **Points as roots**: `point()` = `update(id, id, id)`; `(Type: Type Type)` and
  `(S: T S)` are exactly the "self-definition is a normal link" that issue #11
  asks for, and `isOf`'s seen-set walk over sources + `Extends` is a
  coinductive-style membership test.
- Everything-is-links encodings: names as UTF-16 bit lists under a self-marked
  namespace, triplets and typed values as doublets with marker points -- a
  template for "tiny host kernel + data-defined everything".
- links-view's name-first graph model: "links are also vertices", references
  retained without recursive expansion, structural `linkKey` equality in
  `ui-core/src/links.js:43-48`.
- Vocabulary and conformance fixtures as `.lino` (`docs/spec/vocabulary.lino`,
  `fixtures/cycle.lino`) with cross-language snapshot parity (ui-swift / ui-kotlin).
- Substitution queries as the only mutation language (`query.js:1-17`, atomic,
  dedup by equal link) and `deleteCascade` "no link refers to a deleted address".
- Official parser only, bounded (`maxDepth`, `maxInputSize`), explicit-stack walks.

### Proposed migration path onto meta-ontology

- Promote names from sidecar to identity in ui-links: make `isAddress` accept
  structure-addressed / named references, and derive integer addresses (if
  needed by a backend) as an index, never as the public id.
- Store the marker vocabulary (`Type`, `Extends`, `Pair`, `Nothing`, value
  kinds) as a `.lino` bootstrap file, e.g. `Type: Type Type` / `Extends: Type Extends`,
  loaded by `typeMarkers` instead of string literals.
- Resolve `open-questions.md` option (a): each UI element a duplet `(id kind)`,
  properties as duplets to value links, children via sequence links -- this
  unifies ui-core documents with ui-links storage.
- Replace `reference-cycle` hard errors in ui-core with a declared
  "well-founded" constraint expressed as a link, so cyclic documents are
  rejected by data-level rules rather than by host code.
- Reuse links-view's graph model as the reference in-memory representation for
  the meta-ontology viewer.

---

## 5. meta-language

(Audit performed by a delegated read-only agent; key line citations below were
spot-checked against the clone.)

### Purpose

"A universal, self-describing meta language backed by a links network,
implemented in both Rust and JavaScript with guaranteed feature parity"
(`README.md:1-3`); `docs/vision.md` is the declared authoritative contract ("A
grammar, a parsed document, a semantic annotation and a transformation rule are
all links in one network"). It hosts grammar import/export for ~44 languages,
JS/Rust/Lean/Rocq translation rules, a concept ontology, and an optional
doublets storage adapter.

### Key facts

- Versions: `rust/Cargo.toml` `name = "meta-language"`, `version = "2.1.1"`
  (edition 2024, `unsafe_code = "deny"`), deps `links-notation = "0.22.0"`,
  `doublets = "0.5.0"` (optional), `tree-sitter = "=0.27.0"` plus ~40 grammar
  crates; `js/package.json` `meta-language` 2.1.1, `links-notation 0.22.0`,
  `web-tree-sitter 0.27.0`. **The brief's "Rust crate 0.54" is not what is in the
  repository; the crate is 2.1.1** (RML pins `1.0.0` in Rust and `^0.46.0` in JS).
- Size: 697 `.rs` files under `rust/src`, 344 `.js` under `js/src`, 1,260
  `.lino` files.
- **LinkNetwork model** (`rust/src/link_network.rs`):
  <https://github.com/link-foundation/meta-language/blob/main/rust/src/link_network.rs>
  - `:24-25` `/// Stable identifier for a link inside a [LinkNetwork].` `pub struct LinkId(pub(crate) u64);`
  - `:201-207` `/// A link is an n-tuple of references to other links.`
    `pub struct Link { id: LinkId, references: Arc<[LinkId]>, metadata: LinkMetadata }`
  - `:233-241` `pub struct LinkNetwork { next_id: u64, links: BTreeMap<LinkId, Arc<Link>>, terms: BTreeMap<Arc<str>, LinkId>, concept_syntax, strings }`;
    `new()` starts `next_id: 1`; `:961-965` `allocate_id` is `self.next_id += 1`.
  - `:90-99` `LinkMetadata { link_type: Option<LinkType>, named, term, definition, language, span, flags }` --
    the human word (`term`) is metadata, not identity (good), but identity is the
    counter, not structure.
  - `:46-64` hardcoded `pub enum LinkType { Link, Reference, Relation, Language, Grammar, Type, Concept, Syntax, Field, Trivia, Token, Document, Semantic, Region, Object }`.
  - `:804-806` `find_term` -- one name maps to one id, last writer wins (`:916`).
  - JS mirror `js/src/network.js:92-96` `this._links = new Map(); this._nextId = 1; this._terms = new Map(); // Named points interned by exact term, as Rust's terms table`;
    `js/src/primitives.js:52` `class LinkId` rejects anything but an exact
    positive safe integer.
- Arity is n-ary (`insert_link<const N>`, `insert_dynamic_link(&[LinkId])`);
  0-ary leaves are common.
- Self-reference: `insert_typed_point` (`:841-884`) builds
  `references: Arc::from(vec![id])` (`:873`) -- a point is a self-loop. The lino
  parser (`rust/src/lino_parser.rs:11`) resolves "shared, recursive and forward
  references".
- **No canonical form / dedup at the network level**: every insert allocates a
  fresh id; identical references + metadata yield distinct ids; only strings are
  interned. Bisimulation exists only in grammar merge (below).
- **Self-description roots are a Rust table**, `rust/src/self_description.rs:9-78`
  `SELF_DESCRIPTION_ROOTS`: `link -> ["reference","reference"]`,
  `reference -> ["link","link"]`, `Type -> ["Type","Type"]`, `point -> ["point","point"]`,
  `concept -> ["link","language"]`, etc. (13 roots). `definition_expression`
  (`:80-87`) renders the *string* `"(Type: Type Type)"` into
  `metadata.definition`; `LinkNetwork::self_describing()` (`link_network.rs:264-295`)
  inserts each root as a self-referential point carrying that string, then a
  separate `Relation` link `[root_id, ref_ids...]`. A JS equivalent of
  `self_describing()` was **not found** by grep in `js/src` (*uncertain*).
- Repo-wide grep for `link: link link` / `type: type type` / indented
  `X:\n  X\n  X`: **no matches** in any `.lino`, `.rs`, `.js`, `.md`. The only
  occurrences of `(Type: Type Type)` are the string in `self_description.rs` and
  `docs/case-studies/issue-3/proposed-issues/12-self-description-roots.md:19-20`
  ("Seed the 'common roots of common ontologies' from relative-meta-logic's
  `(Type: Type Type)` self-referential root").
- **lino usage** (three dialects, none the indented name-first style):
  1. Canonical numeric dumps `(N: refs (meta: (t: ...) (n: 1) (term: ...) (def: ...) (lang: ...)))`,
     e.g. `rust/src/data/foundation-models.lino:1`
     `(1: 4 39 762 915 958 978 (meta: (t: semantic) (n: 1) (term: object%20value) (lang: meta-language%20structured%20data)))`;
     `parity/naming/canonical-concepts.lino` is 330,714 lines of this.
     `rust/src/lino_serialization.rs:100` `"top-level statement must be an identified link"`,
     `:103` `LinkId(parse_u64(id)?)` -- **ids must be integers**.
  2. Grammar S-expressions, `rust/src/data/native-grammars/*.lino`
     (`(grammar (start document))`, `(rule document normal (seq ...) (concept grammar.document))`).
  3. Named-record parens, `rust/src/data/reference-operations.lino:1`
     `(allocate-reference-cell: (kind reference) (primitive allocate-reference-cell) ...)`.
- Multi-format translation: grammar IR (`rust/src/grammar/mod.rs`; import
  abnf/antlr/bnf/ebnf/gbnf/lark/pest/tree-sitter, emit those plus peggy and JS/Rust
  parsers); code translation JS <-> Rust <-> Lean <-> Rocq through a "checked
  portable core" (`rust/src/translation/mod.rs`); `TranslationRuleSet` template
  language (`docs/translation-rules.md`: `{name}`, `{name:text}`, `{*name|sep}`,
  `{?name}...{/name}`; "Cyclic fallback declarations are safe; each target is
  visited at most once"). Rule bodies are `.lino` data, but the rule vocabulary
  is Rust consts (`rust/src/translation_rules.rs:14-22` `RULE_SET_TERM = "translation-rule-set"`, ...).
- Rust/JS parity: `parity/language-features.lino` manifest (4,892 lines);
  `js/scripts/check-js-rust-parity.mjs` requires every `pub mod` in
  `rust/src/lib.rs` to be classified `"ported"` or `"rust-only"`; ~20
  `generate-*.mjs --check` / `build-*.mjs --check` drift gates in `js/package.json`
  and `.github/workflows/js.yml`; `parity/fixtures/*.lino|json` consumed via
  `include_str!` in Rust tests; `AGENTS.md`: "JavaScript first ... Never compile
  Rust locally."
- Doublet storage is an adapter only: `rust/src/storage/doublets.rs:27`
  `TAG_REFERENCE = u64::MAX - 1_025`, each n-ary link becomes a header doublet
  plus one `(TAG_REFERENCE, position) -> reference` doublet per element.
- Vendored meta-theory: `parity/sources/associative-stack/link-foundation/meta-theory/.../archive/0.0.2/article.md`
  ("A doublet-link is represented by a duplet (2-tuple) of references to links"),
  `parity/associative-stack-audit.lino:991` `Theorem meta_network_is_duplet_network`.

### Foundational gaps

- **(a) fixed arity** -- *none*. The core is n-ary; duplets are only an encoding
  target in the storage adapter.
- **(b) tree / acyclic** -- *low*. No acyclicity check found; points are
  self-loops by construction; `from_lino` tolerates forward references because
  references are raw `u64`. Cycles survive but have no structural meaning (no
  bisimulation on links).
- **(c) numeric-ID coupling** -- *high*. `LinkId(u64)` + `next_id` counter in
  both runtimes; `to_lino`/`from_lino` hard-require integer ids; hundreds of
  thousands of lines of shipped `.lino` are addressed by counter ids; the
  `terms` index is secondary and last-writer-wins. No structure-addressed
  identity, no hash-consing, no dedup of structurally identical links.
- **(d) hardcoded primitives** -- *high*. `LinkType` enum (15 variants),
  `SELF_DESCRIPTION_ROOTS` (13 roots as `&'static` Rust), `LinkFlags` bit layout,
  translation-rule vocabulary consts, projection role strings
  (`rust/src/network_projection.rs:30-57`), `FORMER_CONCEPT_IDS`
  (`rust/src/concept_ontology.rs:28-42`), lino meta keys `t/n/term/def/lang`.
  The repository's own proposal
  `docs/case-studies/issue-3/proposed-issues/12-self-description-roots.md`
  acknowledges the roots are "not yet materialized as a seeded network".
- **(e) prose-dependent** -- *high*. `definition: Option<Arc<str>>` carries
  English or pseudo-lino strings: `"(Type: Type Type)"` is a string built by
  `definition_expression`; `insert_field` (`link_network.rs:614-624`) writes
  "A field label names a relation between links."; the JSON-like data encoding
  stores every scalar as `def:` text. Meaning lives in strings the network
  cannot inspect, contrary to `docs/vision.md`'s "None of them lives in ... an
  opaque string payload".
- **(f) cycle-intolerant traversals** -- *low / partially uncertain*. Text
  reconstruction is span-sorted and flat (`link_network.rs:520-546`,
  `network.js:688-700`); guarded recursions in `rust/src/transform.rs:620-658`
  (`visited: BTreeSet<LinkId>`), `js/src/translation-renderer.js:44-50, 96-102`,
  `js/src/substitution.js:160-166`. `query.rs`, `substitution.rs`,
  `network_projection.rs`, `js/src/query.js` show no cycle vocabulary and were
  not read in full -- *uncertain* whether they recurse through references.

### Best ideas to reuse

- **Greatest bisimulation by partition refinement**, already implemented in
  both runtimes for grammar merge: `rust/src/grammar/merge/group.rs:734`
  ("Greatest structural bisimulation by partition refinement"),
  `rust/src/grammar/merge/mod.rs:34` `GRAMMAR_MERGE_METHOD = "recursive-structural-bisimulation"`,
  `js/src/grammar-merge.js:496`. This is exactly the algorithm issue #11 needs,
  applied to grammar rules; it can be lifted to links for structure-addressed
  identity.
- The 13 self-description roots (`link: reference reference`,
  `reference: link link`, `Type: Type Type`, `point: point point`, ...) as a
  seed vocabulary to port into `.lino`.
- `insert_typed_point` -- self-loop as identity anchor.
- Generated-data drift gates (`--check`) and the `pub mod` -> manifest parity
  gate as a cheap cross-language discipline.
- Lossless `to_lino`/`from_lino` isomorphism contract with `(meta: ...)` sublinks
  and percent-encoded payloads.
- `LinkStore` trait + doublets adapter (`rust/src/storage.rs`) as a worked
  example of projecting n-ary links onto a doublet store.
- `TranslationRuleSet` template language for rendering links into any syntax.

### Proposed migration path onto meta-ontology

- Introduce structure-addressed identity: hash-cons / bisimulation-canonicalise
  links on insert (reusing the grammar-merge partition refinement), and make
  `LinkId` an implementation detail behind name/structure lookup.
- Allow `to_lino`/`from_lino` to emit and accept **named** ids
  (`Type: Type Type`) in addition to integers; move
  `SELF_DESCRIPTION_ROOTS` into a bootstrap `.lino` file loaded by
  `self_describing()` and port the same file to JS.
- Replace `definition` prose with links: `(Type: Type Type)` should be the
  link, not a string on a link; keep human text only as attached labels.
- Turn `LinkType`, translation-rule vocabulary and projection roles into links
  in the same network (they are already strings at the boundary).
- Add explicit cycle tests for `query`/`substitution` traversals, or document
  them as flat.

---

## Summary table

| Repo | Gaps found | Severity | Recommended issue title |
|------|-----------|----------|-------------------------|
| relative-meta-logic | (a) low, (b) high, (d) high, (e) medium, (f) low; (c) none | **medium-high** | "Load foundations/aggregators/root constructs from `lib/self/*.lino` instead of host tables; give `Node` structure-addressed identity" |
| meta-language | (b) low, (c) high, (d) high, (e) high, (f) low/uncertain; (a) none | **high** | "Structure-addressed (bisimulation) link identity and named ids in canonical lino; move `SELF_DESCRIPTION_ROOTS` and `LinkType` into `.lino` data" |
| links-notation | (b) medium, (d) low, (e) low/medium, (f) low; (a)(c) none | **low** | "Add an optional reference resolver producing a graph (self-edges for `type: type type`) and sync `grammar.lino` to the current version" |
| links-client | (a) high, (b) high, (c) high, (d) high, (e) medium, (f) high | **high** | "Replace numeric-only `Link {id,source,target}` and `1000/2000/3000/4000` type constants with name-first lino links; add cycle-safe traversals" |
| ui | (a) medium, (b) low/medium, (c) high, (d) medium, (e) medium, (f) low | **medium** | "ui-links: promote names from sidecar to identity and store `Type`/`Extends`/`Pair`/`Nothing` and value kinds as `.lino` bootstrap data" |

### Cross-cutting observations

- Only two repos already treat self-definition as normal data at the link
  layer: `ui` (`ui-links/src/types.js` `(Type: Type Type)`, `(S: T S)`,
  `point() = update(id, id, id)`; `links-view` graph model with `cycle.lino`)
  and `relative-meta-logic` (`(Type: Type Type)`, `(s: s is s)` examples).
  `meta-language` has the same idea (`SELF_DESCRIPTION_ROOTS`, self-loop points)
  but as Rust code and prose strings.
- Numeric insertion-order identity is the dominant model in the storage layers
  (`meta-language` `LinkId(u64)`, `ui-links` `isAddress`, `links-client`
  `Link {id: number}`); name-first identity is the rule only in the notation
  layer (`links-notation`), in RML's evaluator (`HashMap<String,_>`) and in
  `links-view`.
- The one existing bisimulation implementation (`meta-language` grammar merge)
  is the natural seed for the meta-ontology's cycle-tolerant identity.
- The indented less-parentheses form `link:\n  link\n  link` is parseable by
  `links-notation` today but appears in **no** shipped `.lino` data of any of the
  five repos (checked with a multi-line grep over every `.lino` outside
  `node_modules`); the parenthesised `(Type: Type Type)` appears in RML examples
  and docs (`examples/self-reasoning.lino`, `examples/dependent-types.lino`,
  `docs/KERNEL.md`, ...), in `links-notation` tests, as a Rust string in
  `meta-language`'s `self_description.rs`, and in `ui-links` code comments.
