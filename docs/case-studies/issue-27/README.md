# Ontology foundations, scope, and language round trips

[Issue #27](https://github.com/link-foundation/meta-ontology/issues/27) revisits
the work tracked in the repository. The [intake snapshot](data/intake.json)
keeps the issue text and the initial state of [PR #28](https://github.com/link-foundation/meta-ontology/pull/28).
There were no linked sub-issues, issue comments, PR conversation comments,
inline comments, or reviews at intake. The comparison base is release
[v0.18.0](https://github.com/link-foundation/meta-ontology/releases/tag/v0.18.0)
at commit `9b209f32436a6e931915b0bddd84a7c08f663eac`.

## What the repository can check

A foundation specifies notation, evidence, verdicts, and bounds as links.
Core and symbolic foundations use different notation and give the same four
evidence outcomes on [the paired fixture](../../../networks/conformance/foundations.lino).
The closed-world fixture demonstrates that a profile can also make a
deliberately different claim about missing evidence. The
[eleven host study](../issue-13/verification.md) provides a separate witness
for running the same admitted application over eleven carrier vocabularies.

Merge can retain separate meanings for the same root name. In
[the merge fixture](../../../networks/conformance/merge.lino) two worlds share
a root spelling, but an explicit policy gives each reference a local identity
and preserves its provenance. Switching input order gives the same number
of conflicts with the same materialized references. The
[upper alignments](../../../networks/alignments/upper.lino) record explicitly
chosen relationships between external roots. Identifying roots by spelling
would collapse distinctions in the merge fixture. Bisimulation can witness a
structural relationship and still needs an interpretation for claims about
the referents.

The [self-theorem suite](../../../networks/conformance/self.lino) now exercises
negative evidence about consistency. Before the fix, the theorem used the
presence of a contradiction flag as its conclusion. Asserting a fact and
its negation did not itself derive that flag or refute the theorem. The
updated [theory](../../../networks/theorems/self.lino) detects that conflict
and derives explicit negative support for the claim that the fact is
uncontested. The regression applies to named facts and anonymous links and
keeps an unrelated fact provable. The old network failed four new assertions
when run with the new suite. The updated network passes all 76 assertions in
that suite.

Run the new regression against the released networks to reproduce the failure.

```sh
baseline=$(mktemp -d)
git archive 9b209f32436a6e931915b0bddd84a7c08f663eac networks | tar -x -C "$baseline"
cp networks/conformance/self.lino "$baseline/networks/conformance/self.lino"
target/debug/meta-ontology kernel conformance "$baseline/networks/conformance/self.lino" \
  -n "$baseline/networks"
```

## Text, concrete trees, and interpretations

In the importer host API a `parse` request takes a `network` and UTF-8 `text`.
The network supplies the existing chart rules, a grammar with a start
category, and optionally a selected foundation. The importer starts one
segment per nonblank line. An explicit `context` or native `--context` can
name the new segments and positions when the network already contains
parsed inputs. The host rejects overlapping positions to keep earlier text
from providing readings for the new document. Each segment's `readings`
contain a ground Links Notation `tree`, a `verdict`, a `reason`, and a proof
`trace` for each alternative.
The result also reports a verdict for every line together and whether the
bounded closure completed. At the fixed point a line without a reading
follows the foundation's treatment of absent evidence. An unfinished
closure leaves the whole-text result unknown.

An `emit` request takes one concrete `tree`; its response contains `text` and
the `tokens` it emitted. Emission writes the lexical leaves in order using
canonical spaces. The importer folds case by default; `keep_case` preserves
it when the grammar supports the supplied forms. Successful emission
preserves the token sequence, including punctuation. To verify a target
syntax, parse the emitted text using that syntax's grammar.

```sh
cargo build --locked --bin meta-ontology
printf '%s\n' 'The cat sleeps.' |
  target/debug/meta-ontology kernel parse - --json \
    -n networks/grammar/parser.lino networks/grammar/en.lino > /tmp/ontology-readings.json
tree=$(jq -er '.lines[0].readings[0].tree' /tmp/ontology-readings.json)
target/debug/meta-ontology kernel emit "$tree" --json
```

These commands also run through the same JSON API as the JavaScript CLI,
WebAssembly, and the HTTP kernel route. [Parity tests](../../../js/tests/parity.mjs)
compare native and WebAssembly responses for the ambiguous English sentence,
formal arithmetic, overlapping input positions, and valid and invalid
emission, including a byte-order mark used as a lexical token.

The [round-trip profile](../../../examples/ontology-roundtrip/profile.lino)
shows the additional data needed to preserve meaning across languages.
The rules recognize English and Spanish statements and formal predicate
calls, derive one common term, and realize a concrete tree in the requested
language. The driver emits that tree, reparses it, and proves both syntax
acceptance and equality of the recovered term within the profile.
The test exercises 18 directed cases covering all nine source-target pairs
for two statements and checks that the two meanings remain distinct.

```sh
cargo run --locked --example ontology_roundtrip
cargo test --locked --example ontology_roundtrip
cargo test --locked --lib import::api::tests
target/debug/meta-ontology kernel conformance networks/conformance -n networks
target/debug/meta-ontology kernel lint networks data
```

## Acceptance and evidence

The [requirements register](requirements.md) traces the issue's individual
requests and R1–R47 to existing evidence, changes in this PR, and criteria
that remain open. The [research notes](research.md) compare independent
standards and tools, explain where the existing evidence applies, and give
observable completion criteria. The widest readings of the request remain
open. Complete theory profiles require named semantics and checked
translations, full root coverage requires a defined source inventory and
authorized data, and unrestricted language fidelity has no finite reference
corpus or specified interpretation.
