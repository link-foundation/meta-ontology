#!/usr/bin/env python3
"""Regenerate networks/semantics/operational.lino.

The operational semantics is data: every name is defined once, by the link
`name: kind name` (or `name: pattern shape`), and everything else said of it
is a description indented under that definition. A name another file defines
(`kernel.store`) is described here under its bare name. Writing the file
through this script keeps the many `query.*` entries uniform and makes sure
every word the file uses is also defined (the self-definition theorems in
networks/theorems/self.lino then prove that claim).

Usage: python3 experiments/write_operational_semantics.py [output-path]
"""
import sys


def block(name, definition, *descriptions):
    """A definition and the descriptions indented under it."""
    return f"{name}: {definition}\n" + "".join(f"  {d}\n" for d in descriptions)


def describe(name, *descriptions):
    """Descriptions of a name that is defined in another file."""
    return f"{name}\n" + "".join(f"  {d}\n" for d in descriptions)


def kind(word, of):
    return f"{word}: {of} {word}\n"


out = ["semantics: context semantics\n"]

out.append("relation: type relation\n")
for word in """input output indexes binds refines runs applies adds records
default when yields after by ignores keeps returns restricts reads has named
judged derives explains sorted spells""".split():
    out.append(kind(word, "relation"))

out.append("part: type part\n")
for word in "id source target head name".split():
    out.append(kind(word, "part"))
for word in """fact substitution network partition colour goal boolean names
text example condition support algorithm alternative answer property""".split():
    out.append(kind(word, "type"))
for word in "a b c".split():
    out.append(kind(word, "example"))
out.append(kind("sha256", "algorithm"))
for word in "no-new-fact bound-reached conclusion-cut nothing-cut no-instance".split():
    out.append(kind(word, "condition"))

out.append(describe("kernel.store", "input duplet", "output fact", "indexes id",
                    "indexes source", "indexes target", "indexes head"))
out.append(describe("kernel.match", "input pattern", "output substitution", "binds variable"))
out.append(describe("kernel.bisimulate", "input network", "output partition",
                    "refines colour"))
out.append(describe("kernel.evaluate", "input goal", "output belnap", "runs rule"))

out.append("variable: pattern ($v: $v $v)\n")
out.append("variable.prefix: variable $\n")
out.append("nesting: type nesting\n")
out.append(block("nesting.left", "nesting nesting.left", "reads (a b c)", "yields ((a b) c)"))
out.append(block("nesting.head", "nesting nesting.head", "reads (a b c)", "yields a"))

out.append("notation: type notation\n")
for word in "indented duplet prefix triplet".split():
    out.append(kind(f"notation.{word}", "notation"))
spellings = [f"reads notation.{w}" for w in "indented duplet prefix triplet".split()]
out.append(block("notation.definition", "notation notation.definition", "spells link",
                 "keeps name", "yields fact"))
out.append(block("notation.description", "notation notation.description", "spells property",
                 "default notation.indented", "ignores name", "yields fact"))
out.append(block("notation.conjunction", "notation notation.conjunction",
                 "named conjunction", *spellings, "default notation.indented",
                 "yields fact"))
out.append(block("notation.disjunction", "notation notation.disjunction",
                 "named disjunction", *spellings, "default notation.indented",
                 "keeps alternative"))
out.append(block("notation.single-definition", "notation notation.single-definition",
                 "spells name", "by notation.definition"))

out.append("rule.shape: pattern ($r: rule ($premises $conclusions))\n")
out.append("premise: pattern premise\n")
out.append(block("premise.conjunction", "pattern (and $p $q)", "premise premise.conjunction"))
out.append(block("premise.negative", "pattern (not $p)", "premise premise.negative"))
out.append(block("premise.typing", "pattern ($x: $t $x)", "premise premise.typing"))
out.append(block("premise.description", "pattern ($x ($p $o))",
                 "premise premise.description"))

out.append("derivation: type derivation\n")
out.append(block("derivation.round", "derivation derivation.round", "applies rule", "adds fact"))
out.append(block("derivation.step", "derivation derivation.step", "records rule", "records premise"))
out.append("bounds: type bounds\n")
out.append(block("bounds.max-facts", "bounds bounds.max-facts", "named max-facts", "default 10000"))
out.append(block("bounds.max-rounds", "bounds bounds.max-rounds", "named max-rounds", "default 64"))
out.append(block("bounds.max-depth", "bounds bounds.max-depth", "named max-depth", "default 16"))
out.append("stop: type stop\n")
out.append(block("stop.fixed-point", "stop stop.fixed-point", "when no-new-fact"))
out.append(block("stop.bound", "stop stop.bound", "when bound-reached"))

