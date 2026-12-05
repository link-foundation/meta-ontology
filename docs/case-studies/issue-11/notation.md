# How a link is written: definition and description (issue #11)

This note records the notation the repository uses, the measurements behind
it, and the two earlier attempts that review of pull request #12 rejected.
The rules themselves are specified in [`architecture.md`](architecture.md) §3;
the cases that pin them are in `networks/conformance/notation.lino`; every
mistake made on the way is listed, with a bad, a better and a best example,
in [`lessons.md`](lessons.md).

## Two things a text says about a name

| | what it is | text | stored link |
|-|-----------|------|-------------|
| **definition** | the link the name stands for; the name cannot exist without it | `name: source target` | `(name: source target)` |
| **description** | a property of the link; it can be added to any link, at any time, by anyone | the property, indented under the link | `(name (property value))` |

```lino
owl.DataRange: rdfs.Class owl.DataRange
  rdfs.subClassOf rdfs.Datatype
  rdfs.label data range
```

The first line defines `owl.DataRange`. The two indented lines describe it.
They are three different links: one named `owl.DataRange`, and two anonymous
links from `owl.DataRange` to the pairs `(rdfs.subClassOf rdfs.Datatype)` and
`(rdfs.label (data range))`. Removing a description leaves the name defined;
removing the definition leaves a name that is described and not defined.

A name has **one** definition. It may have any number of descriptions.

## How we got here: bad, better, best

The same two facts about `owl.DataRange` were written three ways in the
course of this pull request.

**Bad: the name defined on two lines.**

```lino
owl.DataRange: rdfs.Class owl.DataRange
owl.DataRange: rdfs.subClassOf rdfs.Datatype
```

It stores two links named `owl.DataRange`. The links are legal (a name is the
set of duplets carrying it), but the text reads as a mistake: in every
notation a reader knows, the same name on the left of two consecutive
definitions means the second replaces or contradicts the first. The first
review said so: "What I clearly don't like is direct redefinition of the
link/term on a next line, that reads as an error."

**Better: one definition whose members stand under `and`.**

```lino
owl.DataRange:
  and
    rdfs.Class owl.DataRange
    rdfs.subClassOf rdfs.Datatype
```

The name is written once, so nothing reads as a redefinition. But it stores
exactly the same two links as the bad form, and that is the real fault: it
says `owl.DataRange` *is* the link `rdfs.subClassOf rdfs.Datatype` as much as
it *is* the link `rdfs.Class owl.DataRange`. Being a subclass of
`rdfs.Datatype` is something that is true *of* the data range, not what the
name stands for. The second review said so: "I think we should not mix
definition and description … definition is something the link cannot exist
without, so in most places our `and` usage for combined types may be wrong."
Every network and the whole dictionary had been converted to this form, so
the mistake was everywhere: a label, an owner, a formula, a mapping and a
merge policy were all "members of the definition".

**Best: one definition, described underneath.**

```lino
owl.DataRange: rdfs.Class owl.DataRange
  rdfs.subClassOf rdfs.Datatype
```

The definition is the one link the name cannot exist without. What is said
about it is a link of its own, attached to it, with no parentheses and no
keyword. This is the form the reviewer wrote
(`link` + indented `property-1`, `property-2`), it is what indentation
already means in Links Notation (a link from the parent to the child), and
it is what the writer (`kernel normalize`, `to_lino`) produces.

## Definition: every layout is the same link

```lino
owl.DataRange: rdfs.Class owl.DataRange
```

```lino
owl.DataRange:
  rdfs.Class owl.DataRange
```

```lino
owl.DataRange:
  rdfs.Class
  owl.DataRange
```

```lino
(owl.DataRange: rdfs.Class owl.DataRange)
```

All four store the single link `(owl.DataRange: rdfs.Class owl.DataRange)`
and hash the same (`a-definition-is-one-link-in-every-layout`). The first is
the default; the second and third are for a definition that does not fit one
line.

`owl.DataRange:` with nothing after it is an **error**
("defines `owl.DataRange` as nothing"), because the parser returns the bare
name for it and a forgotten body would otherwise silently define nothing.
A bare name on a line of its own (`owl.DataRange`) asserts nothing: it is
only the place to indent descriptions under.

