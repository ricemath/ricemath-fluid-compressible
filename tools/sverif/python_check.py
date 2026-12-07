# Copyright (c) 2026 Kevin J. Rice
"""SVERIF D5.16 to D5.18: check the Python ctypes package without pytest.

Run from the repository root after the release build of the C library and the Rust table:

    cargo build --offline --locked --release -p ricemath-fluid-compressible-capi
    cargo run --offline --locked --quiet -p ricemath-fluid-compressible-wasm \
        --example fixture_results > target/sverif/fixture_results.tsv
    python3 -I tools/sverif/python_check.py

The C library is the one that the package loads (RICEMATH_FLUID_COMPRESSIBLE_LIB, else
target/release). The Rust table is RICEMATH_FLUID_COMPRESSIBLE_RESULTS, else
target/sverif/fixture_results.tsv. Standard library only. Exit 0 when every check passes,
1 when a check fails, 2 when the Rust table is missing.
"""

import ast
import ctypes
import importlib
import inspect
import math
import os
import re
import struct
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from time import monotonic
from typing import Any, NamedTuple

ROOT = Path(__file__).resolve().parents[2]
RESULTS_VARIABLE = "RICEMATH_FLUID_COMPRESSIBLE_RESULTS"
DEFAULT_RESULTS = ROOT / "target" / "sverif" / "fixture_results.tsv"
MAX_REPORTED = 10
THREAD_ROUNDS = 4
BARRIER_EVERY = 256
BRANCH_PARAMETERS = frozenset({"regime", "branch"})
FAILURES: list[str] = []

sys.path.insert(0, str(ROOT / "python"))
PACKAGE: Any = importlib.import_module("ricemath_fluid_compressible")
ERRORS: Any = importlib.import_module("ricemath_fluid_compressible._errors")
NATIVE: Any = importlib.import_module("ricemath_fluid_compressible._native")
# The package functions of __all__, each with its parameter names in order.
PARAMS: dict[str, list[str]] = {
    n: list(inspect.signature(getattr(PACKAGE, n)).parameters)
    for n in PACKAGE.__all__
    if inspect.isfunction(getattr(PACKAGE, n, None))
}
ERROR_CLASSES: dict[int, str] = {
    1: "InvalidInputError",
    2: "NoValueError",
    3: "NoConvergenceError",
    4: "NullPointerError",
    5: "CorePanicError",
}
# The result text of one call and its error details (None for a value).
Outcome = tuple[str, tuple[Any, ...] | None]


def fail(text: str) -> None:
    """Record one failed check."""
    FAILURES.append(text)
    print(f"FAIL: {text}")


class Line(NamedTuple):
    """One `R` line of the Rust results table."""

    kind: str
    function: str
    code: int
    args: list[float]
    status: int
    result: str
    invalid: str


def read_lines(path: Path) -> tuple[list[Line], int]:
    """Return all `R` lines of the table and the count of its `END` line (-1 when missing)."""
    lines: list[Line] = []
    end = -1
    for text in path.read_text(encoding="utf-8").splitlines():
        if text.startswith("R\t"):
            f = text.split("\t")
            args = [
                struct.unpack(">d", bytes.fromhex(h))[0] for h in f[4].split(",") if h
            ]
            lines.append(Line(f[1], f[2], int(f[3]), args, int(f[5]), f[6], f[7]))
        elif text.startswith("END "):
            end = int(text[4:])
    return lines, end


def expected(line: Line) -> str:
    """Return the Rust outcome as text: `0 <bits>` or `<C status> <input name>`."""
    if line.status == 0:
        return f"0 {line.result}"
    status = line.status
    if status == 1:
        status += 256 * (PARAMS[line.function].index(line.invalid) + 1)
    return f"{status} {line.invalid}"


