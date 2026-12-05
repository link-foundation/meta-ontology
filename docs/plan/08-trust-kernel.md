# 08 — Frozen trust kernel (issue #11, milestone M6)

Detailed instructions for the duplet-link trust kernel delivered in
[PR #12](https://github.com/link-foundation/meta-ontology/pull/12). The
specification is [`docs/case-studies/issue-11/architecture.md`](../case-studies/issue-11/architecture.md);
this file is the checklist.

## Kernel (`rust/src/kernel/`)

- [x] `term.rs` — `Term`, `Duplet`, left-nested lists, lino round trip;
  terms are immutable and share their parts, so a copy is a reference.
- [x] `notation.rs` — the reader and the writer: a definition and the descriptions indented under it are different links; the four spellings of an `and` or `or` group; comments, blank lines, `\r\n`; refuses an empty definition, a group under a bare name, a keyword between plain names, values after a group and tab indentation.
- [x] `network.rs` — facts with context and serial; id/source/target/head/property indexes; load from files, directories, `name=path`; `lint` (a name defined twice).
- [x] `pattern.rs` — unification, conjunctive joins, typing closure, pattern (shape) typing.
- [x] `rules.rs` — rules as data, semi-naive forward chaining, bounds, provenance of derived facts.
- [x] `bisimulation.rs` — partition refinement, structural/named modes, sha256 hash, equivalence proofs with trace.
- [x] `foundation.rs` — the registry of foundations: every word the kernel reacts to, the truth values, the bounds and the closed-world switch are bound by data.
- [x] `prover.rs` — Belnap FOUR evaluation, context restriction, `proven`/`refuted`/`unknown` with reasons; `entails` over every matching link.
- [x] `merge.rs` — policy from data, context isolation, provenance records.
- [x] `rewrite.rs` — lexicons from data, lossless/complete rendering checks, a foundation rewritten with the network.
- [x] `conformance.rs` — `.lino` suites with `case`/`given`/`include`/`bounds`/`expect`.
- [x] `api.rs` — JSON API, `API_VERSION`, `KERNEL_VERSION`.

## Importers (`rust/src/import/`, outside the kernel)

- [x] `turtle.rs` (Turtle, N-Triples, N-Quads), `rdfxml.rs`, `jsonld.rs`, `kif.rs`, `wikidata.rs`, `conceptnet.rs`, `framenet.rs` — nine formats, listed by `kernel formats`.
- [x] `text.rs` — plain text, read into tokens between positions for the parser of `networks/grammar/`.
- [x] `names.rs` — an address becomes `prefix.LocalName`; `prefixes.rs` reads the table of prefixes, which is the network `networks/prefixes/well-known.lino` and is replaced by `--prefix-table`.
- [x] `export.rs` — `kernel export` writes a network as N-Triples, N-Quads, Turtle or JSON-LD, links that are not triples written whole, and reads back as the same links.
- [x] `spill.rs` — `kernel merge --spill`: the merge on disk, one input at a time.
- [x] Every imported fact keeps the name of its source as its context.

## Data (`networks/`)

- [x] `kernel/bootstrap.lino` — English-seeded self-defining vocabulary.
- [x] `kernel/foundation.lino` — the default foundation `core`, as data.
- [x] `foundations/{closed-world,kleene,paraconsistent,small,symbolic}.lino` — five more foundations.
- [x] `rules/{typing,membership,lists,alternatives}.lino`.
- [x] `theories/{rdf,owl2,zfc,afa,dtt}.lino`.
- [x] `alignments/upper.lino` — the top classes of the published ontologies, joined.
- [x] `policies/merge.lino`.
- [x] `prefixes/well-known.lino` — the table of prefixes the importers use, replaceable.
- [x] `grammar/parser.lino` — a chart parser as six rules; `grammar/{en,ru,es,arithmetic}.lino` — grammars as data.
- [x] `lexicon/{ru,es}.lino` — every word of every shipped network.
- [x] `semantics/operational.lino` — self-hosted description of the kernel.
- [x] `theorems/self.lino` — eleven theorems the ontology proves about itself.
- [x] `conformance/*.lino` — fifteen suites, 89 cases, 611 checks.
- [x] One definition per name in every file of `networks/` and `data/` (`kernel lint`, kept by a test), and no two files of one corpus define a name differently.
- [x] What describes a name is indented under it and is not part of its definition; `and` stands only where a definition needs several links (premises and conclusions), and a union type is defined with `or`. The earlier forms and why they were replaced: [`lessons.md`](../case-studies/issue-11/lessons.md).

## Hosts

- [x] CLI `meta-ontology kernel …` (`rust/src/kernel_cli.rs`, `rust/src/kernel_cli/args.rs`).
- [x] WASM crate `rust/wasm/` (`kernel_alloc`, `kernel_run_json`, `kernel_free_result`).
- [x] npm package `js/` (`kernel.mjs`, `networks.mjs`, `conformance.mjs`, `parity.mjs`, `pack-check.mjs`, tests).
- [x] CI job "Kernel Parity (Rust/WASM/JS)": the corpus through WebAssembly, the same requests to both builds, the packed tarball unpacked elsewhere and asked.

## The dictionary on the kernel

- [x] `data/` is written in the notation of `networks/` and read by `kernel::notation::parse_document`.
- [x] Mappings name foreign terms the way the importers write them.
- [x] Exponent tables are kernel lexicons.

## What the first version left open, and where it stands

- [x] The Russian and Spanish lexicons cover every shipped network, so
      `render` of a whole theory is complete and lossless.
- [x] The WebAssembly module is an npm package, built and checked in CI.
- [ ] Upload of that package to the npm registry — blocked: it needs the
      registry credentials of the organisation for first publication. Issue #25
      adds a checksum-addressed release archive and prepares npm trusted
      publishing; see [JavaScript releases](../ci-cd/javascript-releases.md).
- [x] Blank lines and `#` comments are handled by the kernel's reader. The
      limits of `links-notation` that remain (compound ids, a tab read as no
      indentation, a group continued on the next line) are reported
      upstream and listed in
      [`notation.md`](../case-studies/issue-11/notation.md).