### A definition that carries its content

A rule, a theorem and a pattern are defined by what they say. Their
definition is the kind followed by the content:

```lino
rdfs9: rule (and ($c (rdfs.subClassOf $d)) ($s (rdf.type $c))) ($s (rdf.type $d))
every-type-is-a-term: theorem ($x: $t $x) ($t: $u $t)
typing.instance: pattern ($x: $t $x)
```

A rule cannot exist without its premises and conclusions, so they are in the
definition, not under it. Each side is a link, or several of them: a name
alone states nothing, so `r: rule a b` is a link like any other, the rule
engine does not read it as a rule, and `kernel entails --marked` does not
count it as a statement (`a-rule-of-plain-names-is-no-rule` in `self.lino`). Here `and` is the logical conjunction of the
premises, an ordinary link the rule engine reads. A rule that does not fit a
line is written as a block, one premise per line:

```lino
afa.decoration-self:
  rule
  and
    $g: graph $g
    $g (edge ($n $n))
  in (decorate $g $n) (decorate $g $n)
```

Both layouts are the same link (`a-definition-may-carry-its-content`).

## Description: every layout is the same link

```lino
owl.DataRange: rdfs.Class owl.DataRange
  rdfs.subClassOf rdfs.Datatype
```

```lino
owl.DataRange: rdfs.Class owl.DataRange
owl.DataRange
  rdfs.subClassOf rdfs.Datatype
```

```lino
owl.DataRange: rdfs.Class owl.DataRange
owl.DataRange (rdfs.subClassOf rdfs.Datatype)
```

Each stores the definition and the anonymous link
`(owl.DataRange (rdfs.subClassOf rdfs.Datatype))`
(`a-description-is-a-link-of-its-own`). The first is the default. The second
is how a *separate* file describes a name defined elsewhere:
`data/catalog.lino` adds an owner to `thing` without touching the definition
in `data/concepts/core.lino`. The third is the one-line form, for running
text and the command line.

A description is not a second definition: `owl.DataRange: rdfs.subClassOf
rdfs.Datatype` is not in the network, and the described and the conjoined
texts hash differently (`a-description-is-not-a-second-definition`).

A description is itself a link, so it can be described. Where a statement
came from, or since when it holds, is indented under it:

```lino
alice: person alice
  knows bob
    since 2020
    source registry
```

stores `(alice (knows bob))`, `((alice (knows bob)) (since 2020))` and
`((alice (knows bob)) (source registry))`; `(alice (since 2020))` is not
stored (`a-description-may-be-described`).

What describes a description is part of what the described name is. Two
names whose links are described alike are equivalent; give one of those
links a description the other does not have, or one of a different shape,
and they are not (`the-description-of-a-description-tells-two-links-apart`).
The equivalence prover follows a description to the link that states it, and
from that link to its own descriptions. The first version stopped at the
property, so a nested description changed nothing and two different networks
had one canonical hash.

A description of one word is a link to that word. The writer puts it on a
line of its own in parentheses, because a single word indented under a name
reads back as the same link but is easy to take for a continuation:

```lino
Nat: type Nat
  small
```

stores `(Nat small)` and is written back as `Nat: type Nat` and `(Nat small)`.

The parser returns the description under a definition as the pair
`((x: a b) (p o))`. Written by hand, that text therefore means the
description `(x (p o))` and nothing more: the link inside is a reference to
`x` by its name and is not stated again. A statement about the *link* is a
mention record, with the link in parentheses of its own:
`((x: a b)) (p o)`; the writer uses it for the provenance of a definition
(see "How the writer lays a network out").

### Triples are descriptions

An RDF triple `s p o` says something about `s`; it does not say what `s` is.
The importers therefore write every triple as a description, and the rules
match descriptions:

```lino
schema.Person
  rdf.type rdfs.Class
  rdfs.subClassOf schema.Thing
alignments.instance: rule (and ($x (rdf.type $c)) ($c (rdfs.subClassOf $d))) ($x (rdf.type $d))
```