def outcome(line: Line) -> Outcome:
    """Call the package for `line`; return the outcome text and the error details.

    The outcome text has the form of `expected`; the details are a tuple (None for no error).
    The branch code goes at the place of its parameter.
    """
    full = list(line.args)
    for position, param in enumerate(PARAMS[line.function]):
        if param in BRANCH_PARAMETERS:
            full.insert(position, line.code)
    name = line.function + ("_f32" if line.kind == "f32" else "")
    try:
        value = getattr(PACKAGE, name)(*full)
    except PACKAGE.FluidCompressibleError as e:
        fields = (e.status, e.kind, e.name, e.reason, e.position, e.expected, e.found)
        detail = (type(e).__name__, *fields, e.index, e.expected_value, e.found_value)
        return f"{e.status} {e.name or '-'}", detail
    if type(value) is not float:
        return f"type {type(value).__name__}", None
    return f"0 {struct.pack('>d', value).hex()}", None


def check_exports() -> None:
    """D5.16: exports against D1 and the C symbols, and the stub signatures."""
    inventory: list[str] = []
    for path in sorted((ROOT / "src").glob("*.rs")):  # the rule of tools/check_specs.py
        inventory += re.findall(
            r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE
        )
    lib = NATIVE.load()
    exported = list(PARAMS)
    singles = [n for n in exported if n.endswith("_f32")]
    doubles = [n for n in exported if not n.endswith("_f32")]
    print(
        f"D1 inventory: {len(inventory)} pub fn names in src/ ({len(set(inventory))} distinct)"
    )
    print(
        f"exported names: {len(exported)} ({len(doubles)} names, {len(singles)} _f32 companions)"
    )
    for bad, text in (
        (
            (len(exported), len(doubles), len(singles)) != (100, 50, 50),
            "the count of exported names is not 100 (50 + 50)",
        ),
        (
            sorted(doubles) != sorted(set(inventory)),
            f"exports differ from D1: {sorted(set(inventory) ^ set(doubles))}",
        ),
        (
            sorted(singles) != sorted(f"{n}_f32" for n in doubles),
            "a name has no _f32 companion",
        ),
    ):
        if bad:
            fail(text)
    missing = [n for n in exported if not hasattr(lib, f"rm_comp_{n}")]
    print(
        f"C symbols rm_comp_<name> resolved: {len(exported) - len(missing)} of {len(exported)}"
    )
    if missing:
        fail(f"C symbols missing: {missing}")
    stub_path = ROOT / "python" / "ricemath_fluid_compressible" / "__init__.pyi"
    stubs = {}
    for node in ast.parse(stub_path.read_text(encoding="utf-8")).body:
        if isinstance(node, ast.FunctionDef):
            params = [
                (a.arg, ast.unparse(a.annotation))
                for a in node.args.args
                if a.annotation
            ]
            stubs[node.name] = (
                params,
                ast.unparse(node.returns) if node.returns else "",
            )
    differ: list[str] = []
    textual: list[str] = []
    for name in exported:
        runtime = [
            (p.name, "float" if p.annotation is float else "Regime | int")
            for p in inspect.signature(getattr(PACKAGE, name)).parameters.values()
        ]
        stub = stubs.get(name, ([], ""))
        # Regime is an IntEnum, so the stub type `int` accepts the same values as `Regime | int`.
        widened = [(n, "Regime | int" if a == "int" else a) for n, a in stub[0]]
        if stub != (runtime, "float"):
            (textual if (widened, stub[1]) == (runtime, "float") else differ).append(
                name
            )
    print(
        f"stub signatures equal to runtime signatures: {len(exported) - len(differ)} "
        f"({len(textual)} write `int` for `Regime | int`: {', '.join(textual) or 'none'})"
    )
    if differ:
        fail(f"stub and runtime signatures differ: {differ[:MAX_REPORTED]}")