out.append("belnap: type belnap\n")
out.append(block("support.for", "support support.for", "derives goal"))
out.append(block("support.against", "support support.against", "derives (not goal)"))
out.append(block("belnap.true", "belnap belnap.true", "has support.for",
                 "named evidence-for", "judged verdict-for"))
out.append(block("belnap.false", "belnap belnap.false", "has support.against",
                 "named evidence-against", "judged verdict-against"))
out.append(block("belnap.both", "belnap belnap.both", "has support.for",
                 "has support.against", "named evidence-both", "judged verdict-both"))
out.append(block("belnap.neither", "belnap belnap.neither", "named evidence-none",
                 "judged verdict-none"))
for word in "proven refuted unknown".split():
    out.append(kind(f"verdict.{word}", "verdict"))

out.append("reason: type reason\n")
out.append(block("reason.derived", "reason reason.derived", "explains belnap.true"))
out.append(block("reason.negation-derived", "reason reason.negation-derived",
                 "explains belnap.false"))
out.append(block("reason.both", "reason reason.both", "explains belnap.both"))
out.append(block("reason.not-derivable-within-axioms",
                 "reason reason.not-derivable-within-axioms", "explains belnap.neither",
                 "after stop.fixed-point", "when nothing-cut"))
out.append(block("reason.resource-bound", "reason reason.resource-bound",
                 "explains belnap.neither", "yields verdict.unknown", "after stop.bound",
                 "when conclusion-cut"))

out.append("statement: type statement\n")
out.append("statement.shape: pattern ($premises $conclusions)\n")
out.append(block("statement.instance", "statement statement.instance", "binds variable",
                 "by kernel.match", "keeps fact"))
out.append(block("statement.vacuous", "statement statement.vacuous", "when no-instance",
                 "yields verdict.proven"))
out.append(block("statement.open", "statement statement.open", "when conclusion-cut",
                 "when bound-reached", "yields verdict.unknown"))
out.append(block("statement.stated", "statement statement.stated", "ignores rule"))
out.append(block("statement.marked", "statement statement.marked", "keeps name",
                 "ignores derivation"))

out.append("status: type status\n")
for word in "host-seed links-defined user-overridden".split():
    out.append(kind(f"status.{word}", "status"))

out.append("identity: type identity\n")
out.append(block("identity.structural", "identity identity.structural", "by kernel.bisimulate",
                 "ignores name"))
out.append(block("identity.named", "identity identity.named", "by kernel.bisimulate",
                 "keeps name"))
out.append("hash: type hash\n")
out.append(block("hash.algorithm", "hash hash.algorithm", "default sha256"))
out.append(block("hash.input", "hash hash.input", "by partition", "sorted duplet"))

QUERIES = [
    ("count", ["number"]), ("contains", ["boolean"]), ("equivalent", ["verdict"]),
    ("same-shape", ["boolean"]), ("hash", ["hash"]), ("prove", ["verdict"]),
    ("reason", ["reason"]), ("entails", ["verdict"]), ("entails-reason", ["reason"]),
    ("instances", ["number"]), ("statements", ["number"]), ("unproven", ["number"]),
    ("stated", ["answer", "ignores rule"]), ("value", ["belnap"]),
    ("value-in", ["belnap", "restricts context"]), ("derived", ["number"]),
    ("truncated", ["number"]), ("stop", ["stop"]), ("is-a", ["boolean"]),
    ("conforms", ["boolean"]), ("supertypes", ["names"]), ("render", ["link"]),
    ("lossless", ["boolean"]), ("missing", ["number"]), ("merge-conflicts", ["number"]),
    ("merge-contains", ["boolean"]), ("render-prove", ["verdict"]),
    ("render-value", ["belnap"]), ("foundation", ["foundation"]), ("word", ["name"]),
    ("status", ["status"]), ("self-defined", ["boolean"]), ("reads", ["number"]),
    ("reads-as", ["boolean"]), ("redefinitions", ["number"]),
]
out.append("query: type query\n")
for name, (returns, *more) in QUERIES:
    out.append(block(f"query.{name}", f"query query.{name}", f"returns {returns}", *more))

out.append("case: type case\n")
for word in "include given bounds foundation expect".split():
    out.append(kind(f"case.{word}", "case"))

path = sys.argv[1] if len(sys.argv) > 1 else "networks/semantics/operational.lino"
with open(path, "w", encoding="utf-8") as handle:
    handle.write("".join(out))