A goal is written the same way: `kernel prove "wd.Q42 (rdf.type
sumo.Entity)"`. The same words with a colon,
`wd.Q42: rdf.type sumo.Entity`, ask whether that is the *definition* of
`wd.Q42`, which is a different question with a different answer (`unknown`).

## Several parents

Issue #11 asks for multiple inheritance "via shared target links
(`(child: parent-a child)` and `(child: parent-b child)`)". There are two
situations, and they are written differently.

**One parent defines the name; the others are known about it.** This is the
form the review proposed ("single main class, and other as additional parent
type"):

```lino
child: parent-a child
  parent-b child
  parent-c child
```

It stores the definition and the descriptions `(child (parent-b child))`,
`(child (parent-c child))`. The rule `described-parent-is-typing` of
`networks/rules/typing.lino` reads a described parent as typing, so
`child: parent-b child` is *proven*, `is-a child parent-b` holds and
`supertypes child` lists all three
(`multiple-inheritance-is-one-definition-and-its-additional-parents`).

**The name cannot exist without both.** A square is a rectangle *and* a
rhombus; neither alone is what a square is. This is a genuine conjunction in
the definition, and it is the only place `and` forms a group:

```lino
square:
  and
    rectangle square
    rhombus square
```

It stores the two shared-target links of the issue,
`(square: rectangle square)` and `(square: rhombus square)`, and no link for
`and`: holding both *is* their conjunction. Three more spellings read as the
same links (`a-conjunction-in-a-definition-is-one-link-per-member`):

| spelling | text |
|----------|------|
| indented block (default) | as above |
| infix | `square: (rectangle square) and (rhombus square)` |
| prefix | `square: and (rectangle square) (rhombus square)` |
| duplet | `square: and ((rectangle square) (rhombus square))` |

The test for which form to use is the reviewer's: *can the name exist
without it?* If yes, it is a description. Outside the conformance suites that
exercise the conjunction, no network in this repository needs a definitional
`and`: every `and` left in `networks/` is the conjunction of the premises or
conclusions of a rule or theorem.

## A union type is defined with `or`

"May be true union type like in Rust and so on must be defined via `or`, not
`and`." It is. A value of a union type is one of the alternatives, not all
of them:

```lino
shape:
  or
    circle shape
    square shape
```

A disjunction cannot be taken apart when it is read: "a circle or a square"
asserts neither. It is stored as **one** link,
`(shape: or ((circle shape) (square shape)))`, and neither
`shape: circle shape` nor `shape: square shape` is in the network (`value` of
each is `neither`). The same four spellings are read
(`or-keeps-the-alternatives-in-one-link`). What follows from a union is data:
the seven rules of `networks/rules/alternatives.lino` settle an alternative
once the others are refuted, for any number of members
(`alternatives-are-settled-by-refuting-the-others`). The two words nest
(`and-and-or-nest`).

**Members of a group are links.** `shape: circle or square` is refused; see
below.

## What is refused

A typing slip must not silently become a different network. Each of these is
an error with a message that says what to write instead:

| text | why it is refused |
|------|-------------------|
| `x:` | a definition of nothing; without the check the parser returns the bare name `x` |
| `x: # note`, or `x:` with only comment lines under it | the same definition of nothing: a comment is not a body |
| `x` + indented `and` + indented members | the colon was forgotten: this would describe `x` by the word `and`; a group is a definition and stands under `x:` |
| `shape: circle or square`, `square: rectangle and rhombus` | a keyword between plain names: it would be read as the link from `circle` to `(or square)`, which nobody means; members are links, `(circle shape) or (square shape)` |
| `x: (a x) and (b x) or (c x)` | one flat group mixes the two words, and the notation does not guess a precedence |
| `x: (a x) and b` | a member that is not a link |
| `x: (and (a x) (b x)) (c x)`, or a line after the group inside `x:` | values after a group would silently become part of the definition; a description of `x` stands under its bare name |
| `x:` + `and` + one member | there is nothing to conjoin; `x: a x` says it |
| a line indented with a tab | the parser does not treat a tab as indentation, so the document would change shape |
| a merge policy written as a definition, `exclusive: a b` | it defines the word `exclusive` and states no policy; `kernel merge` refuses it instead of merging with no policy |

Everywhere else the two words are ordinary names: `and: connective and`
defines the name `and`, `(and p q)` is a link whose head is `and`, a rule
matches `(and $p $q)`, and `x: a (or b)` is an ordinary link
(`malformed-groups-are-explicit-errors`,
`the-keywords-are-plain-names-everywhere-else`).

The forgotten colon is recognised by its layout, a keyword alone on an
indented line with lines indented under it, and by nothing else. A link that
really leads to the word, written out as `((x and) (p o))` or as `(x and)`
with `p o` indented under it, is read as it is written, and the writer gives
it back in a form that reads the same (`a-link-to-a-keyword-is-not-a-forgotten-colon`).
The first version of the check looked at the link the parser returns for the
indented layout and so refused the written-out link too, which made the
writer produce text the reader rejected.

A comment line may stand between `x:` and its body; it is neither the body
nor the end of it (`a-comment-is-neither-a-body-nor-the-end-of-one`).

## Repetition is reported

The two-line form still *reads* (it stores the same links as the `and`
block, and old text must not change meaning), so nothing would stop it from
creeping back. `kernel lint` reports every name that sibling statements
define more than once, and exits with status 2:

```text
$ meta-ontology kernel lint old.lino
old.lino: `owl.DataRange` is defined 2 times; define it once and indent what describes it under that line
1 files, 1 names defined twice
$ meta-ontology kernel lint networks data
44 files, 0 names defined twice
```

Two tests keep the shipped files clean:
`no_network_file_defines_a_name_twice` (no file repeats a name) and
`every_name_has_one_definition_in_its_corpus` (across all files of
`networks/`, and across all files of `data/`, no name has two different
definitions). The API command is `lint`; the conformance query is
`redefinitions`.

`networks/` and `data/` are two corpora with two purposes, and 65 names are
defined in both, differently: the kernel bootstrap says `type: type type`
(the issue's self-defining seed) and the dictionary says `type: concept
type` (a dictionary entry). Each corpus is read on its own. Read together,
the two definitions are the issue's two shared-target links; `kernel merge`
writes them as one `and` group and keeps the provenance of each.

## How the writer lays a network out

`kernel normalize`, `kernel merge` and `to_lino` write the default layout,
and what they write reads back to the same links (tested over every network:
`every_network_file_reads_back_from_its_own_serialisation`).

- A definition is one line; its descriptions are indented under it; a
  description of a description is indented under that.
- A name that is described and not defined is written bare, with its
  descriptions under it.
- A name with several definitional links is written as `name:` and an `and`
  group.
- **Provenance is a description of the statement it belongs to**, so `merge`
  nests it under that statement:

  ```lino
  schema.Person
    rdfs.subClassOf schema.Thing
      provenance schema
  ```

- The provenance of a *definition* cannot be indented directly under the
  definition line, where it would read as a description of the name. It is a
  description of the link, written as a mention record: the link in its own
  parentheses, then the property.

  ```lino
  ((zfc.pairing: axiom zfc.pairing)) (provenance zfc)
  ```

- A fact that conflicts under the merge policy is kept under a name scoped by
  its context and is described as `isolated` (and, on the side that met it,
  as `conflict` with the name it met):

  ```lino
  zfc.zfc.regularity: axiom zfc.zfc.regularity
    isolated zfc
  ```

- What describes an isolated link follows it. When `bob` + `age 5` becomes
  `(bob (a.age 5))`, the `since 2020` indented under it becomes
  `((bob (a.age 5)) (since 2020))`, to any depth; and a name that is
  isolated is renamed in every fact of the context that defined it, also
  where another name mentions it (`other` + `uses foundation` becomes
  `(other (uses a.foundation))`). Another context that uses the same word
  keeps it. Without this the description would be left describing a link
  that is no longer in the network
  (`what-describes-an-isolated-link-follows-it` in `merge.lino`).

`Display` of a term or a duplet (used in messages and proof traces) is for
reading and is not a round-trip guarantee; the writer is.

## One ambiguity that is kept

`child` + indented `parent child` and `p` + indented `rdfs.subPropertyOf p`
have the same shape, `(x (w x))`: an additional parent `w`, or a property
`w` whose value happens to be `x` itself. The notation cannot tell them
apart, and it does not try. `described-parent-is-typing` reads both as
typing, which for the second derives `p: rdfs.subPropertyOf p`, a harmless
extra typing link. A reflexive triple is rare, and a rule that excluded it
would have to know the vocabulary, which the kernel must not.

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

What the parser returns for a definition and for a description was measured
the same way before the reader was changed
(`experiments/lino_definition_and_description.rs`, twenty-two documents;
run `cargo run --example lino_definition_and_description`):

| text | what the parser returns | consequence here |
|------|-------------------------|------------------|
| `link` on a line of its own | an anonymous link with one value, not a reference | the reader treats it as a bare name that asserts nothing |
| `link` + indented `colour red` | one top-level node per indented line, each the pair `(link (colour red))` | a description is exactly what the parser already returns |
| `link: a b` + indented `colour red` | the definition, then `((link: a b) (colour red))` | the reader stores it as a description of `link` |
| `link:` and `(link:)` | the reference `link`, indistinguishable from the bare name | the reader looks at the source line and refuses the empty definition |
| `link:` + indented body | the definition with the body as its values | the indented layouts need no extra code |
| a colon later in a line, `shape: a: b` | a parse error | a definition is named at the start of its line |

The three stale claims were corrected wherever they had been copied: this
case study, the ecosystem audit, and the issue filed upstream
(`filed-issues/links-notation.md`). What remains for the parser is narrower
than what was first reported: compound ids, tabs silently changing the shape
of a document, and the reading of a multi-line group.

## Where each rule is checked

| rule | conformance case (`networks/conformance/notation.lino`) |
|------|----------------------------------------------------------|
| a definition is one link in every layout; an empty definition is an error | `a-definition-is-one-link-in-every-layout` |
| a description is an anonymous link from the name to the property, in three layouts | `a-description-is-a-link-of-its-own` |
| a description is not a second definition; only a repeated definition is reported | `a-description-is-not-a-second-definition` |
| a description can be described | `a-description-may-be-described` |
| one definition and additional parents | `multiple-inheritance-is-one-definition-and-its-additional-parents` |
| kind and content on one line or as a block | `a-definition-may-carry-its-content` |
| the four spellings of a definitional `and` are the same links | `a-conjunction-in-a-definition-is-one-link-per-member` |
| `or` is one stored link in all four spellings | `or-keeps-the-alternatives-in-one-link` |
| alternatives are settled by refuting the others | `alternatives-are-settled-by-refuting-the-others` |
| `and` and `or` nest | `and-and-or-nest` |
| malformed groups are errors | `malformed-groups-are-explicit-errors` |
| the words are plain names elsewhere | `the-keywords-are-plain-names-everywhere-else` |
| what describes a description counts in equivalence | `the-description-of-a-description-tells-two-links-apart` |
| a link to a keyword, written out, is read and written back | `a-link-to-a-keyword-is-not-a-forgotten-colon` |
| a comment is not a body and does not end one | `a-comment-is-neither-a-body-nor-the-end-of-one` |
| a rule of plain names is no rule | `a-rule-of-plain-names-is-no-rule` (`self.lino`) |
| what describes an isolated link follows it | `what-describes-an-isolated-link-follows-it` (`merge.lino`) |

The same rules are unit-tested in `src/kernel/notation_tests.rs`, through the
command line in `tests/integration/kernel_cli.rs`
(`every_layout_of_a_description_normalises_to_the_indented_one`,
`every_spelling_of_a_conjunction_normalises_to_the_indented_one`) and through
the WebAssembly build in `js/tests/kernel.test.mjs` ("a definition and a
description are different links, whatever their layout").

A foundation may rename both words (`symbolic` writes `&` and `|`); the case
`a-foundation-renames-the-notation` in `foundations.lino` reads the same
definitions under those names.
