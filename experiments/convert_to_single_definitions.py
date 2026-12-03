#!/usr/bin/env python3
"""One-off converter used for PR 12: rewrite `.lino` networks so that no name
is defined twice on following lines.

Before, a name with several statements repeated its `name:` on every line:

    label: type label
    label: pattern label

After, every name is stated once and its statements are the members of an
`and` block:

    label:
      and
        type label
        pattern label

The kernel reads both spellings as the same duplets, so the converter does
not rewrite text itself: it asks the kernel to read each file and to write
it back (`normalize`), then checks that the named hash did not change.
Conformance suites also move from `case: name` / `given: ctx` / `expect: q r`
to the colon-free `case name` / `given ctx` / `expect q r`, because those
lines are not definitions of names called `case`, `given` and `expect`.

Usage:
    python3 experiments/convert_to_single_definitions.py BINARY PATH...

`BINARY` is a `meta-ontology` executable; every `PATH` is a `.lino` file
that is rewritten in place. Files whose first line starts with `case` are
treated as conformance suites. Running it on an already converted file
leaves the file unchanged.
"""

import json
import subprocess
import sys


def api(binary, request):
    out = subprocess.run(
        [binary, "kernel", "api"],
        input=json.dumps(request) + "\n",
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    response = json.loads(out)
    if not response.get("ok"):
        raise SystemExit(f"kernel error: {response.get('error')}")
    return response


def normalise(binary, text):
    """The single-definition spelling of `text`, and its named hash."""
    if not text.strip():
        return "", None
    lino = api(binary, {"command": "normalize", "network": text})["lino"]
    before = api(binary, {"command": "hash", "mode": "named", "network": text})["hash"]
    after = api(binary, {"command": "hash", "mode": "named", "network": lino})["hash"]
    if before != after:
        raise SystemExit(f"hash changed: {before} -> {after}\n{text}")
    lint = api(binary, {"command": "lint", "network": lino})
    if not lint["clean"]:
        raise SystemExit(f"still redefines a name: {lint['redefinitions']}\n{lino}")
    return lino, after


def convert_suite(binary, text):
    out = []
    block = []

    def flush():
        if block:
            lino, _ = normalise(binary, "".join(block))
            out.extend("    " + line + "\n" for line in lino.splitlines())
            block.clear()

    for line in text.splitlines(keepends=True):
        stripped = line.strip()
        indent = len(line) - len(line.lstrip(" "))
        if indent >= 4 and stripped:
            block.append(line[4:])
            continue
        flush()
        head, sep, rest = stripped.partition(" ")
        if head in ("case:", "include:", "given:", "bounds:", "expect:", "foundation:"):
            out.append(" " * indent + head[:-1] + sep + rest + "\n")
        else:
            out.append(line)
    flush()
    return "".join(out)


def main():
    binary, paths = sys.argv[1], sys.argv[2:]
    for path in paths:
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
        if text.startswith("case"):
            new = convert_suite(binary, text)
            digest = "suite"
        else:
            new, digest = normalise(binary, text)
        if new != text:
            with open(path, "w", encoding="utf-8") as handle:
                handle.write(new)
        print(f"{'converted' if new != text else 'unchanged'} {path} {digest}")


if __name__ == "__main__":
    main()
