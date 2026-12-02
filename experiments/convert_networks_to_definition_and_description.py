"""Rewrite `networks/` from `and` blocks to definition + description.

Before, everything said about a name was a member of one `and` block, and a
triple was written as a link named by its subject:

    owl.DataRange:
      and
        rdfs.Class owl.DataRange
        rdfs.subClassOf rdfs.Datatype
    rdfs9:
      and
        rule rdfs9
        (and ($c: rdfs.subClassOf $d) ($s: rdf.type $c)) ($s: rdf.type $d)

That says four different things with one construct: what a name *is*, what
is additionally true of it, what kind of thing a rule is and what the rule
contains. After, a name has one definition, the link it does not exist
without, and what is merely true of it is indented under it:

    owl.DataRange: rdfs.Class owl.DataRange
      rdfs.subClassOf rdfs.Datatype
    rdfs9: rule (and ($c (rdfs.subClassOf $d)) ($s (rdf.type $c))) ($s (rdf.type $d))

In a rule, a triple pattern `($s: $p $o)` would only match the definition
of `$s`; a triple is a description, so the pattern becomes `($s ($p $o))`.
Patterns that really are about definitions are kept: typing
`($x: $t $x)`, a union `($x: or …)` and the constructors of a set.

The script handles the regular shapes and prints the blocks it leaves for a
person. It was run once over `networks/theories`, `networks/rules`,
`networks/alignments`, `networks/theorems`, `networks/foundations` and
`networks/kernel`. `networks/semantics/operational.lino` is written by
`experiments/write_operational_semantics.py`.

With `--suite` the files are conformance suites: the `given` blocks are
networks and are rewritten the same way, a fact `alice: knows bob` becomes
the description `knows bob` under `alice`, and a triple inside an `expect`
query becomes a description as well. The result was reviewed by hand, case
by case; the script does not know which link of a suite is a definition on
purpose.

Usage: python3 -I experiments/convert_networks_to_definition_and_description.py [--suite] FILE…
"""

import re
import sys

TOKEN = re.compile(r"""\s*(\(|\)|'(?:[^']|'')*'|"(?:[^"]|"")*"|[^\s()]+)""")
WIDTH = 100
# The kinds whose definition holds content: `name: kind content`.
CONTENT = ("rule", "theorem", "pattern")
# A link with one of these as its source is a definition of its name: the
# set is that construction, it is not merely described by it.
CONSTRUCTORS = {
    "or",
    "afa.stream",
    "zfc.pair",
    "zfc.singleton",
    "zfc.union",
    "zfc.binary-union",
    "zfc.intersection",
    "zfc.separation",
    "zfc.powerset",
    "zfc.ordered-pair",
}
# A word that relates two things, so `($p: word $p)` is a triple about `$p`
# and not a typing of it.
RELATION = re.compile(r"^(rdf|rdfs|owl)\.[a-z]")


def parse(text):
    """A line as nodes: a word, a list, or `("id", name, values)`."""
    tokens = TOKEN.findall(text.rstrip())
    at = 0

    def sequence(closes):
        nonlocal at
        items = []
        while at < len(tokens):
            token = tokens[at]
            at += 1
            if token == ")":
                if not closes:
                    raise ValueError(f"unbalanced: {text}")
                break
            items.append(sequence(True) if token == "(" else token)
        head = items[0] if items else ""
        if isinstance(head, str) and head.endswith(":") and len(head) > 1 and head[0] not in "'\"":
            return ("id", head[:-1], items[1:])
        return items

    return sequence(False)


def show(node):
    if isinstance(node, str):
        return node
    if isinstance(node, tuple):
        return f"({node[1]}: {' '.join(show(v) for v in node[2])})"
    return f"({' '.join(show(v) for v in node)})"


def line_of(node):
    """A node as a line of its own, without its outer parentheses."""
    text = show(node)
    return text[1:-1] if text.startswith("(") else text


def is_variable(node):
    return isinstance(node, str) and node.startswith("$")


def describe(node, keep_all):
    """Turn the triple patterns of `node` into description patterns."""
    if isinstance(node, str):
        return node
    if isinstance(node, list):
        return [describe(v, keep_all) for v in node]
    _, name, values = node
    values = [describe(v, keep_all) for v in values]
    source, rest = values[0], values[1:]
    target = rest[0] if len(rest) == 1 else rest
    typing = show(target) == name and not (
        isinstance(source, str) and RELATION.match(source)
    )
    constructed = isinstance(source, str) and source in CONSTRUCTORS
    if keep_all or typing or constructed:
        return ("id", name, values)
    return [name, [source, target]]


