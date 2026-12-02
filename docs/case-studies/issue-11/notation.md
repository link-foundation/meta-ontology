# How a definition is written (issue #11)

This note records one decision and the measurements behind it: how a name
that holds several statements is spelled in `.lino`, which other spellings
read as the same links, and what the Links Notation parser accepts today.
The rules themselves are specified in [`architecture.md`](architecture.md) §3;
the cases that pin them are in `networks/conformance/notation.lino`.

## The problem

In a duplet network a name is the set of duplets that carry it. `owl.DataRange`
is a class and a subclass of `rdfs.Datatype`, so the name holds two
statements. The first version of the networks wrote them on two lines:

```lino
owl.DataRange: rdfs.Class owl.DataRange
owl.DataRange: rdfs.subClassOf rdfs.Datatype
```

Review of pull request #12 called this out: the second line reads as a
redefinition of the first, that is, as a mistake. In every notation a reader
already knows, writing the same name on the left of two consecutive
definitions means the second one replaces or contradicts the first. The
links were right; the text said something else.

## The decision

A name is defined once. Its statements are the members of one definition,
listed under the conjunction word:

```lino
owl.DataRange:
  and
    rdfs.Class owl.DataRange
    rdfs.subClassOf rdfs.Datatype
```

This is the default: every network in the repository is written this way,
so is the concept dictionary under `data/` (`kernel lint networks data`
reports no name defined twice, and a test keeps it so), and the writer
(`kernel normalize`, `to_lino`) produces it. Three other
spellings are accepted and read as exactly the same links:

| spelling | text | parentheses |
|----------|------|-------------|
| indented block (default) | as above | 0 |
| infix, read as triplets | `owl.DataRange: (rdfs.Class owl.DataRange) and (rdfs.subClassOf rdfs.Datatype)` | 2 pairs |
| prefix | `owl.DataRange: and (rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype)` | 2 pairs |
| duplet | `owl.DataRange: and ((rdfs.Class owl.DataRange) (rdfs.subClassOf rdfs.Datatype))` | 3 pairs |

"The same links" is checked, not asserted: each spelling stores the two
duplets `(owl.DataRange: rdfs.Class owl.DataRange)` and
`(owl.DataRange: rdfs.subClassOf rdfs.Datatype)`, the four networks have the
same named hash (`same-shape … named` in the suite), and
`kernel normalize` turns each of them into the indented block
(`every_spelling_of_a_conjunction_normalises_to_the_indented_one`).

Why the indented block is the default:

- it has no parentheses at all, which is what issue #11 asks of `.lino`
  files ("prefer less parentheses, and indented, nested style");
- each member sits on its own line, so a diff that adds a parent adds one
  line;
- it scales: a definition with five members is five lines, while the infix
  form becomes one long line with four `and`s;
- a member keeps its own shape, whatever that is. A rule is the definition
  whose members are its marker and its `(premises) (conclusions)` pair, and
  the shape needs no extra wrapping.

The infix form is the readable choice for a short definition on one line,
and it is the one to use in running text and in a command line.

### Why `and` leaves no trace

Holding several statements *is* their conjunction: there is nothing the
network could store for `and` that the two duplets do not already say.
Storing a link for it would also make the two-line text and the block
different networks with different hashes, although they state the same
facts. So `and` is a word of the notation, eliminated when the text is read.
The consequence, covered by `reads-as`, is that no existing `.lino` text
changes meaning.

### Alternatives: `or`

The review asked for both `and` and `or`. `or` is written in the same four
spellings:

```lino
pet:
  and
    animal pet
    or
      cat pet
      dog pet
```

Unlike a conjunction, a disjunction cannot be taken apart at reading time:
"a cat or a dog" asserts neither member. It is stored as one link,
`(pet: or ((cat pet) (dog pet)))`, and neither `pet: cat pet` nor
`pet: dog pet` is in the network (`value` of each is `neither`). What follows
from it is data: the seven rules of `networks/rules/alternatives.lino` settle
an alternative once the others are refuted, for any number of members. The
two words nest in each other, as above.

### What is rejected

Three shapes are errors with a message, so a typing slip cannot silently
become a different network:

- `x: (a x) and (b x) or (c x)`: one flat group mixes the two words, and the
  notation does not guess a precedence. Write the grouping:
  `x: (a x) and ((b x) or (c x))`.
- `x: (a x) and b`: a member that is not a parenthesised link.
- a block with one member: there is nothing to conjoin, and the plain
  `x: a x` says it.

Everywhere else the two words are ordinary names: `and: type and` defines the
name `and`, `(and p q)` is a link whose head is `and`, and a rule may match
`(and $p $q)`.

### Repetition is reported

Because the two-line form still *reads* (it has to: the two forms are the
same links), nothing would stop it from creeping back. `kernel lint` reports
every name that two sibling statements define, and exits with status 2:

```text
$ meta-ontology kernel lint old.lino
old.lino: `owl.DataRange` is defined 2 times; state it once, as an `and` block
1 files, 1 names defined twice
$ meta-ontology kernel normalize -n old.lino
owl.DataRange:
  and
    rdfs.Class owl.DataRange
    rdfs.subClassOf rdfs.Datatype
```

