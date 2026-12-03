# Grounded JSON API

Use `meta-ontology kernel api` with one JSON request per line or pass the same object to the JavaScript loader's `kernel.run`. The grounded command uses strict LiNo with one named declaration and two resolvable endpoints per occurrence. Explicit forward references and cycles are supported. Set `materialize: true` to register nested, explicitly named declarations. Parse, resolution and execution errors return diagnostics without partial output.

## Inspect

```json
{"command":"grounded","network":"type: type type\nfirst: first type\nend: type end","targets":["type","first","end"],"compare":["first","end"]}
```

The result contains occurrence and grounded counts, and each target includes the selected name, original zero-based declaration ordinal, local poles, an exact rooted table, and a grounded table or `null`. `compare` adds booleans for occurrence identity, exact graph identity and observed bisimulation. Its `grounded` answer is `null` when either side lacks a finite grounded witness. Use `body` to select an orientation body and `context` to select its marker. Without `context`, exactly one valid marker for that body must exist. Without either input, inspection uses the stored pole order. Exact tables can be compared as compact JSON arrays of integer pairs across runtimes and across consistent renamings.

For pattern alpha equivalence, send `{"command":"pattern-equivalent","a":"($x: $s $t)","b":"($id: $start $end)"}`. The equivalence preserves literals, tree shape, positions and variable repetitions. The ordinary matcher can therefore distinguish `($x: $s $t)` from `($x: $x $x)`.

## Prove and verify

- `operation: "prove"` requires a strict `network`, `body`, and `package`. Pass `context` to select a marker where needed. `root` defaults to the identifier `type`.
- The package is a duplet of the selected marker and a proper list of admissions. Each admission is a pair of the marker and a payload. A payload headed by the structural rule tag is a rule. The other payloads are explicit facts.
- The default R1 profile derives role and grammar tags from the ordered five-link basis and their structural extensions. It validates admissions for declared types before interpreting instance and subtype facts. To evaluate an application over a different basis, supply `grammar` as a list of exactly four distinct tags in literal, variable, pair and rule order. Use the selected root as the list terminator. This mode supplies the general rule interpreter. Domain typing rules can be expressed in its admitted packet. [Default R1 packet](../../../examples/grounded/type-anchor.lino) · [Explicit grammar](../../../examples/grounded/replaceable-anchor.lino)
- `goal` selects a fact by name or by a three-name array `[role, subject, object]`. Optionally supply `against` in the same form for independent negative support and `relation: [role, subject]` to list supported objects. Verdicts are `PROVED`, `REFUTED`, `CONFLICT` and `UNKNOWN`. A checked relation returns `BOUND` or `UNBOUND` in `relation_status`, with an empty `objects` array for `UNBOUND`. `COMPLETE` means the checked rule set reached its finite fixed point. It gives no claim about external truth.
- `operation: "verify"` takes the same package and a `receipt` from `prove`. The digest pins structural data, registered occurrence names, the local frame, root, grammar and package. Reuse the receipt with the same package identity. The checker validates the supplied derivation and returns `VALID` or an error. When verifying unsupported goals, the verdict can be absent, since a supplied subproof need not be exhaustive.
- A request may set `max_work` (defaults to 100,000, maximum 1,000,000) and `max_rounds` (defaults to 32, maximum 256). Limits apply to search and replay as relevant. The source cap is 1 MiB, the link cap is 8,192 and inspection can return at most 32 target tables. Cycles in executable lists or terms are invalid even though they remain valid graph data.

## Merge

Use `{"command":"grounded","operation":"merge","inputs":[{"name":"a","text":"x: x x"},{"name":"b","text":"x: x x"}]}`. The resulting network qualifies each name with its source. `provenance` maps each qualified occurrence to the source name, original name and declaration ordinal. The output is deterministic under input permutation. An optional `alignments` array accepts `{name, role, left, right}`. Each of `role`, `left` and `right` is a two-string selector `[source,name]`. This creates an ordinary duplet encoding the stated alignment. Admit appropriate facts and rules in a context to give the alignment logical effects. Scoped union provides an occurrence-preserving merge for strict finite packages. For format import and legacy merge policies, use the existing `import` and `merge` commands.

## Encode and decode a document

```json
{"command":"grounded","operation":"encode-document","document":{"kind":"example","values":[5,true,"пример",null]}}
```

The result includes a LiNo `network`, the document's `entry` and a `links` count. Supply the returned network and entry to `operation: "decode-document"`. Decoding requires a strict network, valid tag basis, valid UTF-8 and a well-formed finite payload. The codec preserves JSON value equality, including numbers representable by the JSON API. JSON whitespace, source number spellings and member order are presentation details. Wrap raw source text in a string when the spelling must round-trip exactly. The document grammar is fixed, with a nesting limit of 48 levels.