def content_lines(name, kind, body, keep_all):
    nodes = describe(parse(body), keep_all)
    one = f"{name}: {kind} {' '.join(show(n) for n in nodes)}"
    if len(one) <= WIDTH or kind == "pattern":
        return [one]
    out = [f"{name}:", f"  {kind}"]
    for node in nodes:
        if isinstance(node, list) and node and node[0] == "and":
            out.append("  and")
            out += ["    " + line_of(member) for member in node[1:]]
        else:
            out.append("  " + line_of(node))
    return out


def convert(text, keep_all, report):
    lines = text.split("\n")
    out = []
    i = 0
    while i < len(lines):
        line = lines[i]
        is_block = (
            line.endswith(":")
            and not line.startswith(" ")
            and i + 1 < len(lines)
            and lines[i + 1] == "  and"
        )
        if not is_block:
            out.append(line)
            i += 1
            continue
        name = line[:-1]
        i += 2
        members = []
        while i < len(lines) and lines[i].startswith("    "):
            members.append(lines[i][4:])
            i += 1
        typings = [m for m in members if m.split() == [m.split()[0], name]]
        kinds = [m.split()[0] for m in typings]
        content = next((k for k in CONTENT if k in kinds), None)
        if content:
            rest = [m for m in members if m != f"{content} {name}"]
            body = next(m for m in rest if m not in typings)
            out += content_lines(name, content, body, keep_all)
            out += ["  " + m for m in rest if m != body]
        elif typings and members[0] == typings[0]:
            out.append(f"{name}: {members[0]}")
            out += ["  " + m for m in members[1:]]
        else:
            report(f"left as it is: {name}")
            out += [line, "  and"] + ["    " + m for m in members]
    return "\n".join(out)


def given(block, keep_all):
    """A `given` network: definitions stay, every other fact describes."""
    text = convert("\n".join(block), keep_all, lambda message: None)
    out = []  # (subject or None, lines)
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        nested = []
        while i < len(lines) and lines[i].startswith(" "):
            nested.append(lines[i])
            i += 1
        if nested and nested[0] == "  and":
            # A block with no typing member: every member describes.
            name = line[:-1]
            members = [m[4:] for m in nested[1:]]
            entry = (name, [name] + ["  " + line_of_text(m, keep_all) for m in members])
        elif line.startswith("("):
            entry = (None, [" ".join(show(n) for n in describe(parse(line), keep_all))])
        else:
            node = parse(line)
            if isinstance(node, tuple) and node[2]:
                kind = node[2][0]
                if kind in CONTENT and len(node[2]) > 1:
                    entry = (node[1], [line] + nested)
                else:
                    after = describe(node, keep_all)
                    if isinstance(after, tuple):
                        entry = (node[1], [line_of(after)] + nested)
                    else:
                        entry = (node[1], [node[1], "  " + line_of(after[1])] + nested)
            else:
                entry = (None, [line] + nested)
        last = out[-1] if out else None
        if last and entry[0] and last[0] == entry[0] and entry[1][0] == entry[0]:
            last[1].extend(entry[1][1:])
        else:
            out.append(entry)
    return [line for _, lines in out for line in lines]


def line_of_text(text, keep_all):
    return " ".join(show(n) for n in describe(parse(text), keep_all))


def convert_suite(text, keep_all):
    lines = text.split("\n")
    out = []
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        if line.startswith("  expect "):
            nodes = parse(line)
            query = describe(nodes[1], keep_all)
            out.append("  expect " + " ".join(show(n) for n in [query] + nodes[2:]))
            continue
        out.append(line)
        if line.startswith("  given "):
            block = []
            while i < len(lines) and lines[i].startswith("    "):
                block.append(lines[i][4:])
                i += 1
            out += ["    " + l for l in given(block, keep_all)]
    return "\n".join(out)


def main(paths):
    suite = paths[:1] == ["--suite"]
    for path in paths[1:] if suite else paths:
        with open(path, encoding="utf-8") as file:
            before = file.read()
        # The rules about `or` are about definitions throughout.
        keep_all = path.endswith("alternatives.lino")
        if suite:
            after = convert_suite(before, False)
        else:
            after = convert(before, keep_all, lambda message: print(f"{path}: {message}"))
        if after != before:
            with open(path, "w", encoding="utf-8") as file:
                file.write(after)
            print(f"converted {path}")


if __name__ == "__main__":
    main(sys.argv[1:])
