"""Stop the gate on a rounded decimal literal in the Rust files of tools/exact_scope.txt.

Rule: an exact number (integer, fraction of two integers, number a standard defines, math
constant) is never written as rounded decimal text. Write a fraction (`1.0 / 3.0`).
A decimal literal passes when its value is an integer or has a power of two as denominator, or:
  `// cited: <source>`            on its line (measured, fitted or chosen number, as printed)
  `// cited-begin: <source>` ... `// cited-end`           block of such numbers
  `// exact-ok: <reason>`          on its line (tolerance or limit of an algorithm only)
  `// exact-ok-begin: <reason>` ... `// exact-ok-end`     table of constants with its formula
A mark needs text after the colon. The check reads code up to a line `#[cfg(test)]`; it skips
comments, strings, raw strings and character literals.
Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = ROOT / "tools" / "exact_scope.txt"
RAW = re.compile(r'r(#*)"')
TOKEN = re.compile(
    r"0[xob]\w*|[A-Za-z_]\w*"
    r"|(?P<int>\d[\d_]*)(?P<frac>\.(?![.A-Za-z_])[\d_]*)?"
    r"(?P<exp>[eE][+-]?_*\d[\d_]*)?(?P<suf>_?[A-Za-z]\w*)?",
)
MARKS = ("cited:", "exact-ok:", "cited-begin:", "exact-ok-begin:")
ENDS = ("cited-end", "exact-ok-end")


def _blank(out: list[str], start: int, end: int) -> None:
    """Replace a range of characters by spaces, keep the new lines."""
    for k in range(start, end):
        if out[k] != "\n":
            out[k] = " "


def _line_comment(text: str, i: int, out: list[str], notes: dict[int, str]) -> int:
    """Handle `//`: record the comment text for its line."""
    end = text.find("\n", i)
    end = len(text) if end < 0 else end
    notes[text.count("\n", 0, i) + 1] = text[i + 2 : end]
    _blank(out, i, end)
    return end


def _block_comment(text: str, i: int, out: list[str]) -> int:
    """Handle a nested block comment."""
    depth, j = 0, i
    while j < len(text):
        pair = text[j : j + 2]
        if pair == "/*":
            depth, j = depth + 1, j + 2
        elif pair == "*/":
            depth, j = depth - 1, j + 2
            if depth == 0:
                break
        else:
            j += 1
    _blank(out, i, j)
    return j


def _string(text: str, i: int, out: list[str]) -> int:
    """Handle a string with escapes."""
    j = i + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    j = min(j + 1, len(text))
    _blank(out, i, j)
    return j


def _raw_string(text: str, i: int, out: list[str], hashes: str) -> int:
    """Handle a raw string that starts at `r`."""
    start = i + 2 + len(hashes)
    end = text.find('"' + hashes, start)
    j = len(text) if end < 0 else end + 1 + len(hashes)
    _blank(out, i, j)
    return j


def _char_or_lifetime(text: str, i: int, out: list[str]) -> int:
    """Handle `'`: a character literal is blanked, a lifetime is kept."""
    if text[i + 1 : i + 2] == "\\":
        end = text.find("'", i + 3)
        j = len(text) if end < 0 else end + 1
    elif text[i + 2 : i + 3] == "'":
        j = i + 3
    else:
        return i + 1
    _blank(out, i, j)
    return j


def _step(text: str, i: int, out: list[str], notes: dict[int, str]) -> int:
    """Scan one place of the text; return the next place."""
    ch, pair = text[i], text[i : i + 2]
    prev = text[i - 1] if i else " "
    raw = RAW.match(text, i) if ch == "r" and not (prev.isalnum() or prev == "_") else None
    if pair == "//":
        return _line_comment(text, i, out, notes)
    if pair == "/*":
        return _block_comment(text, i, out)
    if raw:
        return _raw_string(text, i, out, raw.group(1))
    return {'"': _string, "'": _char_or_lifetime}.get(ch, _skip)(text, i, out)


def _skip(_text: str, i: int, _out: list[str]) -> int:
    """Keep one character of code."""
    return i + 1


def scan(text: str) -> tuple[list[str], dict[int, str]]:
    """Return the code lines with comments and strings blanked, and the `//` comment by line."""
    out, notes, i = list(text), {}, 0
    while i < len(text):
        i = _step(text, i, out, notes)
    return "".join(out).split("\n"), notes


def is_exact(match: re.Match[str]) -> bool:
    """Tell if the decimal literal has an integer value or a power of two as denominator."""
    digits = match["int"].replace("_", "")
    frac = (match["frac"] or ".").replace("_", "")[1:]
    exp = int((match["exp"] or "e0")[1:].replace("_", ""))
    value = Fraction(int(digits + frac)) / 10 ** len(frac) * Fraction(10) ** exp
    return value.denominator & (value.denominator - 1) == 0


def decimal_literals(line: str) -> list[tuple[str, bool]]:
    """Return each decimal literal of a code line with its exactness."""
    found = []
    for m in TOKEN.finditer(line):
        if not m["int"]:
            continue
        start = m.start()
        if line[start - 1 : start] == "." and line[start - 2 : start] != "..":
            continue
        suffix = (m["suf"] or "").lstrip("_")
        if m["frac"] or m["exp"] or suffix in ("f32", "f64"):
            found.append((m.group(0), is_exact(m)))
    return found


def _mark(note: str) -> tuple[str, str] | None:
    """Return (kind, text) of a mark at the start of a comment, else None."""
    body = note.strip()
    for name in MARKS + ENDS:
        if body.startswith(name):
            return name, body[len(name) :].strip()
    return None


class _Marks:
    """Track the open `cited-begin` and `exact-ok-begin` blocks."""

    def __init__(self) -> None:
        """Start with no open block."""
        self.cited = False
        self.table = False

    def update(self, kind: str) -> None:
        """Apply a begin or end mark."""
        if kind == "cited-begin:":
            self.cited = True
        elif kind == "exact-ok-begin:":
            self.table = True
        elif kind == "cited-end":
            self.cited = False
        elif kind == "exact-ok-end":
            self.table = False

    def open(self) -> bool:
        """Tell if a block is open."""
        return self.cited or self.table


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the code of one file."""
    lines, notes = scan(text)
    errors: list[str] = []
    marks = _Marks()
    for n, line in enumerate(lines, 1):
        if line.strip() == "#[cfg(test)]":
            break
        mark = _mark(notes[n]) if n in notes else None
        if mark and mark[0] in MARKS and not mark[1]:
            errors.append(f"{name}:{n}: mark {mark[0]} has no text")
        if mark:
            marks.update(mark[0])
        covered = marks.open() or (mark is not None and mark[0] in ("cited:", "exact-ok:"))
        errors += [
            f"{name}:{n}: literal {lit} is not exact; use a fraction or mark"
            for lit, exact in decimal_literals(line)
            if not exact and not covered
        ]
        if mark and mark[0] in ENDS:
            marks.update(mark[0])
    return errors


PASSES = [
    "x = 1.0 / 3.0;",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    'let s = "0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ let t = r#"0.3"#; let c = \'x\';',
    "3f64 + 2_f32 + 1_000.5",
    "ok\n#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
]
FAILS = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n0.1",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [f"must pass: {t!r}" for t in PASSES if check_text("t.rs", t)]
    bad += [f"must fail: {t!r}" for t in FAILS if not check_text("t.rs", t)]
    first = check_text("t.rs", "a\n\n0.3333333333333333")
    want = "t.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if first != [want]:
        bad.append(f"message: {first!r}")
    for line in bad:
        print(line)
    if not bad:
        print("check_exact_numbers self-test: ok")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Check each file of the scope; return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    errors: list[str] = []
    for rel in (ln.strip() for ln in SCOPE.read_text(encoding="utf-8").splitlines()):
        if not rel:
            continue
        path = ROOT / rel
        if not path.is_file():
            print(f"{rel}: not a file")
            return 1
        errors += check_text(rel, path.read_text(encoding="utf-8"))
    for line in errors:
        print(line)
    if not errors:
        print("check_exact_numbers: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
