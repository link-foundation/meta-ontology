#!/usr/bin/env python3
"""Verify the meaning example against RDFLib and RDFS on a small corpus."""

import argparse
from importlib.metadata import version
from itertools import combinations
import json
from pathlib import Path
import re
import subprocess

from owlrl import DeductiveClosure, RDFS_Semantics
from rdflib import Graph, Namespace, RDF, RDFS
from rdflib.compare import graph_diff


EX = Namespace("urn:issue-19:")
EXPRESSIONS = [
    "The robin is a bird.",
    "The redbreast is an animal. The redbreast is avian.",
    "The robin is an animal.",
    "The sparrow is a bird.",
    "The robin is not a bird.",
    "The robin is not an animal.",
    "The crane is a bird.",
    "The robin can fly.",
]
# Independent grounding for the four positive examples, expressed as RDF data.
POSITIVE_ASSERTIONS = [
    [("robin", "bird")],
    [("robin", "animal"), ("robin", "bird")],
    [("robin", "animal")],
    [("sparrow", "bird")],
]


def memberships(assertions, *, expand):
    graph = Graph()
    for subject, kind in assertions:
        graph.add((EX[subject], RDF.type, EX[kind]))
    if not expand:
        return graph
    graph.add((EX.bird, RDFS.subClassOf, EX.vertebrate))
    graph.add((EX.vertebrate, RDFS.subClassOf, EX.animal))
    DeductiveClosure(RDFS_Semantics).expand(graph)
    projected = Graph()
    for triple in graph.triples((None, RDF.type, None)):
        if triple[0].startswith(EX) and triple[2].startswith(EX):
            projected.add(triple)
    return projected


def names(graph):
    return sorted([str(s)[len(EX):], str(o)[len(EX):]] for s, _, o in graph)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="path to the meaning_comparison example")
    args = parser.parse_args()
    completed = subprocess.run(
        [str(args.binary.resolve()), *EXPRESSIONS],
        capture_output=True,
        check=True,
        text=True,
    )
    run = json.loads(completed.stdout)
    assert run["expressions"] == EXPRESSIONS
    pairs = {(pair["left"], pair["right"]): pair["comparison"] for pair in run["pairs"]}
    assert set(pairs) == set(combinations(range(len(EXPRESSIONS)), 2))
    evidence = []
    asserted = [memberships(items, expand=False) for items in POSITIVE_ASSERTIONS]
    saturated = [memberships(items, expand=True) for items in POSITIVE_ASSERTIONS]
    for left, right in combinations(range(len(POSITIVE_ASSERTIONS)), 2):
        comparison = pairs[left, right]
        raw = [names(part) for part in graph_diff(asserted[left], asserted[right])]
        closed = [names(part) for part in graph_diff(saturated[left], saturated[right])]
        for field, expected in zip(("shared", "left_only", "right_only"), closed, strict=True):
            assert all(claim["polarity"] == "affirmed" for claim in comparison[field])
            assert sorted([c["subject"], c["class"]] for c in comparison[field]) == expected
        shared, left_only, right_only = map(len, closed)
        relations = {
            (False, False): "equivalent",
            (True, False): "left_entails_right",
            (False, True): "right_entails_left",
            (True, True): "incomparable",
        }
        assert comparison["relation"] == relations[bool(left_only), bool(right_only)]
        assert comparison["similarity"] == shared / (shared + left_only + right_only)
        evidence.append(
            {
                "pair": [left, right],
                "rdf_asserted_counts": [len(part) for part in raw],
                "rdf_rdfs_counts": [len(part) for part in closed],
                "meaning_relation": comparison["relation"],
                "meaning_similarity": comparison["similarity"],
            }
        )

    def words(text):
        return set(re.findall(r"\b\w+\b", text.lower()))

    lexical_examples = []
    for right in (1, 4):
        left_words, right_words = words(EXPRESSIONS[0]), words(EXPRESSIONS[right])
        comparison = pairs[0, right]
        lexical_examples.append(
            {
                "pair": [0, right],
                "word_jaccard": len(left_words & right_words) / len(left_words | right_words),
                "meaning_relation": comparison["relation"],
                "meaning_similarity": comparison["similarity"],
                "conflicts": comparison["conflicts"],
            }
        )
    assert lexical_examples[0]["meaning_relation"] == "equivalent"
    assert lexical_examples[1]["conflicts"]
    assert lexical_examples[0]["word_jaccard"] < lexical_examples[1]["word_jaccard"]
    assert len(pairs[0, 5]["conflicts"]) == 3
    assert all(result is None for pair, result in pairs.items() if max(pair) >= 6)
    print(json.dumps({
        "profile": run["profile"],
        "baseline_versions": {package: version(package) for package in ("rdflib", "owlrl")},
        "expressions": EXPRESSIONS,
        "rdf_comparisons_order": ["shared", "left_only", "right_only"],
        "rdf_comparisons": evidence,
        "lexical_comparisons": lexical_examples,
        "negative_inheritance_conflicts": pairs[0, 5]["conflicts"],
        "unresolved": run["meanings"][6:],
    }, indent=2))


if __name__ == "__main__":
    main()
