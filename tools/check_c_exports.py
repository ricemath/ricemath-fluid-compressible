#!/usr/bin/env python3
"""Check that the C header(s) and the exported C functions of a static library list the same names.

Usage: python3 -I tools/check_c_exports.py <static-library> <header> [<header> ...]

Exports: `nm -g --defined-only <library>`, each symbol of type T whose name starts with rm_
(on macOS one leading underscore is removed first).
Declarations: the headers with comments, preprocessor lines and typedef statements removed; a name
that starts with rm_ and is directly followed by `(` at file level (outside braces and parentheses)
and is not a definition with a body or a static function.

Prints each name in one list only and exits 1. Also exits 1 when a list is empty or nm is missing.
Standard library only.
"""

import re
import shutil
import subprocess
import sys

NAME_CALL = re.compile(r"\b(rm_\w+)\s*\(")


def exported_names(library, platform=None):
    """Return the set of rm_ function names defined in the static library (type T)."""
    if shutil.which("nm") is None:
        raise RuntimeError("nm is not installed")
    result = subprocess.run(
        ["nm", "-g", "--defined-only", library],
        capture_output=True, text=True, check=False,
    )
    if result.returncode != 0:
        raise RuntimeError("nm failed on %s: %s" % (library, result.stderr.strip()))
    if platform is None:
        platform = sys.platform
    names = set()
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith("rm_"):
            names.add(name)
    return names


def strip_comments_and_preprocessor(text):
    """Remove comments, line continuations, and preprocessor lines from C header text."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    text = re.sub(r"//[^\n]*", " ", text)
    text = re.sub(r"\\\n", " ", text)
    kept = []
    for line in text.split("\n"):
        if line.lstrip().startswith("#"):
            kept.append("")
        else:
            kept.append(line)
    text = "\n".join(kept)
    # The C++ linkage block `extern "C" {` is not a declaration scope: remove it and its closing brace.
    text, opened = re.subn(r'extern\s+"C"\s*\{', " ", text)
    if opened:
        closing = text.rfind("}")
        if closing >= 0:
            text = text[:closing] + " " + text[closing + 1:]
    return text


def _statement_start(text, pos):
    """Index where the statement that contains pos starts (after the last ; { or })."""
    start = 0
    for ch in ";{}":
        index = text.rfind(ch, 0, pos)
        if index + 1 > start:
            start = index + 1
    return start


def declared_names(text):
    """Return the set of rm_ names declared at file level in header text."""
    clean = strip_comments_and_preprocessor(text)
    names = set()
    for match in NAME_CALL.finditer(clean):
        pos = match.start()
        prefix = clean[:pos]
        if prefix.count("(") != prefix.count(")"):
            continue
        if prefix.count("{") != prefix.count("}"):
            continue
        start = _statement_start(clean, pos)
        statement_head = clean[start:pos]
        tokens = re.findall(r"\w+", statement_head)
        if "typedef" in tokens or "static" in tokens:
            continue
        # Find the matching close parenthesis, then reject a definition with a body.
        depth = 0
        end = None
        for index in range(match.end() - 1, len(clean)):
            if clean[index] == "(":
                depth += 1
            elif clean[index] == ")":
                depth -= 1
                if depth == 0:
                    end = index
                    break
        if end is None:
            continue
        rest = clean[end + 1:].lstrip()
        if rest.startswith("{"):
            continue
        names.add(match.group(1))
    return names


def header_names(paths):
    names = set()
    for path in paths:
        with open(path, encoding="utf-8") as handle:
            names |= declared_names(handle.read())
    return names


def main(argv):
    if len(argv) < 3:
        print("usage: check_c_exports.py <static-library> <header> [<header> ...]", file=sys.stderr)
        return 2
    library, headers = argv[1], argv[2:]
    try:
        exported = exported_names(library)
    except (RuntimeError, OSError) as error:
        print("check_c_exports: %s" % error, file=sys.stderr)
        return 1
    declared = header_names(headers)
    if not exported:
        print("check_c_exports: no rm_ function is exported by %s" % library, file=sys.stderr)
        return 1
    if not declared:
        print("check_c_exports: no rm_ declaration is found in the headers", file=sys.stderr)
        return 1
    problems = 0
    for name in sorted(exported - declared):
        print("%s: exported, not in the header" % name)
        problems += 1
    for name in sorted(declared - exported):
        print("%s: in the header, not exported" % name)
        problems += 1
    if problems:
        return 1
    print("header equals exports: %d functions" % len(exported))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
