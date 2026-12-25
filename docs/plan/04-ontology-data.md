# 04 — Ontology data files

Goal: pin down how the `.lino` files under `data/` are organised, so
contributors and the loader agree.

The dictionary is written in the notation of `networks/` and is read by the
kernel's reader. There is one notation in this repository; it is specified
in [`docs/case-studies/issue-11/notation.md`](../case-studies/issue-11/notation.md),
and the forms these files had before, with the reason each was replaced,
are in [`docs/case-studies/issue-11/lessons.md`](../case-studies/issue-11/lessons.md).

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
│   ├── core.lino                  # self-referential concepts and their mappings
│   └── redaction.lino             # contact, credential and redaction concepts
├── catalog.lino                   # catalog concepts, governance, relationships
├── allowlist.lino                 # proper nouns and terms that need no concept
└── allowlist-english.lino         # common English words
```

Published ontologies are not copied into `data/`. They are read from their
own files by the importers (`meta-ontology kernel import`), and a mapping
names a foreign term the way an importer writes it.

## File grammar

A file says two different things about a name, and writes them
differently:

- the **definition** is the link the name cannot exist without. It is
  written once, `name: source target`;
- a **description** is a property of the name, which can be added or taken
  away. It is a line indented under the definition.

```
thing: concept thing
  label Thing
  origin lino
  definition thing is something or someone
  definition thing is the most general kind of concept
  mapping schema.Thing
  mapping owl.Thing
```

`thing: concept thing` is the definition: without it there is no concept
`thing`. Each indented line is a link of its own, from `thing` to the
property (`(thing (label Thing))`), not a second link named `thing`. The
field called `definition` holds a definition *in words*, for a reader; it
describes the concept like any other field.

Writing the same name with a colon on two lines is reported by
`meta-ontology kernel lint data`, and a test keeps the shipped files clean.
Indentation is spaces; a file indented with tabs is refused. `#` starts a
comment.

### Concept declaration

- `thing: concept thing` defines the concept; the name is the canonical
  identifier, lowercase, optionally with `-` or `_`.
- `label Thing` — one human‑readable label; several words are written as
  they are (`label a long time`).
- `origin lino` — where the concept comes from (`lino`, `nsm`,
  `openmetadata`, …).
- `category substantive` — the NSM category, where there is one.
- `allolex …`, `alias …` — other forms of the word.
- Any number of `definition …` lines; each word of a definition is a
  concept or an allowed word.
- `owner …`, `classification …`, `tag …`, `lifecycle …` — governance.

### Structural definitions

Use a `structural_definition` description for each ordered link of concept
references. Keep the human gloss in `definition`. For example, these names
refer to one another and the two arguments of `pair` are significant.

```lino
link: concept link
  definition link is a pair of links
  structural_definition pair (link link) (literal "in order")
pair: concept pair
  structural_definition link
```

Every bare child names a concept by its exact canonical name. Parentheses
group children into anonymous links. The reserved form `(literal value)`
marks a single leaf of text, even when that text is a concept name. Quote
multiword values. Quoting alone does not mark a literal. The prose
allowlist and aliases do not resolve references here. Earlier records can
also carry this field, for example `(pair (structural_definition link))`.

Run `meta-ontology --data <directory> validate --format json` after writing the
files. Forward references, self references and mutual references are valid.
Changing the second nested `link` to `lnik` produces an error with code
`MO010`. Its `source_uri` identifies the file containing the description,
and `source_line` identifies the enclosing statement. The `definition_edge`
object gives the defining `concept` (`link`), `definition_index` (`0`),
`target` (`lnik`) and `child_path` (`[1, 1]`). Indices start at zero and
include literal positions. Each missing occurrence gets its own error.

### Describing a concept in another file

A name on a line of its own, without a colon, asserts nothing; it is the
place to indent descriptions under. So `catalog.lino` adds governance to
`thing` without defining it a second time:

```
thing
  owner link_foundation
  classification public
  defines concept
```

### Relationships

A description that is not a field is a typed relationship between two
concepts: `defines concept` above, or `related concept` under `link`.
The [contact and credential guide](../redaction.md) documents the typed
relationships for contact channels, credentials, assessments and decisions.

### Mappings

```
  mapping schema.Thing
  mapping wd.Q35120
  mapping sumo.Entity <
```

A mapping describes its concept and is indented under it. The foreign name is
the one the importers write: a well‑known prefix, a dot, the local name
(`schema.Thing`, `owl.Thing`, `rdfs.label`, `wd.Q35120`, `wdt.P31`,
`sumo.Entity`, `skos.Concept`, `dcterms.identifier`, `foaf.name`). The
prefixes are `meta_ontology::import::names::WELL_KNOWN`, and a test refuses a
mapping whose prefix is not in that table. Use `~` for equivalent (the
default), `<` for narrower than, or `>` for broader than. Use `value_of`
when the external term is a property whose value can denote an instance of
the local concept.

Because the names are the importers' names, a mapping and an imported
ontology meet in the same link, and `networks/alignments/upper.lino` lets the
kernel prove that the mapped top classes are one class.

### Exponents

An exponent table is a kernel lexicon, the same shape as
`networks/lexicon/*.lino`:

```
ru: lexicon ru
  label Russian
  coverage full
ru.i: я i
ru.you: ты you
```

`ru: lexicon ru` defines the language, and its label and coverage describe
it. An entry is a definition, because the entry *is* the link from the word
to the concept: `ru.i: я i` reads "in `ru`, the word for `i` is `я`". The
word is written in the script of its language. `coverage full` or `coverage provisional` says
how much of the table rests on a published NSM source.

### Allowed words

```
github: allowlist proper noun GitHub
the: allowlist english article
```

The words after `allowlist` are the reason, and a reason is required — it
keeps the list honest. An allowed word is defined by its one reason; two
reasons are written in that one line (`tokio: allowlist proper noun async
runtime crate name`), not as two definitions.

### The earlier spellings

Files written as records, `(thing (label Thing) (definition …))`, still load
and mean the same, and one file may mix both spellings. So does a file that
lists the definition and the descriptions of a name as the members of one
`and` block, the form the shipped files had for a time. The shipped files
use neither: a property is not part of what a name is, so it is not written
inside its definition
([lessons](../case-studies/issue-11/lessons.md)).

## Validation rules

Each rule is kept by a test over the shipped files
(`tests/unit/dictionary.rs`, `rust/tests/integration/kernel.rs`):

1. A name is defined once (`kernel lint data`), and no two files of `data/`
   define one name differently. Descriptions of one concept that stand in
   several files are joined; the same mapping stated twice is one mapping.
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
`valid: schema v1, 135 concepts, 24 relationships` for the shipped data.

## Versioning data files

- A breaking change to the file grammar bumps the **library** major version.
- Adding new concepts or exponents is a minor change.
- Removing a concept goes through `lifecycle deprecated` first.

## Authoring workflow

1. Open the relevant file.
2. Indent the new line under the definition of its concept (or under the
   bare name, in a file that does not define it), following the grammar
   above.
3. Run `cargo run -- validate`, `cargo run -- kernel lint data`,
   `cargo run -- check-words README.md` and `cargo test`.
4. Commit; add a changelog fragment if it is a user‑facing change.
