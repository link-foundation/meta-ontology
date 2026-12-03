Correction to the report above, after measuring the Rust crate at **0.32** instead of quoting what was met on 0.13. Three of the four "parser behaviours" no longer hold, and three others were found. The measurement is a small program that parses twenty-nine short documents and prints what the parser returned: `experiments/lino_parser_limits.rs` in https://github.com/link-foundation/meta-ontology/pull/12 (`cargo run --example lino_parser_limits`).

## No longer true on 0.32 (please disregard items 1–3)

| reported for 0.13 | measured on 0.32 |
|---|---|
| 1. blank lines between statements are an error | accepted: between statements, inside an indented definition, at the start and at the end of a document |
| 2. no comment syntax | a line starting with `#` is a comment, and so is ` # …` after a statement; inside a reference (`b#c`) and inside quotes `#` is part of the name |
| 3. a colon inside a reference is an error | accepted: `owl:Class: rdfs:Class owl:Class` parses with the id `owl:Class` |

The kernel no longer strips blank lines, and its data files now carry `#` comments.

## Still true

4. **Compound ids are not accepted.** `(a b): c d` fails with `Syntax error at line 1, column 6: expected end of line, "(" or a reference, found ":"`; the quoted form `'a b': c d` parses. Whether an id may be a link is a design question for the notation; a sentence in the grammar documentation would settle it either way.

## Newly found on 0.32

5. **A tab is not indentation, and nothing says so.** `"x:\n\tand\n\t\ta x\n\t\tb x\n"` parses without an error into four top-level links (`x`, `(and)`, `(a x)`, `(b x)`) instead of one definition. The document silently changes shape. The kernel now refuses a tab-indented line itself; an error (or tab support) in the parser would protect every other consumer.
6. **A parenthesised group continued on the next line reads unexpectedly.** `"a: (b\n  c)\n"` parses as `(a: ((b) ((b) (c))))`, with `b` twice. Either a parse error or `(a: (b c))` would be less surprising.
7. **`//` is not a comment.** `"// a comment\na: b a\n"` parses as two links, the first being `(// a comment)`. That is consistent with `#` being the comment character, but worth one line in the documentation, since it is the comment marker of many other notations.
8. **A `#` at the start of a line hides a definition whose name starts with `#`.** `"#x: b #x\n"` parses to nothing, while `a: #b a` keeps `#b` as a reference. The name has to be quoted in the first position. Consistent, but worth documenting next to the comment rule.

The model findings and the proposed migration in the report are unchanged, except that step 1 now reads "fix or document behaviours 4–8".
