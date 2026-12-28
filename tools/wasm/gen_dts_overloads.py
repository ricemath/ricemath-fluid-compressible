"""Adds the measured overloads to the `Functions` interface of wasm/js/compressible.d.ts.

Each numbered function keeps its plain signature first; a second line with the same name takes
numbers or `{ value, stdDev }` records and returns a `Measured` result. The script is idempotent:
it removes the measured lines first, then writes them again. Run it from the repository root,
or pass the path of the declaration file as the only argument.
Standard library only.
"""
import re
import sys
from pathlib import Path

PATH = sys.argv[1] if len(sys.argv) > 1 else "wasm/js/compressible.d.ts"
PLAIN = re.compile(r"^  ([a-z][A-Za-z0-9]*)\((.*)\): number;$")
MEASURED = re.compile(r"^  ([a-z][A-Za-z0-9]*)\((.*)\): Measured;$")
HEADER = (
    "/** A measured input: a value and its standard deviation "
    "(independent of the other inputs). */\n"
    "export interface MeasuredInput { value: number; stdDev: number }\n"
    "/** A note on an input: `near_limit` means that its two-deviation interval "
    "leaves the valid range. */\n"
    """export interface MeasuredWarning { kind: "near_limit"; input: string }
/** Result of a call with at least one measured input; `gradient` is in argument order. */
export interface Measured {
  value: number;
  stdDev: number;
  gradient: number[];
  warnings: MeasuredWarning[];
  unavailable: Record<string, string>;
}
"""
)


def main() -> None:
    """Insert plain-first measured overloads into the declaration file."""
    text = Path(PATH).read_text(encoding="utf-8")
    start = text.index("/** A measured input:") if "/** A measured input:" in text else -1
    if start >= 0:
        end = text.index("export type Regime")
        text = text[:start] + text[end:]
    text = text.replace("export type Regime", HEADER + "export type Regime", 1)
    out = []
    inside = False
    for line in text.split("\n"):
        if line.startswith("export interface Functions"):
            inside = True
        elif line == "}":
            inside = False
        if inside and MEASURED.match(line):
            continue
        out.append(line)
        match = PLAIN.match(line) if inside else None
        if match and match.group(1) != "call":
            args = re.sub(r"(\w+): number", r"\1: number | MeasuredInput", match.group(2))
            out.append(f"  {match.group(1)}({args}): Measured;")
    Path(PATH).write_text("\n".join(out), encoding="utf-8")


main()