`normalize` is also the migration tool: it rewrites any accepted spelling
into the default one.

`tests/integration/kernel.rs` runs the same check over every network in the
repository (`no_network_file_defines_a_name_twice`), so CI fails if one comes
back. The API command is `lint`; the conformance query is `redefinitions`.

## The alternative that was considered: one main type, other parents nested

The review also sketched a second idea: give a name one main definition and
attach the other parents as anonymous links nested under it.

```lino
owl.DataRange: rdfs.Class owl.DataRange
  rdfs.Datatype owl.DataRange
```

This was implemented far enough to measure it, and it is still accepted and
covered by a case (`a-nested-parent-is-an-anonymous-link-about-the-definition`).
It was not made the default, for four reasons:

1. **It is a different network.** Indentation under a complete statement
   means "a link from the parent to the child" in Links Notation, so the text
   stores the definition and one anonymous link *about* it,
   `((owl.DataRange: rdfs.Class owl.DataRange) (rdfs.Datatype owl.DataRange))`.
   It does not store `owl.DataRange: rdfs.Datatype owl.DataRange`. The named
   hash differs from the block's (`same-shape nested block named` is
   `false`).
2. **The second parent then needs a rule.** `is-a` reads typing links; an
   anonymous link is not one. `networks/rules/typing.lino` carries
   `nested-parent-is-typing` so that the fact can be *derived*, but a fact
   that needs a derivation to exist is weaker than a fact that is stated.
3. **It ranks the parents.** One parent is "the" type and the others are
   additions, while multiple inheritance in this ontology is symmetric: the
   issue asks for "native multiple inheritance", and nothing in a duplet
   network makes one typing link more of a type than another.
4. **It only covers typing.** A name's second statement is often not a
   parent at all (`rdfs.subClassOf rdfs.Datatype`, a rule's shape, a lexicon
   word). The block handles every statement the same way.

It remains the right spelling for what it actually says: a statement *about*
a definition (a note, a source, a qualifier) rather than one more statement
of the name.

## What the parser accepts

The first version of this work wrote its networks against `links-notation`
0.13 and recorded three limits: no comments, no blank lines between
statements, no colon inside a reference. The crate is now at 0.32, and the
limits were measured again instead of being repeated
(`experiments/lino_parser_limits.rs`, twenty-nine documents;
run `cargo run --example lino_parser_limits`).

| claim | 0.32 | consequence here |
|-------|------|------------------|
| blank lines between statements, inside an indented definition, at either end | accepted | the kernel no longer strips them before parsing |
| a line starting with `#` | a comment | the lexicons use `#` lines for their section headings |
| ` # …` after a statement | a comment | usable |
| `#` inside or at the start of a reference (`b#c`, `#b` mid-line) | part of the reference | an IRI fragment needs no quoting |
| `#x: b #x` at the start of a line | the whole line is a comment | a name that starts with `#` must be quoted there |
| `// …` | **not** a comment: read as the link `(// a comment)` | never used |
| a colon inside a reference (`owl:Class`) | accepted | the networks still write `owl.Class`: the dotted form is the namespace convention and never needs quoting |
| a compound id, `(a b): c d` | **error** | a definition is named by a name or a quoted reference (`'a b': c d`) |
| a tab as indentation | **not indentation**: four top-level links instead of one definition | `parse_document` rejects a tab-indented line and names it |
| a parenthesised group continued on the next line, `a: (b` / `  c)` | accepted, but read as `(a: ((b) ((b) (c))))` | never written; groups stay on one line |
| `\r\n` line ends | accepted | normalised to `\n`, so hashes do not depend on the platform |

The three stale claims were corrected wherever they had been copied: this
case study, the ecosystem audit, and the issue filed upstream
(`filed-issues/links-notation.md`). What remains for the parser is narrower
than what was first reported: compound ids, tabs silently changing the shape
of a document, and the reading of a multi-line group.

## Where each rule is checked

| rule | conformance case (`networks/conformance/notation.lino`) |
|------|----------------------------------------------------------|
| the four spellings of `and` are the same links; the two-line form reads the same but counts as one redefinition | `every-spelling-of-and-reads-as-the-same-links` |
| multiple inheritance is one definition | `multiple-inheritance-is-one-definition` |
| members keep their shape (rules, nested blocks, quoted links) | `members-keep-their-own-shape` |
| `or` is one stored link in all four spellings | `or-keeps-the-alternatives-in-one-link` |
| alternatives are settled by refuting the others | `alternatives-are-settled-by-refuting-the-others` |
| `and` and `or` nest | `and-and-or-nest` |
| malformed groups are errors | `malformed-groups-are-explicit-errors` |
| the words are plain names elsewhere | `the-keywords-are-plain-names-everywhere-else` |
| the nested-parent alternative and its rule | `a-nested-parent-is-an-anonymous-link-about-the-definition` |

A foundation may rename both words (`symbolic` writes `&` and `|`); the case
`a-foundation-renames-the-notation` in `foundations.lino` reads the same
definitions under those names.