def check_branches(lines: list[Line]) -> None:
    """D5.16: Regime values, and a value for both branch codes of each branch function."""
    regime = PACKAGE.Regime
    print(
        f"Regime: SUBSONIC={int(regime.SUBSONIC)} SUPERSONIC={int(regime.SUPERSONIC)}"
    )
    if (int(regime.SUBSONIC), int(regime.SUPERSONIC), len(regime)) != (0, 1, 2):
        fail("Regime is not SUBSONIC=0, SUPERSONIC=1")
    branched = {
        ln.function for ln in lines if BRANCH_PARAMETERS & set(PARAMS[ln.function])
    }
    codes: dict[tuple[str, str], set[int]] = {}
    for line in lines:
        if line.function in branched and line.status == 0:
            codes.setdefault((line.function, line.kind), set()).add(line.code)
    both = sum(1 for found in codes.values() if found == {0, 1})
    print(
        f"branch functions: {len(branched)}; (function, type) pairs with a value at both codes: "
        f"{both} of {2 * len(branched)}"
    )
    if both != 2 * len(branched):
        fail("a branch function is not replayed with both codes")


def check_errors(lines: list[Line], serial: list[Outcome]) -> None:
    """D5.17: each error raises the class of its kind with its details.

    The table errors, the null output, the status codes 3, 4, 5, 6 and 99 and a missing
    library are checked.
    """
    seen: dict[int, int] = {}
    no_error = ("no error", 0, 0, None, "", 0)
    for line, (_, detail) in zip(lines, serial, strict=True):
        if line.status == 0:
            continue
        cls, _, kind, name, reason, position = (detail or no_error)[:6]
        seen[kind] = seen.get(kind, 0) + 1
        # An invalid input (kind 1) also names the input and its position.
        good = (
            cls == ERROR_CLASSES.get(kind)
            and bool(reason)
            and (kind != 1 or name == PARAMS[line.function][position] == line.invalid)
        )
        if not good:
            fail(f"{line}: {cls} {name} {position}")
    print(f"errors of the table by kind: {dict(sorted(seen.items()))}")
    detail_struct = NATIVE.Detail()
    code = NATIVE.load().rm_comp_mach_angle_f32(
        ctypes.c_float(2.0), None, ctypes.byref(detail_struct)
    )
    try:
        ERRORS.check(code, detail_struct)
        fail("a null output gave no error")
    except PACKAGE.NullPointerError as error:
        print(
            f"null output: status {error.status}, {error.kind_name}, field {error.name!r}"
        )
    for status in (3, 4, 5, 6, 99):
        want = ERROR_CLASSES.get(status, "UnknownCoreError")
        try:
            ERRORS.check(status, NATIVE.Detail())
            fail(f"status {status}: no error")
        except PACKAGE.FluidCompressibleError as error:
            print(
                f"boundary status {status}: {type(error).__name__} ({error.kind_name})"
            )
            if type(error) is not getattr(PACKAGE, want):
                fail(f"status {status}: {type(error).__name__}, want {want}")
    saved = os.environ.get(NATIVE.LIB_ENV)
    os.environ[NATIVE.LIB_ENV] = str(ROOT / "target" / "sverif" / "no-such-library.so")
    try:
        NATIVE.load.__wrapped__()  # the uncached loader, so the loaded library is not touched
        fail("a missing library loaded")
    except PACKAGE.LibraryNotFoundError as error:
        print(f"missing library: {type(error).__name__}")
    finally:
        if saved is None:
            del os.environ[NATIVE.LIB_ENV]
        else:
            os.environ[NATIVE.LIB_ENV] = saved


