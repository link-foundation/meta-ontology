#!/usr/bin/env python3
"""Rewrite the concept dictionary from records into statements.

The dictionary under `data/` was first written as parenthesised records:

    (thing
      (label Thing)
      (mapping schema_Thing))
    (mapping thing ~ owl_Thing)
    (exponent i ru ya)

The kernel networks state every name once and list its statements under
`and`, without parentheses. This script writes the same dictionary that way:

    thing:
      and
        concept thing
        label Thing
        mapping schema.Thing
    ru.i: я i

Usage:  dictionary_to_statements.py DATA_DIR

Every `*.lino` file under DATA_DIR that is still in the record form is
rewritten in place; a file that is already in the statement form is left
alone. The loader reads both forms, so the result can be checked with
`cargo run --example dictionary_dump` before and after.
"""

import re
import sys
from pathlib import Path

FIELDS = {
    "id", "label", "origin", "category", "allolex", "alias", "definition",
    "mapping", "owner", "classification", "tag", "lifecycle",
}
# The names the importers give the same namespaces (`src/import/names.rs`).
PREFIXES = {"wikidata": "wd"}
PLAIN = re.compile(r"^[^\s()'\":#$][^\s()'\":]*$")


def tokens(text):
    return re.findall(r"[()]|[^\s()]+", text)


def parse(text):
    """Parse a sequence of parenthesised groups into nested lists."""
    stack, top = [], []
    current = top
    for token in tokens(text):
        if token == "(":
            stack.append(current)
            current = []
        elif token == ")":
            done, current = current, stack.pop()
            current.append(done)
        else:
            current.append(token)
    if stack:
        raise ValueError("unbalanced parentheses")
    return top


def words(node):
    if isinstance(node, str):
        return [node]
    return [word for child in node for word in words(child)]


def name(word):
    """A reference, quoted when the notation would not read it as one."""
    if PLAIN.match(word):
        return word
    quote = '"' if "'" in word else "'"
    return f"{quote}{word}{quote}"


def external(word):
    """`schema_Thing` -> `schema.Thing`, `wikidata_Q5` -> `wd.Q5`."""
    prefix, _, local = word.partition("_")
    return f"{PREFIXES.get(prefix, prefix)}.{local}" if local else word


def field(node):
    key, rest = node[0], [w for child in node[1:] for w in words(child)]
    if key == "mapping":
        rest = [external(rest[0])]
    if key == "label" and not all(PLAIN.match(w) for w in rest):
        rest = [" ".join(rest)]
    return " ".join([key] + [name(w) for w in rest])


class Document:
    """Statements grouped by the name they are about, in first-seen order."""

    def __init__(self):
        self.members = {}

    def add(self, subject, member):
        listed = self.members.setdefault(subject, [])
        if member not in listed:
            listed.append(member)

    def text(self):
        out = []
        for subject, members in self.members.items():
            if len(members) == 1:
                out.append(f"{name(subject)}: {members[0]}")
            else:
                out.append(f"{name(subject)}:")
                out.append("  and")
                out.extend(f"    {member}" for member in members)
        return "\n".join(out) + "\n"


def convert(text):
    document = Document()
    language = None
    for record in parse(text):
        head = record[0]
        plain = len(record) > 1 and isinstance(record[1], str)
        if head == "language" and plain:
            language = record[1]
            document.add(language, f"lexicon {language}")
        elif head == "language_label" and language:
            document.add(language, "label " + " ".join(record[1:]))
        elif head == "coverage" and language:
            document.add(language, f"coverage {record[1]}")
        elif head == "exponent" and plain:
            concept, base = record[1], record[2]
            form = []
            for part in record[3:]:
                if isinstance(part, str):
                    form.append(part)
                elif part[0] == "coverage":
                    document.add(base, f"coverage {part[1]}")
                else:
                    form.append(" ".join(words(part)))
            document.add(f"{base}.{concept}", f"{name(' '.join(form))} {concept}")
        elif head == "allowlist" and plain:
            reason = [w for part in record[2:] for w in words(part)[1:]]
            document.add(record[1], " ".join(["allowlist"] + [name(w) for w in reason]))
        elif head == "mapping" and plain:
            _, local, kind, other = record
            tail = "" if kind == "~" else f" {name(kind)}"
            document.add(local, f"mapping {external(other)}{tail}")
        elif head == "relation" and plain:
            _, source, kind, target = record
            if kind in FIELDS:
                raise ValueError(f"relation kind {kind} is a field word")
            document.add(source, f"{kind} {target}")
        elif head == "governance" and plain:
            for part in record[2:]:
                document.add(record[1], field(part))
        elif head == "dataset" and not plain:
            for part in record[1:]:
                document.add("dataset", field(part))
        else:
            document.add(head, f"concept {head}")
            for part in record[1:]:
                if part[0] == "provenance":
                    for inner in part[1:]:
                        document.add(head, field(inner))
                else:
                    document.add(head, field(part))
    return document.text()


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    for path in sorted(Path(sys.argv[1]).rglob("*.lino")):
        text = path.read_text(encoding="utf-8")
        if not text.lstrip().startswith("("):
            print(f"{path}: already statements")
            continue
        path.write_text(convert(text), encoding="utf-8")
        print(f"{path}: rewritten")


if __name__ == "__main__":
    main()
