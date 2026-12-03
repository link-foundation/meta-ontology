#!/usr/bin/env python3
"""Rewrite expected link texts in Rust tests from the definition form of a
triple, `s: p o`, to the description form, `(s (p o))`.

A triple read from a published ontology describes its subject; it does not
define it (review of pull request #12). The importers were changed to say
so, and this script made the same change in the texts their tests expect.
It only touches string literals after the first `#[cfg(test)]` of a file
(or the whole file with `--all`), and leaves `namespace` declarations and
rules, which are definitions, as they are.

Usage: convert_expected_triples.py [--all] FILE...
"""
import re
import sys

KEEP = ("namespace", "rule", "lexicon", "foundation", "theorem", "pattern")


def first_term(text):
    """Split `text` into its first term and the rest."""
    text = text.lstrip()
    if not text:
        return None
    if text[0] == "(":
        depth, quote, i = 0, None, 0
        while i < len(text):
            c = text[i]
            if quote:
                if c == quote:
                    quote = None
            elif c in "'\"":
                quote = c
            elif c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
                if depth == 0:
                    return text[: i + 1], text[i + 1 :]
            i += 1
        return None
    if text[0] in "'\"":
        end = text.find(text[0], 1)
        if end < 0:
            return None
        return text[: end + 1], text[end + 1 :]
    m = re.match(r"[^\s()]+", text)
    if not m:
        return None
    return m.group(0), text[m.end() :]


def convert(body):
    """`[ctx | ]s: p o` -> `[ctx | ](s (p o))`, or None."""
    prefix = ""
    m = re.match(r"^(.*? \| )(.*)$", body)
    if m and ": " not in m.group(1):
        prefix, body = m.group(1), m.group(2)
    if body.startswith("("):
        return None
    head = first_term(body)
    if head is None:
        return None
    subject, rest = head
    if not subject.endswith(":") and not rest.startswith(": "):
        return None
    if subject.endswith(":"):
        subject = subject[:-1]
    else:
        rest = rest[1:]
    p = first_term(rest)
    if p is None:
        return None
    predicate, rest = p
    o = first_term(rest)
    if o is None:
        return None
    obj, tail = o
    if tail.strip():
        return None
    if predicate in KEEP:
        return None
    if predicate.startswith("(") and ":" not in predicate.split(" ")[0]:
        predicate = predicate[1:-1]
    return f"{prefix}({subject} ({predicate} {obj}))"


def unescape(s):
    return s.replace('\\"', '"').replace("\\\\", "\\")


def escape(s):
    return s.replace("\\", "\\\\").replace('"', '\\"')


def strings(text):
    """The spans of the ordinary string literals of Rust source `text`.

    Raw strings (`r"…"`, `r#"…"#`), character literals and comments are
    stepped over: the documents the tests read stand in raw strings, and a
    quote inside one is not the start of a literal.
    """
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            i = text.find("\n", i)
            if i < 0:
                return
        elif c == "r" and re.match(r'r#*"', text[i:]) and not (i and (text[i - 1].isalnum() or text[i - 1] == "_")):
            hashes = len(re.match(r"r(#*)", text[i:]).group(1))
            end = text.find('"' + "#" * hashes, i + hashes + 2)
            if end < 0:
                return
            i = end + 1 + hashes
        elif c == "'":
            m = re.match(r"'(\\.|[^\\'])'", text[i:])
            i += m.end() if m else 1
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            yield i, j + 1
            i = j + 1
        else:
            i += 1


def main():
    args = sys.argv[1:]
    whole = "--all" in args
    for path in [a for a in args if a != "--all"]:
        text = open(path, encoding="utf-8").read()
        start = 0 if whole else text.find("#[cfg(test)]")
        if start < 0:
            continue
        out, last, count = [], 0, 0
        for begin, end in strings(text):
            if begin < start:
                continue
            raw = text[begin + 1 : end - 1]
            if "\\n" in raw:
                continue
            new = convert(unescape(raw))
            if new is None:
                continue
            out.append(text[last:begin] + '"' + escape(new) + '"')
            last = end
            count += 1
        out.append(text[last:])
        open(path, "w", encoding="utf-8").write("".join(out))
        print(f"{path}: {count}")


if __name__ == "__main__":
    main()