def check_replay(lines: list[Line], end: int, serial: list[Outcome]) -> None:
    """D5.18: every line at f64 and f32 gives the Rust status, bits and field name."""
    if len(lines) != end:
        fail(f"{len(lines)} R lines, END {end}")
    unrounded = [
        ln
        for ln in lines
        if ln.kind == "f32"
        and any(
            not math.isnan(a) and struct.unpack("<f", struct.pack("<f", a))[0] != a
            for a in ln.args
        )
    ]
    print(f"f32 lines with a non-NaN argument not exact in f32: {len(unrounded)}")
    if unrounded:
        fail(f"f32 inputs are not rounded: {unrounded[:MAX_REPORTED]}")
    for kind in ("f64", "f32"):
        rows = [
            (ln, got)
            for ln, (got, _) in zip(lines, serial, strict=True)
            if ln.kind == kind
        ]
        diffs = [
            f"{ln}: rust {expected(ln)}, python {g}"
            for ln, g in rows
            if g != expected(ln)
        ]
        values = sum(1 for line, _ in rows if line.status == 0)
        print(
            f"replay {kind}: {len(rows)} lines ({values} values, {len(rows) - values} errors), "
            f"{len(diffs)} differences"
        )
        for text in diffs[:MAX_REPORTED]:
            fail(text)


def interleave(index: int, state: dict[str, Any]) -> None:
    """Thread 0 starts each step with a valid call, thread 1 with an invalid call.

    A result or a detail that differs from the serial call is recorded as crossed.
    """
    groups = (state["valid"][index::2], state["invalid"][index::2])
    for step in range(state["steps"]):
        for which in (index, 1 - index):
            if step < len(groups[which]):
                line, want = groups[which][step]
                got = outcome(line)
                if got != want:
                    state["crossed"].append(
                        f"thread {index}: {line}: serial {want}, now {got}"
                    )
                state["calls"][index] += 1
        if step % BARRIER_EVERY == 0:
            state[
                "barrier"
            ].wait()  # both threads run the same steps, so they meet here


def check_threads(lines: list[Line], serial: list[Outcome]) -> None:
    """D5.18: two threads interleave valid and invalid calls; eight threads replay every line."""
    pairs = list(zip(lines, serial, strict=True))
    valid = [p for p in pairs if p[0].status == 0]
    invalid = [p for p in pairs if p[0].status != 0]
    state: dict[str, Any] = {
        "valid": valid,
        "invalid": invalid,
        "steps": max(len(group[i::2]) for group in (valid, invalid) for i in (0, 1)),
        "barrier": threading.Barrier(2, timeout=60),
        "crossed": [],
        "calls": [0, 0],
    }
    threads = [threading.Thread(target=interleave, args=(i, state)) for i in (0, 1)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    calls = sum(state["calls"])
    print(
        f"two threads interleaved: {calls} calls ({len(valid)} valid, "
        f"{len(invalid)} invalid lines), {len(state['crossed'])} crossed results or details"
    )
    if calls != len(pairs):
        fail("the two threads did not make every call")
    for text in state["crossed"][:MAX_REPORTED]:
        fail(text)
    differ = 0
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(THREAD_ROUNDS):
            got = pool.map(outcome, lines)
            differ += sum(1 for a, b in zip(serial, got, strict=True) if a != b)
    print(
        f"eight threads, {THREAD_ROUNDS} rounds of {len(lines)} lines: {differ} differences"
    )
    if differ:
        fail(f"{differ} threaded outcomes differ from serial")


def main() -> int:
    """Run every check; print a summary line."""
    started = monotonic()
    path = Path(os.environ.get(RESULTS_VARIABLE) or DEFAULT_RESULTS)
    if not path.is_file():
        print(f"the Rust table {path} is missing; make it as the module doc says")
        return 2
    lines, end = read_lines(path)
    print(
        f"library version {PACKAGE.__version__}; Rust table {path.name}: {len(lines)} lines"
    )
    serial = [outcome(line) for line in lines]
    check_exports()
    check_branches(lines)
    check_errors(lines, serial)
    check_replay(lines, end, serial)
    check_threads(lines, serial)
    print(f"time {monotonic() - started:.1f} s; failures {len(FAILURES)}")
    print("PYTHON CHECK OK" if not FAILURES else "PYTHON CHECK FAILED")
    return 0 if not FAILURES else 1


if __name__ == "__main__":
    sys.exit(main())
