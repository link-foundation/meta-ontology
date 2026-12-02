"""Rewrite the dictionary in `data/` from `and` blocks to definition + description.

Before, every statement about a name was a member of one `and` block:

    thing:
      and
        concept thing
        label Thing
        mapping schema.Thing

That mixes the link a name cannot exist without (`thing: concept thing`)
with what merely describes it. After:

    thing: concept thing
      label Thing
      mapping schema.Thing

A block whose first member is not the defining one (`owner …` in the
catalog, for a concept defined in another file) becomes a description of
the bare name. An allowed word with two reasons keeps one definition with
both reasons in it.

Usage: python3 -I experiments/convert_dictionary_to_definition_and_description.py data
"""

import pathlib
import sys

DEFINING = ("concept", "lexicon")


def convert(text):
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
            # `link: related concept` in the catalog is a relationship of a
            # concept defined elsewhere, so it is a description too.
            name, _, said = line.partition(": ")
            if said.split()[:1] == ["related"]:
                out += [name, "  " + said]
            else:
                out.append(line)
            i += 1
            continue
        name = line[:-1]
        i += 2
        members = []
        while i < len(lines) and lines[i].startswith("    "):
            members.append(lines[i][4:])
            i += 1
        first = members[0].split()
        if first[0] in DEFINING and first[1:] == [name]:
            out.append(f"{name}: {members[0]}")
            out += ["  " + member for member in members[1:]]
        elif first[0] == "allowlist":
            out.append(f"{name}: {one_reason(members)}")
        else:
            out.append(name)
            out += ["  " + member for member in members]
    return "\n".join(out)


def one_reason(members):
    """`allowlist a b` and `allowlist a c` are one `allowlist a b c`."""
    words = []
    for member in members:
        reason = member.split()[1:]
        if words[: len(reason)] == reason:
            continue
        common = 0
        while common < min(len(words), len(reason)) and words[common] == reason[common]:
            common += 1
        words += reason[common:]
    return "allowlist " + " ".join(words)


def main(root):
    for path in sorted(pathlib.Path(root).rglob("*.lino")):
        before = path.read_text(encoding="utf-8")
        after = convert(before)
        if after != before:
            path.write_text(after, encoding="utf-8")
            print(f"converted {path}")


if __name__ == "__main__":
    main(sys.argv[1])
