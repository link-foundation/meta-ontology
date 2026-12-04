# Compare the meaning of expressions

Pass two or more quoted arguments. Multiple clauses within an argument form a conjunction. Separate them with periods. The example folds letter case and normalizes whitespace. The final period is optional.

```sh
cargo run --locked --example meaning_comparison -- \
  "The robin is a bird." \
  "The redbreast is avian. The redbreast is an animal." \
  "The robin is an animal." \
  "The robin is not a bird." \
  "The crane is a bird."
```

The JSON report lists the original expressions, their interpretations, and every pair in input order. Pair indices start at zero. Each grounded interpretation lists its asserted claims and inferences with the rule used. Each pair of grounded expressions includes the following fields.

| Output | Meaning |
|---|---|
| `relation` | `equivalent`, `left_entails_right`, `right_entails_left`, or `incomparable` under the profile |
| `similarity` | Jaccard similarity over the two sets of signed claims after inference |
| `shared`, `left_only`, `right_only` | The intersection and both directional differences between those sets |
| `conflicts` | Claims from the left with explicitly opposite evidence for the same subject and class on the right |

The first pair above is equivalent and scores 1. The bird claim entails the animal claim and shares one of three consequences with it. The denial disagrees with the bird claim explicitly. The crane has two candidate referents, so comparisons involving it have `comparison: null`. Use “the sandhill crane” or “the tower crane” to choose a referent. Unknown clauses, empty clauses, and bounded rule runs also produce null comparisons. The corresponding interpretation gives the reason.

The [Links Notation profile](profile.lino) defines the supported subject phrases and class predicates. It maps “the robin” and “the redbreast” to the same referent in this example. The example uses the repository’s RDFS membership rule to infer broader classes and a profile rule to carry explicit negative evidence down the class hierarchy. Add phrases or subclass links in the profile to model a different vocabulary, then run `cargo test --locked --example meaning_comparison`.

The [issue #19 case study](../../docs/case-studies/issue-19/README.md) defines the comparison contract and reproduces the RDFLib and RDFS comparison.
