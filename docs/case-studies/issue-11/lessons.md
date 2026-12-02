# Lessons of pull request #12: bad, better, best

This file lists what was done wrong in the course of pull request #12
(issue #11), what replaced it, and why. It exists so that the same mistakes
are not made again: the second review asked that "everything we did wrong at
the course of this pull request must be documented, so we have clear examples
on bad, better and best, and why".

Every example is real. The **bad** texts are in the history of the branch
(commit `f2c52a7` holds the first notation, commit `21c53ba` the second), the
**best** texts are what the repository holds now. Where there was an
intermediate attempt it is shown as **better**; where a mistake was corrected
in one step there are two columns, and that is said.

The rules of the notation are specified in [`notation.md`](notation.md) and
[`architecture.md`](architecture.md) §3. This file is about the mistakes.

## The short version

1. **A definition is what the name cannot exist without. Everything else is a
   description.** Before writing a line under `x:`, ask: *can `x` exist
   without it?* If it can, the line is a description and stands indented
   under the definition (or under the bare name), without a keyword.
2. **A name is defined once.** Not on two lines, and not as a list of
   unrelated links under `and`.
3. **`and` is a conjunction and nothing else.** It joins links that must all
   hold: the premises of a rule, or the rare definition that needs several
   links at once. It is not a container for properties.
4. **A union type is `or`.** One of the alternatives holds, not all of them.
5. **A statement about a thing is written under the thing.** A triple
   describes its subject; a provenance record describes the statement it is
   about; a property written predicate-first describes the predicate.
6. **A slip is an error, not another network.** Whatever the reader cannot
   read as the author meant, it refuses with a message that says what to
   write.
7. **Measure, do not remember.** A parser's behaviour, a count, an error
   message and a function name are copied from a run, not from memory.
8. **Read the review first, and read it again.** Both corrections of the
   notation were in the first review comment; one of them was passed over.
9. **Passing tests show what was tested.** A change of what the text means
   is read by someone who did not write it, with inputs of their own, before
   it is called done; every finding becomes a test that fails first.

## Part A. What a text says

### A1. Several statements about one name

| | text | what it stores |
|-|------|----------------|
| **bad** (`f2c52a7`) | `owl.DataRange: rdfs.Class owl.DataRange`<br>`owl.DataRange: rdfs.subClassOf rdfs.Datatype` | two links named `owl.DataRange` |
| **better** (`21c53ba`) | `owl.DataRange:`<br>`  and`<br>`    rdfs.Class owl.DataRange`<br>`    rdfs.subClassOf rdfs.Datatype` | the same two links named `owl.DataRange` |
| **best** | `owl.DataRange: rdfs.Class owl.DataRange`<br>`  rdfs.subClassOf rdfs.Datatype` | the link `owl.DataRange`, and an anonymous link from it to `(rdfs.subClassOf rdfs.Datatype)` |

**Why bad is bad.** The second line reads as a redefinition, that is, as an
error. The first review: "What I clearly don't like is direct redefinition of
the link/term on a next line."

**Why better is not good enough.** It fixed how the text looks and kept what
the text means. Both members are still "what `owl.DataRange` is". A subclass
statement is something known about the class; the class exists without it.
The second review: "I think we should not mix definition and description."

**Why best is best.** The definition is one link. The description is another
link, attached to it, and can be added or removed without touching it. The
text has no parentheses and no keyword, and it is the form the reviewer wrote.

**How far the mistake went.** At `21c53ba` the networks and the dictionary
held 508 `and` group lines (337 in `networks/`, 45 in the conformance suites,
126 in `data/`). Now there are 82: the 76 in `networks/` are all the
conjunction of the premises or conclusions of a rule (74) or a theorem (2),
and the 6 in the suites are the cases that test a definitional conjunction.
`data/` has none. Every one of the other 426 was a definition with
descriptions mixed into it. None of them was a union type: no block listed
alternatives of which one holds.

### A2. A dictionary entry

| | text |
|-|------|
| **bad** (`f2c52a7`) | `(link`<br>`  (label Link)`<br>`  (origin lino)`<br>`  (definition link is a reference to a thing or to other links)`<br>`  (mapping owl_Property))` |
| **better** (`21c53ba`) | `link:`<br>`  and`<br>`    concept link`<br>`    label Link`<br>`    origin lino`<br>`    definition link is a reference to a thing or to other links`<br>`    mapping owl.Property` |
| **best** | `link: concept link`<br>`  label Link`<br>`  origin lino`<br>`  definition link is a reference to a thing or to other links`<br>`  mapping owl.Property` |

**Why.** The bad form is a record format of its own that only the Rust loader
understood; the kernel could not read the dictionary at all, so the project
had two notations. The better form is read by the kernel, but says that the
label `Link` is as much *what the concept is* as `concept link`. A concept
can be relabelled; it cannot stop being a concept. The best form is two
lines shorter per entry and one level less deep.

### A3. A rule

| | text |
|-|------|
| **bad** (`f2c52a7`) | `rdfs9: rule rdfs9`<br>`rdfs9: (and ($c: rdfs.subClassOf $d) ($s: rdf.type $c)) ($s: rdf.type $d)` |
| **better** (`21c53ba`) | `rdfs9:`<br>`  and`<br>`    rule rdfs9`<br>`    (and ($c: rdfs.subClassOf $d) ($s: rdf.type $c)) ($s: rdf.type $d)` |
| **best** | `rdfs9: rule (and ($c (rdfs.subClassOf $d)) ($s (rdf.type $c))) ($s (rdf.type $d))` |

**Why.** A rule was two links of one name: a marker that says "this is a
rule" and a shape that says what it does. The kernel had to find the two and
pair them (`rule.marker`, `rule.shape`), and a marker without a shape, or a
shape without a marker, was a silent non-rule. Here the reviewer's test gives
the opposite answer to A1: a rule *cannot* exist without its premises and
conclusions, so they belong in the definition. The best form is one link,
`kind premises conclusions`; there is nothing to pair and nothing to forget.
The same holds for a theorem and a pattern. (The premises also changed from
`$c: rdfs.subClassOf $d` to `$c (rdfs.subClassOf $d)`; that is lesson A4.)

### A4. A triple from another ontology

| | what `kernel import` writes for `schema:Person rdf:type rdfs:Class ; rdfs:subClassOf schema:Thing .` |
|-|------|
| **bad** (`21c53ba`) | `schema.Person:`<br>`  and`<br>`    rdf.type rdfs.Class`<br>`    rdfs.subClassOf schema.Thing` |
| **best** | `schema.Person`<br>`  rdf.type rdfs.Class`<br>`  rdfs.subClassOf schema.Thing` |

(Two columns: the importers were written after the first notation was gone.
The hand-written RDF networks went through all three stages; A1 is one of
them.)

**Why.** A triple `s p o` says something about `s`. It does not say what `s`
is, and an importer that has read one triple cannot know whether a second
one about the same subject will follow. Writing each triple as a definition
of its subject made every imported resource a name with as many
"definitions" as it had properties, and made merging two files that both
mention `schema.Person` look like a conflict of definitions. As
descriptions, triples from any number of files simply accumulate under the
name. The rules changed with them: a pattern `($s: p $o)` matches a
definition, `($s (p $o))` matches a description.

### A5. A statement made in another file

| | text (`data/catalog.lino`, about a concept defined in `data/concepts/core.lino`) |
|-|------|
| **bad** (`f2c52a7`) | `(governance thing`<br>`  (owner link_foundation)`<br>`  (classification public))` |
| **better** (`21c53ba`) | `thing:`<br>`  and`<br>`    owner link_foundation`<br>`    classification public` |
| **best** | `thing`<br>`  owner link_foundation`<br>`  classification public` |

**Why.** The bad form is the record format of A2. The better form is a
*second definition* of `thing` in a second file: read together with `core.lino` it gives the concept four more links
under its name, and the two files could not be linted as one corpus. The
best form has no colon, so it defines nothing; it only describes. This is
the reviewer's first example, verbatim: `link` and the indented
`property-1`, `property-2`.

### A6. Names invented to hold properties

| | text |
|-|------|
| **bad** | `afa.replaces: replaces zfc.regularity`<br>`afa.keeps:`<br>`  and`<br>`    keeps zfc.extensionality`<br>`    keeps zfc.separation` |
| **best** | `afa: context afa`<br>`  theory afa`<br>`  replaces zfc.regularity`<br>`  keeps zfc.extensionality`<br>`  keeps zfc.separation` |

(Two columns: this was corrected in one step.)

**Why.** `afa.keeps` is not a thing. It was a name made up because, with
only definitions available, a property of `afa` needed a name to be the
definition of. Once a description exists, the property goes where it
belongs. If a name stands for nothing but "the properties of something
else", it should not be a name.

### A7. A merge policy

| | text (`networks/policies/merge.lino`) |
|-|------|
| **bad** (`f2c52a7`) | `exclusive: merge exclusive`<br>`exclusive: zfc.regularity afa.anti-foundation`<br>`exclusive: zfc.choice zfc.determinacy` |
| **better** (`21c53ba`) | `exclusive:`<br>`  and`<br>`    merge exclusive`<br>`    zfc.regularity afa.anti-foundation`<br>`    zfc.choice zfc.determinacy` |
| **best** | `exclusive`<br>`  zfc.regularity afa.anti-foundation`<br>`  zfc.choice zfc.determinacy` |

**Why.** The first two say that the *word* `exclusive` is, among other
things, the link from `zfc.regularity` to `afa.anti-foundation`. And the
typing line `merge exclusive` sat in the same list as the policy pairs, so
the policy reader had to know which members were data and which were not.
A pair of axioms that exclude each other is a statement that uses the word
`exclusive`; it is a description under it. The word itself is defined once,
in the foundation.

A fourth mistake followed from the change: an old-style file,
`exclusive: a b`, was then read as an ordinary definition, stated no policy,
and `kernel merge` reported `0 conflicts`. It is now refused: "`exclusive: a b` defines
the policy word `exclusive`, so it states no policy: a policy describes the
word, as `exclusive` with `a b` indented under it" (lesson B8).

### A8. Provenance

| | text written by `kernel merge` |
|-|------|
| **bad** (`21c53ba`) | `provenance: (ex.Cat: rdfs.subClassOf ex.Animal) zoo`<br>`provenance: (ex.Dog: rdfs.subClassOf ex.Animal) zoo`<br>(a link named `provenance` for every fact of the merged network) |
| **better** | `ex.Cat (rdfs.subClassOf ex.Animal) (provenance zoo)` |
| **best** | `ex.Cat`<br>`  rdfs.subClassOf ex.Animal`<br>`    provenance zoo` |

**Why.** The bad form defines the word `provenance` as every fact of the
network at once: in the merge of the published ontologies measured at that
commit, one name had 356,965 "definitions". The better form
is a description, but printed flat it reads as two properties of `ex.Cat`,
one of which is `provenance zoo`; the reader has to count parentheses to see
that the provenance belongs to the subclass statement. Nested, the
indentation says it. The provenance of a *definition* is the one place a
mention record is needed, `((set: type set)) (provenance zfc)`, because a
line indented under the definition would describe the name.

A wrong number came with the bad form. The suite expected **4** conflicts
when merging ZFC with AFA. There is one conflict (regularity against
anti-foundation); 4 was two members of one `and` block times two members of
the other. The number had been written into the documents as a result. It is
now 1, with 4 isolated facts.

### A9. A foundation and its role words

| | text |
|-|------|
| **bad** | `closed-world:`<br>`  and`<br>`    foundation closed-world`<br>`    extends core`<br>`    evidence-none false` |
| **best** | `closed-world: foundation closed-world`<br>`  extends core`<br>`  evidence-none false` |

| | text (`networks/kernel/foundation.lino`) |
|-|------|
| **bad** | `rule: role.word rule` (while `networks/kernel/bootstrap.lino` says `rule: type rule`) |
| **best** | `rule`<br>`  role.word rule` |

**Why.** A foundation exists as soon as it is declared; what it extends and
which value it gives to missing evidence are settings, and a foundation that
`extends` another must be free to override them. The second pair is the
same mistake across two files: `rule` already has its definition in the
bootstrap, so "the word `rule` plays the role `role.word`" is a description
of it. The test `every_name_has_one_definition_in_its_corpus` now fails
when two files of one corpus define a name differently.

### A10. Several parents

| | text |
|-|------|
| **bad** | `child: parent-a child`<br>`child: parent-b child` |
| **better** | `child:`<br>`  and`<br>`    parent-a child`<br>`    parent-b child` |
| **best**, one parent defines the name | `child: parent-a child`<br>`  parent-b child` |
| **best**, the name needs both | `square:`<br>`  and`<br>`    rectangle square`<br>`    rhombus square` |

**Why.** The first review proposed exactly the third row ("single main
class, and other as additional parent type") and its nested reading. The
`and` block was chosen instead, and the proposal was written up in the case
study as "the alternative that was considered" and rejected, with the
argument that the parents should be symmetric. That argument holds only
when the name cannot exist without both parents, which is the fourth row and
is rare. The mistake was to generalise the rare case into the default, and
then to use it for things that are not parents at all (A1 to A9).

An additional parent still types the child: the rule
`described-parent-is-typing` derives `child: parent-b child`, so `is-a`,
`supertypes` and `prove` answer as for a definition.

**A limit that is kept.** `x` + indented `w x` is read as an additional
parent `w`; so is a property `w` whose value is `x` itself. And a compound
parent, `(big parent) child`, cannot be told from a property of three words,
so only a single name is read as a parent. Both are stated in
[`notation.md`](notation.md) instead of being hidden.

### A11. A union type

| | text | reading |
|-|------|---------|
| **bad** | `shape:`<br>`  and`<br>`    circle shape`<br>`    square shape` | a shape is a circle **and** a square |
| **bad** | `shape: circle or square` | the link from `circle` to `(or square)`; silently |
| **best** | `shape:`<br>`  or`<br>`    circle shape`<br>`    square shape` | one stored link: a shape is a circle or a square, and neither is asserted |

**Why.** The second review: "May be true union type like in Rust and so on
must be defined via `or`, not `and`." `and` stores one link per member, so
every member holds; a union under `and` asserts all its alternatives. `or`
is stored as one link and is taken apart only by the rules of
`networks/rules/alternatives.lino`, which settle an alternative when the
others are refuted. The second bad row was written by habit in a JavaScript test of this
pull request, which then counted two links where it expected one: it is now
an error that says "every member of `or` is a link".

### A12. Two reasons in one entry

| | text (`data/allowlist.lino`) |
|-|------|
| **bad** | `tokio:`<br>`  and`<br>`    allowlist proper noun async runtime`<br>`    allowlist proper noun crate name` |
| **best** | `tokio: allowlist proper noun async runtime crate name` |

**Why.** The two members were the same statement twice with different
wording, a leftover of merging two allow-lists. It needed no conjunction; it
needed one sentence.

### A13. Facts that are not definitions

| | text |
|-|------|
| **bad** | `q1: member q1` |
| **best** | `q1`<br>`  member q1` |
| **bad** (`f2c52a7`) | `nesting.left: nesting nesting.left`<br>`nesting.left: (a b c) ((a b) c)` |
| **bad** (`21c53ba`) | `nesting.left:`<br>`  and`<br>`    nesting nesting.left`<br>`    ((a b c))` |
| **best** | `nesting.left: nesting nesting.left`<br>`  reads (a b c)`<br>`  yields ((a b) c)` |

**Why.** The example of left nesting was written as a second definition,
"from `(a b c)` to `((a b) c)`". Under left nesting those two are the same
list, so the link was reflexive and showed nothing; the second form wrote
down exactly that, `((a b c))`, and nobody read it. As two descriptions with
words of their own, `reads` and `yields`, the example says what it is an
example of, and the suite case `the-nesting-of-a-list-is-data-with-an-example`
checks both.

`q1: member q1` was meant as "`q1` has the member `q1`" (a Quine
atom) and reads as "`q1` is a `member`". A fact about a thing is written
under the thing. When the mechanical conversion met this line it took it for
a typing, because it has the shape `x: t x`; it had to be corrected by hand,
which is how the mistake was noticed.

### A14. A property written predicate-first

| | text (`networks/theories/dtt.lino`) |
|-|------|
| **bad** | `(small Nat)` |
| **best** | `Nat`<br>`  small` |

**Why.** `(small Nat)` is an anonymous link from `small` to `Nat`: it
describes `small`, by `Nat`. `small` is also the name of a foundation, and
the foundation reader stopped with "foundation `small` is described by
`Nat`, which is not a binding". The strict reader was right and was kept;
the fact was wrong. Subject first: the thing, then what is said of it.

## Part B. What the reader and the writer did silently

Each row is a text that was read as something the author did not mean, with
no message. "Better" is shown where there was an intermediate state.

| # | text | bad: what happened | best: what happens now |
|---|------|--------------------|------------------------|
| B1 | `x` on a line of its own | read as the point `x: x x`, so every description header added a link | a bare name asserts nothing; it is only the place to indent descriptions under |
| B2 | `x:` + one indented line `a b` | the body was stored twice, `x: (a b) (a b)` | the same link as `x: a b` |
| B3 | `x:` with nothing after it | read as the bare name `x` (the parser drops the colon); a forgotten body defined nothing | error: "defines `x` as nothing"; the reader checks the source line |
| B4 | `(t x)` | read as the typing `x: t x`, so no one-word description could be written | an anonymous link, stored as written; typing is a definition or a described parent |
| B5 | `x` + indented `and` + members | read as "`x` is described by the word `and`", and the members as descriptions of that | error: the colon was forgotten, a group stands under `x:` |
| B6 | `x: (and (a x) (b x)) (c x)` and lines after a group inside `x:` | the trailing values became part of the definition | error: "`x` has more values after its `and` group" |
| B7 | `shape: circle or square` | the link from `circle` to `(or square)` | error: "every member of `or` is a link" |
| B8 | a policy written `exclusive: a b` | defined the word, stated no policy, merged with 0 conflicts | refused by `Policy::read` (API and `--policy`) |
| B9 | `x:` + `and` + one member | stored as the doubled term `x: (and (a x)) (and (a x))` | error: "`and` joins at least two links" |
| B10 | a line indented with a tab | the parser saw no indentation: four top-level links instead of one definition | error naming the line |
| B11 | `((x: a b) (p o))` written by hand | first kept literally as a link about the *link*, with a rule and a lint finding to recover the meaning (**better**: it worked, through two more mechanisms) | read as the description of `x` it is in the parser's output; a mention is written `((x: a b)) (p o)` |
| B12 | a rule, or an `or` link, printed in a record or a message | a pair nested to the left was printed flat: `r: rule (and A B C)` reads as a conjunction of three, `or (a x (b x))` as a list | `r: rule (and A B) C`, `or (a y) (b y)` |
| B13 | a mention record | printed with three opening parentheses | two: `((set: type set)) (provenance zfc)` |
| B14 | premises in a proof trace | anonymous links in double parentheses, `((used x))` | `(used x)` |
| B15 | a name that contains `"` or starts with `#` | written with a backslash escape the parser does not read | written by the parser's own `quote_reference`; a round-trip test |
| B16 | a link that really leads to a keyword, `((x and) (p o))` | refused with the message of B5: the guard looked at the link the parser returns, and the written-out link has the same parts. The writer printed such a network as text the reader then rejected | the guard recognises the *layout* of B5 (a keyword alone on an indented line), which the parser returns differently; the link is read and written back |
| B17 | `x: # note`, and `x:` with only comment lines under it | the comment counted as a body, so the empty definition of B3 passed as the bare name `x` | the same error as B3 |
| B18 | `x:`, a comment line at the margin, then the indented body | the comment line counted as the end of the definition: "defines `x` as nothing", for a text the parser reads correctly | a comment is skipped; the body is the next line that is not one |

**The lesson of the whole table.** Each silent reading was discovered late
and by accident: by a test that counted two links instead of one, by a
conversion script that stopped on a file, by a merge that reported nothing.
A reader that accepts every text makes every slip a different network. The
guard is cheap; the suite case `malformed-groups-are-explicit-errors` pins
each one.

**A second lesson, from B11.** The better state was *correct* and was still
replaced. It kept the literal link, added a rule that derived the
description from it, and added a lint finding for the combined form. Three
mechanisms did what one reading does, and three other readers of stored
facts (foundation resolution, the dictionary loader, the merge policy) do
not derive, so each would have needed the rule's knowledge again. When a fix
needs a second mechanism to undo its side effect, the first mechanism is in
the wrong place.

## Part C. Defects found in the code

Two columns: these were corrected in one step. They are listed because each
was a wrong result that tests had not caught.

| what was wrong | how it was found | what is right |
|----------------|------------------|---------------|
| A proof search cut off by the depth bound answered `not-derivable-within-axioms` | a suite under the `small` foundation expected `resource-bound` | a truncated closure can only say `resource-bound`; "not derivable" needs a fixed point |
| Conclusions that share an existential variable were evaluated one by one, and a stray negation made a theorem `both` | a mutation of a theorem | open conclusions are joined into one query |
| The consistency theorem did not see `(flies b)` against `(not (flies b))` | writing the theorem's own suite | a link pattern unifies with an anonymous pair |
| `merge-contains` with no argument panicked on `len() - 1` | a test that calls every listed query | `checked_sub`, and an error |
| `import` with an unknown foundation fell back to the default | an API test | the same error the kernel gives |
| The importers wrote the word `rule` whatever the foundation calls it | converting the importers to descriptions | the word comes from the foundation in use |
| A KIF relation of several arguments was planned as `a: rel (b c)`, which reads `(rel a b c)` and `(rel a (b c))` as one link | reviewing the mapping before writing it | the curried form |
| The KIF importer kept `\r\n` inside a multi-line string, so the hash depended on the platform | converting the fixtures to CRLF | line ends are normalised before reading |
| FrameNet "See also" was read as directed from the other frame | counting: 86 pairs each way | read from the frame the file describes |
| A named graph was named by its *quoted* term | an N-Quads test | the raw name |
| `merge` of 1,223 files ran out of memory at 146,396 links: every fact stored its context name, and the merged context was named by joining all input names | merging the FrameNet directory under a memory limit | one shared name per context |
| Exponents of the 65 semantic primes were silently dropped: the exponent files sort before the file that defines the primes | a test that counts them | exponents are attached after every file is read |
| Thirteen concept words were also on the allow-list, so the coverage check could not tell which rule covered them | a test | a concept is not allow-listed |
| Three concepts had no mapping to another ontology, and the definitions used 76 words that nothing covered | tests that state requirements R3 and R5 of issue #1 | mappings and entries added, tests kept |
| `src/kernel/network.rs` grew to 1,276 lines; CI caps a file at 1,000 | the CI run of that push | the notation reader is a module of its own |
| `merge` renamed an isolated description, `(bob (age 5))` to `(bob (a.age 5))`, and left what was indented under it describing the old link, which was no longer in the network. A name isolated as exclusive kept its old spelling where another name of the same context mentioned it | an independent review of the finished change | what describes an isolated link follows it, to any depth, and the context that defined an isolated name says the new name everywhere (`what_describes_an_isolated_link_follows_it`) |
| The equivalence prover followed a description to its property and stopped, so a description of a description changed neither the verdict nor the canonical hash | the same review | the move leads to the describing link, which has its own descriptions (`the_description_of_a_description_distinguishes`) |
| `r: rule a b` was taken for a rule with the premise `a`, although a name alone states nothing | the same review | a side of a rule or a theorem is a link or a list of links (`a_rule_of_plain_names_is_no_rule`) |
| The dictionary loader moved the source line of a defined concept to a later one-line description of it, `thing (alias item)` | the same review | a record written for a name that has a definition describes it (`a_one_line_description_does_not_move_the_definition`) |
| What the loader made of a line depended on whether `ru: lexicon ru` stood above it: below, the description of the language became a concept named `ru`, and the word `ru.thing: вещь thing` a relationship | the same review, and the test written for it | the languages of all files are found before any line is read (`a_language_is_one_wherever_it_is_declared`) |
| The KIF importer let a described sentence through one link deeper than its bound: the bound was checked on the parts, before the description was built around them | the same review | the check counts the two links the description adds (`the_link_of_a_sentence_is_never_deeper_than_the_bound`) |
| Reading a triple as a description doubled the memory of an import and of the merge (the merge went from 1.15 GB to 2.1 GB), and OpenCyc no longer imported under 2.5 GB. A copy of a term was a copy of its whole tree, and a description `(x (p o))` shows its property in its id, in its target and in every index | measuring the published ontologies again after the change of form; every test passed, since no result was wrong | terms are immutable and their parts are shared, so a copy is a reference (`a_copy_of_a_term_shares_its_parts`); an importer makes the term of an IRI once. The same merge takes 1.1 GB and writes the same bytes; [`popular-ontologies.md`](popular-ontologies.md) has the three measurements side by side |
| The table of prefixes the importers write names with was a Rust array: a caller could add a prefix with `--prefix` but not rename one or take one away, so the choice of how a foreign name is spelled was code, not data | the third review: "everything must be configurable, redefinable, replaceable" | the table is the network `networks/prefixes/well-known.lino`, compiled in with `include_str!` and replaced as a whole by `--prefix-table` (API `prefix_table`); `--prefix` still wins (`a_prefix_table_replaces_the_built_in_one`) |
| The parser's rule `whole` took a line spanned by *any* category as parsed, so in arithmetic a lone `7` had four parses (number, factor, term, expression), and an English line that is only a noun phrase parsed | writing the description of the parser for `architecture.md` | a grammar names the category a line must be on its context (`grammar.en` described by `start english.sentence`), and `whole` requires it (case `a-line-is-parsed-only-as-the-category-its-grammar-starts-with`) |
| The text importer wrote a token as `(p (token (w q)))`, nested to the right, while every n-ary link, the parser's premise `($i (token $w $j))` included, nests to the left: `((token w) q)`. No rule matched a token and no line parsed. The unit test compared the importer's output with strings written from that same output | the integration test that proves every line of `text.txt` parses (`every_line_of_a_text_parses_and_an_ambiguous_one_twice`) | the importer builds `((token w) q)`, and the unit test expects `(doc.1.0 (token the doc.1.1))`, the spelling the reader gives a three-part link |
| The English grammar's word `small (category english.adjective)` became a binding of the foundation `small`, and every case of the foundations suite that selects it failed with "binds unknown role `category`": a foundation took its bindings from every context | the conformance run after the grammars were added | a binding counts only in a context that defines the foundation; another network rebinds one by stating its definition again (cases `a-word-of-the-same-name-does-not-rebind-a-foundation`, `another-network-rebinds-a-foundation-by-defining-it-again`) |
| The grammars named their categories `en.noun`, `ru.object`, `es.noun`: `en.` already names the kernel's English words and `ru.`, `es.` the lexicons' entries, so `ru.object` was at once a Russian category and the lexicon entry `ru.object: объект object` | the lexicon test, which found the name defined twice | the namespaces `english.`, `russian.`, `spanish.` and `arithmetic.` |
| The relation that gives a token its kind (`word`, `numeral`, `symbol`) was called `kind`, which is one of the semantic primes; its Spanish word `tipo` is already `type`, so the Spanish rendering was no longer lossless | the dictionary and lexicon tests | the relation is `shape`, a word no other network uses; Russian `начало` (already `source`) became `старт` for `start` |
| `kernel lint` parsed a whole document into one tree and the CLI held its text three times: the lint of the 36 MB merge of the published ontologies took 1,251 MB, so the merge with the Gene Ontology (141 MB) could not be checked in the 3.1 GB the run had | linting the output of the merge on disk, the first merge large enough to show it; `experiments/lint-memory.sh` | `kernel lint` reads one top-level statement at a time and holds the text once: 52 MB for the 36 MB merge, 1,024 MB for the 607 MB merge of every source, where what grows is the set of names seen ([`popular-ontologies.md`](popular-ontologies.md), "Every source in one network") |
| The merge held every input and the merged network in memory, so with the Gene Ontology added it did not fit 3.1 GB, and one network of every source was written down as not produced | the `whole` stage of the experiment | `kernel merge --spill` reads one input at a time into buckets on disk and merges one bucket at a time, the same links as the merge in memory (`merge_on_disk_writes_the_links_of_the_merge_in_memory`); every source, 13,886,351 facts, merged in 1.6 GB |
| The text importer and the word check split a word at every combining mark, because a mark (category M) is not alphanumeric: `café` written with a separate accent, Hindi with its vowel signs and virama, became several tokens and a `symbol` of the mark alone | a review of the new code by a reader who had not written it, with NFD and Devanagari input | both read a line in graphemes (`unicode-segmentation`), so the marks after a letter stay in its word (`combining_marks_stay_in_their_word`, `tokenize_basic_prose`) |

## Part D. How the work was done

| # | bad | better | best |
|---|-----|--------|------|
| D1 | Three limits of the parser (no comments, no blank lines, no colon in a reference) were copied from an earlier note into the case study, the audit and an issue filed upstream. All three were false for the version in use. | Correcting the three sentences. | Measuring: `experiments/lino_parser_limits.rs` runs twenty-nine documents and prints what the parser returns; the documents quote its output, and the upstream issue was corrected in a comment. |
| D2 | Assuming a bare name arrives from the parser as a reference. It arrives as an anonymous link with one value; the loader built on the assumption reported `0 relationships`. | A debug test, deleted after use. | `experiments/lino_definition_and_description.rs`: twenty-two documents, kept, and the table in `notation.md` is its output. |
| D3 | Quoting a number from memory: "566 checks" (it was 546), "35 network files" (36), "4 conflicts" (an artefact, see A8). | Re-counting when a reviewer might ask. | A number is pasted from the command that prints it, in the same change that makes it true. |
| D4 | Quoting an error message from memory: the first draft of `notation.md` quoted a `lint` message that the program did not print. | — | Run the command; paste the output. |
| D5 | Naming a function that does not exist: `kernel::api::handle` in the roadmap and a plan (it is `run_json`); `global = true` on an option that is not global; "the scanner skips links". | — | A document states what a file in the repository states; the sentence is written with the file open. |
| D6 | Changing a message and leaving a test that asserts the old one; found by the full test run after the documentation had started. | Running the one test file. | Search the repository for the old text before changing it: tests, suites, documents and the JS tests quote messages. |
| D7 | Converting hundreds of files with a script that paired quotes by a regular expression. It rewrote JSON inside Rust raw strings into text that did not compile. | Reverting the files and repairing by hand. | A converter scans the host language properly (a real string scanner), is run on one file first, and its output is read. Files that also hold hand edits are never reverted wholesale. |
| D8 | Converting the conformance suites line by line. A quoted expectation that spans several lines was cut apart. | Restoring the file. | A converter works on the parsed document, or the file is converted by hand; `notation.lino` was. |
| D9 | Trusting the converter where it reported nothing. It turned two definitional patterns of the bootstrap into description patterns, read `q1: member q1` as a typing, and dropped the typing lines of the policy. | Fixing what the tests caught. | The converter prints every block it does not recognise ("left as it is") and those are converted by hand; the suites are run after every directory. |
| D10 | The second review comment arrived while the work on the first was running and was read only at the final check of comments, after the first had been declared done. | Reading the comments at the end. | Fetch all comment endpoints (issue, pull request, inline, reviews) at the start of every working session and before every push. |
| D11 | The first review already proposed the final form of several parents. It was recorded as a rejected alternative. | — | When a reviewer offers a form and says they are not sure, measure both forms against their own test ("what reads as an error?", "what cannot the link exist without?") before choosing a third. |
| D12 | A commit message said an alignment covers DBpedia; it did not. A comment posted upstream contained a clause nobody had checked. | Correcting both before or right after publishing. | The same rule as D3 to D5 applies to commit messages and comments. |
| D13 | A structural hash was used to show that two imports differ; it is blind to names, so the two were "equal". | — | Compare imports with the named hash; the documents say which hash a number is. |
| D14 | Claiming a rule that nothing enforces ("a concept is declared once across all files") in a plan. | — | A rule in a document names the test that enforces it, or says that nothing does. Long rules are written as blocks *by convention*: the writer puts every definition on one line and nothing checks line length. |
| D15 | Measuring memory by polling `/proc`: runs of a few milliseconds showed 92 kB. | A faster poll. | `wait4` accounting, with the floor of the method stated next to the numbers. |
| D16 | After triples became descriptions, the documents kept the times and sizes measured before, on the ground that only the text form had changed. | Re-measuring when the documents were swept for old numbers; that is how the defect of part C that begins "Reading a triple as a description doubled the memory" was found. | A change of what a link *is* changes what it costs. The measurement is run again in the same change, and the old and new numbers stand side by side. |
| D17 | "The machine has about 3 GB" was written from one failed run, and `free` on the same machine says 12 GB. | Asking for 6 GB; the command was ended by the system at 2.5 GB (exit 137). | Read the cap where it is set (`memory.max` of the control group: 3,135,365,120 bytes) and quote that, with both attempts in the report. A limit is stated as "this did not fit here, at this size", never as "this cannot be done". |
| D18 | `run.sh` was edited while it was running. A shell reads its script as it goes, so the run ended in a syntax error after its last stage. | Checking that every stage had finished before the error. | A script that is running is not edited in place; the stages it wrote were run again from the finished script. A change needed during a run is written to a new file and moved over the old one (`mv`): the running shell keeps reading the file it opened, and the next run reads the new one. |
| D19 | The change of form was called correct when every test, suite and parity run passed. A review by a reader who had not written it then found the nine defects of rows B16 to B18 and of the six rows of part C from "`merge` renamed an isolated description" to "The KIF importer let a described sentence through": every one a case the tests did not have, in code the change had touched. | Reading one's own diff again. | A change of what the text means is read by someone who did not write it *before* it is called done, with the instruction to try inputs and not to read claims. Each finding becomes a test that fails first. |
| D20 | The merge of the three largest dumps did not fit in memory. The limit was measured and stated exactly (D17), and the fix, a merge that does not hold its inputs, was written down as a later milestone. | Stating the limit with its numbers. | A requirement the code cannot meet yet is work, not a limit: the merge on disk (`kernel merge --spill`) was written in the same pull request, checked against the merge in memory link for link, and run on the dumps ([`popular-ontologies.md`](popular-ontologies.md)). A limit is reported only when it is outside the code: a licence, a download that needs an account. |

## Before a change: the checklist these lessons give

- Is every line under a `name:` something the name cannot exist without? If
  not, it is a description.
- Does `kernel lint networks data` print `0 names defined twice`, and does
  `every_name_has_one_definition_in_its_corpus` pass?
- Is every `and` a conjunction, and every set of alternatives an `or`?
- Does every new way to mistype the text produce an error with a message,
  and is the message pinned in `malformed-groups-are-explicit-errors`?
- Was every number, message, name and parser behaviour in the documents
  pasted from a run made after the last change?
- If the change touches what a link or a term is, were the large inputs
  measured again (`experiments/popular-ontologies/run.sh`)?
- Were the review comments fetched again before the push?
- Was the change read by someone who did not write it, with inputs of their
  own, after the tests passed?
