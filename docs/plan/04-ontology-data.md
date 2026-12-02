# 04 — Ontology data files

Goal: pin down how the `.lino` files under `data/` are organised, so
contributors and the loader agree.

The dictionary is written in the notation of `networks/` and is read by the
kernel's reader. There is one notation in this repository; the decision and
the spellings that were compared are in
[`docs/case-studies/issue-11/notation.md`](../case-studies/issue-11/notation.md).

## Folder layout

```
data/
├── primes/
│   ├── nsm.lino                   # the 65 NSM primes
│   └── exponents/
│       ├── en.lino                # English exponents
│       ├── es.lino                # Spanish
│       └── ru.lino                # Russian
├── concepts/
│   └── core.lino                  # self-referential concepts and their mappings
├── catalog.lino                   # catalog concepts, governance, relationships
├── allowlist.lino                 # proper nouns and terms that need no concept
└── allowlist-english.lino         # common English words
```

Published ontologies are not copied into `data/`. They are read from their
own files by the importers (`meta-ontology kernel import`), and a mapping
names a foreign term the way an importer writes it.

## File grammar

Every statement is one link, `subject: predicate object…`, and **a name is
defined once**. What holds together for one name is written as an indented
`and` block:

```
thing:
  and
    concept thing
    label Thing
    origin lino
    definition thing is something or someone
    definition thing is the most general kind of concept
    mapping schema.Thing
    mapping owl.Thing
```

A name with a single statement stays on one line (`link: related concept`).
Writing the same name on two lines is reported by `meta-ontology kernel lint
data`, and a test keeps the shipped files clean. Indentation is spaces; a
file indented with tabs is refused. `#` starts a comment.

### Concept declaration

- `concept thing` declares the concept; the subject is the canonical
  identifier, lowercase, optionally with `-` or `_`.
- `label Thing` — one human‑readable label; several words are written as
  they are (`label a long time`).
- `origin lino` — where the concept comes from (`lino`, `nsm`,
  `openmetadata`, …).
- `category substantive` — the NSM category, where there is one.
- `allolex …`, `alias …` — other forms of the word.
- Any number of `definition …` statements; each word of a definition is a
  concept or an allowed word.
- `owner …`, `classification …`, `tag …`, `lifecycle …` — governance.

### Statements about a concept in another file

A definition without `concept …` adds to a concept declared elsewhere, so
`catalog.lino` can add governance to `thing` without redefining it:

```
thing:
  and
    owner link_foundation
    classification public
    defines concept
```

### Relationships

A statement that is not a field is a typed relationship between two
concepts: `defines concept` above, or `link: related concept`.

### Mappings

```
    mapping schema.Thing
    mapping wd.Q35120
    mapping sumo.Entity <
```

A mapping stands inside the definition of its concept. The foreign name is
the one the importers write: a well‑known prefix, a dot, the local name
(`schema.Thing`, `owl.Thing`, `rdfs.label`, `wd.Q35120`, `wdt.P31`,
`sumo.Entity`, `skos.Concept`, `dcterms.identifier`, `foaf.name`). The
prefixes are `meta_ontology::import::names::WELL_KNOWN`, and a test refuses a
mapping whose prefix is not in that table. An optional last word gives the
kind: `~` equivalent (the default), `<` narrower than, `>` broader than.

Because the names are the importers' names, a mapping and an imported
ontology meet in the same link, and `networks/alignments/upper.lino` lets the
kernel prove that the mapped top classes are one class.

### Exponents

An exponent table is a kernel lexicon, the same shape as
`networks/lexicon/*.lino`:

```
ru:
  and
    lexicon ru
    label Russian
    coverage full
ru.i: я i
ru.you: ты you
```

`ru.i: я i` reads "in `ru`, the word for `i` is `я`". The word is written in
the script of its language. `coverage full` or `coverage provisional` says
how much of the table rests on a published NSM source.

### Allowed words

```
github: allowlist proper noun GitHub
the: allowlist english article
```

The words after `allowlist` are the reason, and a reason is required — it
keeps the list honest.

### The earlier spelling

Files written as records, `(thing (label Thing) (definition …))`, still load
and mean the same, and one file may mix both spellings. The shipped files
use the statement form only.

## Validation rules

Each rule is kept by a test over the shipped files
(`tests/unit/dictionary.rs`, `tests/integration/kernel.rs`):

1. A name is defined once per file (`kernel lint data`). Statements about
   one concept that stand in several files are joined; the same mapping
   stated twice is one mapping.
2. Every word of a definition is a concept or an allowed word; cycles are
   *fine*.
3. A mapping names a foreign term under a well‑known prefix, and each of the
   ten circular concepts of R3 has at least one mapping.
4. An exponent table declares its language with `lexicon <code>` and writes
   its words in the script of that language; a concept has one word per
   language.
5. No word is both a concept and an allowed word.
6. The result does not depend on the order in which the files are read:
   the exponent tables sort before the primes they name and are attached
   all the same.

`meta-ontology validate` checks the catalog contract (identities,
relationships, provenance, governance) and prints
`valid: schema v1, 113 concepts, 3 relationships` for the shipped data.

## Versioning data files

- A breaking change to the file grammar bumps the **library** major version.
- Adding new concepts or exponents is a minor change.
- Removing a concept goes through `lifecycle deprecated` first.

## Authoring workflow

1. Open the relevant file.
2. Add the statement to the definition of its concept, following the
   grammar above.
3. Run `cargo run -- validate`, `cargo run -- kernel lint data`,
   `cargo run -- check-words README.md` and `cargo test`.
4. Commit; add a changelog fragment if it is a user‑facing change.
