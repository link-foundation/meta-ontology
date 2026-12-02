# Roadmap

A staged plan for **meta‑ontology**: a public‑domain ontology that describes
itself, with a frozen duplet‑link kernel under it, shipped as a library, a
CLI, a WebAssembly package, a microservice and a web application.

The requirement IDs (`R1` … `R35`) refer to [REQUIREMENTS.md](REQUIREMENTS.md).
R1–R17 come from [issue #1](https://github.com/link-foundation/meta-ontology/issues/1),
R18–R25 from [issue #11](https://github.com/link-foundation/meta-ontology/issues/11),
R26–R35 from the review of pull request #12.

## How the milestones fit together

Milestone M6 was written after M0 but sits *under* everything else: it is the
kernel that gives the dictionary of M0 a meaning that can be computed. The
milestones that are still open (M1–M5) are planned on top of it and no longer
on the first prototype alone.

```
            M6  frozen duplet-link kernel, theories as data      (done)
             │    src/kernel, src/import, networks/, wasm/, js/
             │
   M0 ───────┤  dictionary of prime concepts, library, CLI, CI   (done)
   catalog ──┤  catalog contract and ingestion (issue #5)        (done)
             │
   M1 ───────┤  dictionary hardening                             (partial)
   M2 ───────┤  more languages, more mappings                    (partial)
   M3 ───────┤  HTTP microservice over the dictionary and the kernel API
   M4 ───────┤  web application on the kernel's WebAssembly package
   M5 ───────┘  hardening, governance, 1.0.0
```

## Status legend

- ✅ done
- 🚧 partial; what is missing is said in the row
- ⏳ planned, not started

## Milestone M0 — Bootstrap (pull request #2) ✅

| ID | Item | Status |
|---|---|---|
| R7 | `links-notation` for data storage | ✅ |
| R8 | CLI uses `lino-arguments` | ✅ |
| R10 | Library crate with the `Ontology` / `Concept` API | ✅ |
| R11 | CLI binary with `list`, `show`, `check-words` | ✅ (`serve` is M3) |
| R2 | The 65 NSM primes | ✅ |
| R3 | Self‑referential primes (`link`, `thing`, …) with cross‑ontology mappings | ✅ |
| R4 | Network structure (a cycle is present) | ✅ |
| R5 | Self‑describing: every word is a concept or an allowed word | 🚧 kept by CI for `README.md` and by a test for every definition in `data/`; the other documents are not checked yet (M1) |
| R6 | CI word‑coverage check | ✅ |
| R14 | Multiple definitions per concept | ✅ |
| R15 | Unlicense in `Cargo.toml` | ✅ |
| R16 | `REQUIREMENTS.md`, `ROADMAP.md`, `docs/plan/` | ✅ |
| R17 | Case study `docs/case-studies/issue-1/` | ✅ |
| R1 | Survey of popular ontologies | ✅ (and imported, R28) |
| R9 | `lino-objects-codec` integration | 🚧 the `codec` feature is reserved; the crate is not on crates.io |
| R12 | Microservice | ⏳ (M3) |
| R13 | WASM + React web app | ⏳ (M4); the WASM core exists (M6) |

## Catalog contract and ingestion (issue #5, pull request #6) ✅

Not one of the original milestones; listed because later work builds on it.
A versioned catalog contract over the dictionary (stable ids, typed
relationships, provenance, governance, validation diagnostics), a verified
`meta-language` links network with immutable snapshots, a generated JSON
Schema with validated round trips, deterministic import plans, ranked search,
and a fixture‑backed ingestion contract. See
[`docs/case-studies/issue-5/`](docs/case-studies/issue-5/).

## Milestone M6 — Frozen trust kernel (issue #11, pull request #12) ✅

Goal: an unrestricted, self‑defining duplet‑link core with every theory as
data. Detailed checklist in
[`docs/plan/08-trust-kernel.md`](docs/plan/08-trust-kernel.md); every
requirement with its verification in
[`docs/case-studies/issue-11/requirements-and-solutions.md`](docs/case-studies/issue-11/requirements-and-solutions.md).

| ID | Item | Status |
|---|---|---|
| R18 | Frozen kernel: store, match, bisimulate, evaluate (`src/kernel/`); importers outside it (`src/import/`) | ✅ |
| R19 | Single duplet primitive, self‑definition, multiple inheritance (`networks/kernel/bootstrap.lino`) | ✅ |
| R20 | RDF/RDFS, OWL 2 RL, ZFC, AFA, dependent type theory as `.lino`, each with a conformance suite | ✅ |
| R21 | Data‑driven `merge` with provenance and context isolation, pattern typing, bisimulation prover, four‑valued evaluator with explicit `unknown` | ✅ |
| R22 | Name‑first identity, canonical hashing, lossless rendering of every shipped network into `ru` and `es` | ✅ |
| R23 | Self‑hosted operational semantics, conformance corpus, one JSON API, Rust/WASM/JS parity in CI, the npm package `meta-ontology-kernel` | ✅ built, packed and checked in CI; 🚧 not uploaded to the npm registry (needs the registry credentials of the organisation) |
| R24 | Ecosystem audit and one issue filed per affected repository | ✅ |
| R25 | Case study `docs/case-studies/issue-11/` | ✅ |
| R26 | Foundations as data: the simple core by default, five more shipped, the default itself redefinable | ✅ |
| R27 | The ontology proves eleven theorems about itself (`networks/theorems/self.lino`, `kernel entails`) | ✅ |
| R28 | Importers for nine ontology formats; the ontologies of R1 imported from their published files and merged with provenance, the large dumps merged on disk | ✅ for nine of the ten; 🚧 limits below |
| R29 | One definition per name; a definition of several links is one `and` group in four spellings; `kernel lint` in CI | ✅ |
| R30 | The dictionary is written in the kernel's notation and read by the kernel; one word per concept per language; these documents | ✅ |
| R31 | A definition and a description are different links: descriptions indented under the one definition in every file, writer and importer; a union type under `or`; slips refused with a message | ✅ |
| R32 | The replaced notations and practices recorded as bad, better and best with the reasons ([`lessons.md`](docs/case-studies/issue-11/lessons.md)) | ✅ |
| R33 | Every choice about meaning is a replaceable network: foundations, rules, policy, alignments, lexicons, the table of prefixes (`--prefix-table`), grammars and the parser | ✅ |
| R34 | `kernel export` to N‑Triples, N‑Quads, Turtle and JSON‑LD, reading back as the same links; `kernel merge --spill` merges on disk, one input at a time | ✅ |
| R35 | Plain text imported as tokens between positions; a chart parser written as six rules; grammars of English, Russian, Spanish and arithmetic as data | ✅ for the mechanism; 🚧 the grammars are small samples, not coverage of a language |

**Exit criteria for M6 (met):** `meta-ontology kernel conformance networks/conformance -n networks`
and `node js/conformance.mjs` pass the same corpus; `node js/parity.mjs`
reports zero differences; `meta-ontology kernel lint networks data` reports no
name defined twice; the audit lists one filed issue per affected repository.

**Limits of R28, stated exactly** (details in
[`docs/case-studies/issue-11/popular-ontologies.md`](docs/case-studies/issue-11/popular-ontologies.md)):

- BabelNet is not imported: its data is served only after registration and
  under a non‑commercial licence.
- The merge in memory holds every input at once and did not fit the 3.1 GB
  of the machine the run had with the Gene Ontology added; the merge on disk
  (`--spill`) merged every imported source, English WordNet, OpenCyc and the
  Gene Ontology included, into one network of 13,886,351 facts in 14 min at
  1.6 GB, with no conflict and every name defined once.
- ConceptNet was read as a slice of its assertion table and Wikidata as a
  sample of entities; their full dumps were not downloaded.

## Milestone M1 — Make the dictionary solid 🚧

Goal: deepen the dictionary without expanding scope. (This milestone was
first called "make the kernel solid"; the word *kernel* now means
`src/kernel/`.)

| Item | Status |
|---|---|
| The seven seed words of the core (`link`, `type`, `concept`, `term`, `object`, `class`, `merge`) are concepts with definitions | ✅ |
| No word is both a concept and an allowed word | ✅ (test `no_concept_is_also_an_allowed_word`) |
| Every word of every definition in `data/` is a concept or an allowed word | ✅ (test `every_word_of_a_definition_is_a_concept_or_an_allowed_word`) |
| `check-words` tests for the passing and the failing path | ✅ |
| Every word used inside `data/` is itself a concept (no allow‑list needed for the data folder) | ⏳ `data/allowlist-english.lino` still lets common English words through |
| A stricter tokenizer: contractions, hyphenation, irregular plurals, a CommonMark parser instead of line patterns | ⏳ |
| `check-words` in CI over every Markdown file, not `README.md` alone (`check-words .` reports about 3,500 distinct words today, most of them in the changelog and the research notes) | ⏳ |
| `check-words` over Rust doc comments and over the other languages of the lexicons | ⏳ |
| `meta-ontology dot` / `graph --json` for drawing the dictionary | ⏳ superseded in part: `kernel normalize -n data` already prints the dictionary as links for any tool that reads `.lino` |

**Exit:** `data/` needs no allowed English word; the scanner reads every
documentation file of the repository.

## Milestone M2 — More languages, more mappings 🚧

Goal: deliver the full breadth of R2 and R3.

| Item | Status |
|---|---|
| Exponents of all 65 primes in `en`, `es`, `ru`, in the script of each language, as kernel lexicons | ✅ |
| Kernel lexicons naming every word of the shipped networks in `ru` and `es` | ✅ (M6) |
| Mappings to Schema.org, OWL, RDF/RDFS, SKOS, SUMO, Wikidata, Cyc, Dublin Core and FOAF, under the names the importers write | ✅ |
| The mappings are joined by the alignment network, so mapped classes are provably one class | ✅ for the top classes (`networks/alignments/upper.lino`); ⏳ below the top |
| Exponent tables for the other seventeen of the twenty most spoken languages; `coverage provisional` where no authoritative table exists | ⏳ |
| `meta-ontology mappings <name>` | ⏳ `show <name>` lists them today |

**Exit:** all 65 primes have exponents in twenty languages; every mapped
concept is aligned with its counterparts by data the kernel can prove with.

## Milestone M3 — Microservice (R12) ⏳

Goal: serve the ontology over HTTP.

- A `meta-ontology-server` binary (or a `server` feature) using `axum` +
  `tokio`.
- Dictionary endpoints: `GET /healthz`, `GET /concepts`, `GET /concepts/:id`,
  `GET /neighbors/:id`, `GET /search?q=`.
- Kernel endpoint: `POST /kernel` takes the same JSON request the CLI
  (`meta-ontology kernel api`) and the WebAssembly module take, and returns
  the same response. Nothing is re‑implemented: the handler calls
  `kernel::api::run_json`.
- Content negotiation: `application/json` (default) and `text/lino` via
  `Accept`.
- Dockerfile and a smoke‑test workflow.
- Plan: [`docs/plan/05-microservice.md`](docs/plan/05-microservice.md).

**Exit:** a running container answers all endpoints; the parity script runs
against the service and reports zero differences.

## Milestone M4 — Web application (R13) ⏳

Goal: see and explore the ontology in a browser.

- The core is the package in `js/` (`meta-ontology-kernel`): the kernel
  compiled to WebAssembly with a loader that has no dependencies. It is the
  "same Rust core compiled to WebAssembly" that R13 asks for, and it exists.
- A `web/` directory with `vite` + React: a graph view of concepts and links
  with cycles emphasised, a concept panel (definitions, mappings, exponents),
  search, a language switcher that renders through the lexicons, and a proof
  view that shows the trace the kernel returns.
- Deployed to GitHub Pages alongside the existing `cargo doc` artefact.
- Plan: [`docs/plan/06-web-app.md`](docs/plan/06-web-app.md).

**Exit:** `https://link-foundation.github.io/meta-ontology/app/` shows the
graph; the existing docs page still works.

## Milestone M5 — Hardening, polish, governance ⏳

- The schema of the dictionary as pattern types of the kernel, so that
  `validate` checks `data/` with rules that are themselves `.lino`.
- Upload of the npm package and of the crate's kernel documentation with each
  release.
- Performance: benchmark the loader and the closure on the full data set.
- Stability: stabilise the public Rust API; release `1.0.0`.
- Contributor experience: a scaffold for a new concept; starter `.lino`
  files.
- Documentation rendered in each language that has a lexicon.

## Out of scope

The following are *not* in the roadmap unless re‑opened:

- A complete OWL DL reasoner or proof assistant. M6 added bounded rule‑based
  inference (OWL 2 RL, set‑theory membership rules, a demand‑driven dependent
  type checker) as `.lino` data over the frozen kernel; full
  description‑logic reasoning remains out of scope.
- Editing the ontology through the web UI (read‑only).
- Hosting a SPARQL endpoint.
- Committing the text of imported ontologies: each keeps the licence of its
  publisher; the repository holds the importers, the list of addresses and
  the measurements.
