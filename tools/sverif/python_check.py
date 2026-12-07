# Copyright (c) 2026 Kevin J. Rice
"""SVERIF D5.16 to D5.18: check the Python ctypes package without pytest.

Run from the repository root after the release build of the C library:

    python3 -I tools/sverif/python_check.py

The C library is the one that the package loads (RICEMATH_FLUID_COMPRESSIBLE_LIB, else
target/release). The Rust results are the table of `wasm/examples/fixture_results.rs`:
RICEMATH_FLUID_COMPRESSIBLE_RESULTS, else target/sverif/fixture_results.tsv, which the script
makes with `cargo run` when it is missing. Standard library only. Exit 0 when every check
passes, 1 when a check fails.
"""

import ast
import ctypes
import inspect
import math
import os
import re
import struct
import subprocess
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from time import monotonic
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "python"))

import ricemath_fluid_compressible as package
from ricemath_fluid_compressible import _errors, _native

RESULTS_VARIABLE = "RICEMATH_FLUID_COMPRESSIBLE_RESULTS"
DEFAULT_RESULTS = ROOT / "target" / "sverif" / "fixture_results.tsv"
MAX_REPORTED = 10
THREAD_ROUNDS = 4
FAILURES: list[str] = []


def fail(text: str) -> None:
    """Record one failed check."""
    FAILURES.append(text)
    print(f"FAIL: {text}")


def bits(value: float) -> str:
    """Return the 16 hex digits of the f64 bit pattern of `value`."""
    return struct.pack(">d", value).hex()


class Line(NamedTuple):
    """One `R` line of the Rust results table."""

    kind: str
    function: str
    code: int
    args: list[float]
    status: int
    result: str
    invalid: str


def results_path() -> Path:
    """Return the Rust results table; make it with cargo when it is missing."""
    given = os.environ.get(RESULTS_VARIABLE)
    if given:
        return Path(given)
    if not DEFAULT_RESULTS.is_file():
        DEFAULT_RESULTS.parent.mkdir(parents=True, exist_ok=True)
        command = [
            "cargo",
            "run",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--quiet",
            "-p",
            "ricemath-fluid-compressible-wasm",
            "--example",
            "fixture_results",
        ]
        with DEFAULT_RESULTS.open("w", encoding="utf-8") as out:
            subprocess.run(command, cwd=ROOT, stdout=out, check=True)
    return DEFAULT_RESULTS


def read_lines(path: Path) -> tuple[list[Line], int]:
    """All `R` lines of the table and the count of its `END` line (-1 when missing)."""
    lines: list[Line] = []
    end = -1
    for text in path.read_text(encoding="utf-8").splitlines():
        if text.startswith("R\t"):
            field = text.split("\t")
            args = [struct.unpack(">d", bytes.fromhex(h))[0] for h in field[4].split(",") if h]
            lines.append(
                Line(field[1], field[2], int(field[3]), args, int(field[5]), field[6], field[7])
            )
        elif text.startswith("END "):
            end = int(text[4:])
    return lines, end


def parameters(name: str) -> list[str]:
    """Parameter names of the package function `name`."""
    return list(inspect.signature(getattr(package, name)).parameters)


def call_arguments(line: Line) -> list[float]:
    """The package arguments: the floats, with the branch code at the place of its parameter."""
    names = parameters(line.function)
    full = list(line.args)
    for position, param in enumerate(names):
        if param in {"regime", "branch"}:
            full.insert(position, line.code)
    if len(full) != len(names):
        fail(f"{line.function}: {len(full)} arguments for {len(names)} parameters")
    return full


def expected(line: Line) -> str:
    """The Rust outcome as text: `0 <bits>` or `<C status> <input name>`."""
    if line.status == 0:
        return f"0 {line.result}"
    status = line.status
    if status == 1:
        status += 256 * (parameters(line.function).index(line.invalid) + 1)
    return f"{status} {line.invalid}"


def outcome(line: Line) -> str:
    """Call the package for `line`; the outcome as text in the form of `expected`."""
    name = line.function + ("_f32" if line.kind == "f32" else "")
    try:
        value = getattr(package, name)(*call_arguments(line))
    except package.FluidCompressibleError as error:
        return f"{error.status} {error.name or '-'}"
    if type(value) is not float:
        return f"type {type(value).__name__}"
    return f"0 {bits(value)}"


def d1_inventory() -> list[str]:
    """The D1 inventory: every `pub fn` of the function modules of src/ (as check_specs.py)."""
    names: list[str] = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        names += re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    return names


def stub_signatures() -> dict[str, tuple[list[tuple[str, str]], str]]:
    """Top-level functions of __init__.pyi: name -> ([(parameter, annotation)], return)."""
    text = (ROOT / "python" / "ricemath_fluid_compressible" / "__init__.pyi").read_text("utf-8")
    found = {}
    for node in ast.parse(text).body:
        if isinstance(node, ast.FunctionDef):
            params = [(a.arg, ast.unparse(a.annotation)) for a in node.args.args if a.annotation]
            found[node.name] = (params, ast.unparse(node.returns) if node.returns else "")
    return found


def check_exports(lines: list[Line]) -> None:
    """D5.16: exports against the D1 inventory, stubs, Regime and both branches."""
    inventory = d1_inventory()
    lib = _native.load()
    exported = [n for n in package.__all__ if inspect.isfunction(getattr(package, n, None))]
    singles = [n for n in exported if n.endswith("_f32")]
    doubles = [n for n in exported if not n.endswith("_f32")]
    print(f"D1 inventory: {len(inventory)} pub fn names in src/ ({len(set(inventory))} distinct)")
    print(f"exported names: {len(exported)} ({len(doubles)} names, {len(singles)} _f32 companions)")
    if len(exported) != 100 or len(doubles) != 50 or len(singles) != 50:
        fail("the count of exported names is not 100 (50 + 50)")
    if sorted(doubles) != sorted(set(inventory)):
        fail(f"exports differ from D1: {sorted(set(inventory) ^ set(doubles))}")
    if sorted(singles) != sorted(f"{n}_f32" for n in doubles):
        fail("a name has no _f32 companion")
    missing_c = [n for n in exported if not hasattr(lib, f"rm_comp_{n}")]
    print(f"C symbols rm_comp_<name> resolved: {len(exported) - len(missing_c)} of {len(exported)}")
    if missing_c:
        fail(f"C symbols missing: {missing_c}")
    stubs = stub_signatures()
    differ = []
    textual = []
    for name in exported:
        sig = inspect.signature(getattr(package, name))
        runtime = [
            (p.name, "Regime | int" if p.annotation != float else "float")
            for p in sig.parameters.values()
        ]
        stub = stubs.get(name)
        if stub == (runtime, "float"):
            continue
        # Regime is an IntEnum, so the stub type `int` accepts the same values as `Regime | int`.
        same = (
            stub is not None
            and stub[1] == "float"
            and [(n, "Regime | int" if a == "int" else a) for n, a in stub[0]] == runtime
        )
        (textual if same else differ).append(name)
    print(
        f"stub signatures equal to runtime signatures: {len(exported) - len(differ)} "
        f"({len(textual)} write `int` for `Regime | int`: {', '.join(textual) or 'none'})"
    )
    if differ:
        fail(f"stub and runtime signatures differ: {differ[:MAX_REPORTED]}")
    regime = package.Regime
    print(f"Regime: SUBSONIC={int(regime.SUBSONIC)} SUPERSONIC={int(regime.SUPERSONIC)}")
    if (int(regime.SUBSONIC), int(regime.SUPERSONIC), len(regime)) != (0, 1, 2):
        fail("Regime is not SUBSONIC=0, SUPERSONIC=1")
    branched = {n for n in doubles if {"regime", "branch"} & set(parameters(n))}
    codes: dict[tuple[str, str], set[int]] = {}
    for line in lines:
        if line.function in branched and line.status == 0:
            codes.setdefault((line.function, line.kind), set()).add(line.code)
    both = sum(1 for key in codes if codes[key] == {0, 1})
    print(
        f"branch functions: {len(branched)}; (function, type) pairs replayed with both codes "
        f"and a value: {both} of {2 * len(branched)}"
    )
    if both != 2 * len(branched):
        fail("a branch function is not replayed with both codes")


def check_errors(lines: list[Line]) -> None:
    """D5.17: kinds 1 to 6 to their classes, detail fields, and LibraryNotFoundError."""
    classes = {
        1: package.InvalidInputError,
        2: package.NoValueError,
        3: package.NoConvergenceError,
        4: package.NullPointerError,
        5: package.CorePanicError,
    }
    seen: dict[int, int] = {}
    for line in lines:
        if line.status == 0:
            continue
        name = line.function + ("_f32" if line.kind == "f32" else "")
        try:
            getattr(package, name)(*call_arguments(line))
            fail(f"{line}: no error")
        except package.FluidCompressibleError as error:
            seen[error.kind] = seen.get(error.kind, 0) + 1
            if type(error) is not classes.get(error.kind) or not error.reason:
                fail(f"{line}: {type(error).__name__} kind {error.kind} reason {error.reason!r}")
            if error.kind == 1 and (
                error.name != line.invalid
                or parameters(line.function)[error.position] != line.invalid
            ):
                fail(f"{line}: name {error.name} position {error.position}")
    print(f"reachable errors from the table by kind: {dict(sorted(seen.items()))}")
    lib = _native.load()
    detail = _native.Detail()
    native = lib.rm_comp_mach_angle_f32
    code = native(ctypes.c_float(2.0), None, ctypes.byref(detail))
    try:
        _errors.check(code, detail)
        fail("a null output gave no error")
    except package.NullPointerError as error:
        print(f"null output: status {error.status}, {error.kind_name}, field {error.name!r}")
    for kind in (4, 5, 6, 99):
        try:
            _errors.check(kind, _native.Detail())
            fail(f"status {kind}: no error")
        except package.FluidCompressibleError as error:
            want = classes.get(kind, package.UnknownCoreError)
            print(f"boundary status {kind}: {type(error).__name__} ({error.kind_name})")
            if type(error) is not want:
                fail(f"status {kind}: {type(error).__name__}, want {want.__name__}")
    env = dict(os.environ, RICEMATH_FLUID_COMPRESSIBLE_LIB=str(ROOT / "target" / "no-such.so"))
    probe = (
        f"import sys; sys.path.insert(0, {str(ROOT / 'python')!r})\n"
        "try:\n    import ricemath_fluid_compressible\nexcept OSError as e:\n"
        "    print(type(e).__name__)\nelse:\n    print('loaded')\n"
    )
    run = subprocess.run(
        [sys.executable, "-I", "-c", probe], env=env, capture_output=True, text=True, check=False
    )
    print(f"missing library: {run.stdout.strip()}")
    if run.stdout.strip() != "LibraryNotFoundError":
        fail(f"missing library gave {run.stdout.strip()!r} {run.stderr.strip()[-200:]!r}")


def check_replay(lines: list[Line], end: int) -> list[str]:
    """D5.18: every line at f64 and f32 gives the Rust status, bits and field name."""
    if len(lines) != end:
        fail(f"{len(lines)} R lines, END {end}")
    unrounded = [
        line
        for line in lines
        if line.kind == "f32"
        and any(
            not math.isnan(a) and struct.unpack("<f", struct.pack("<f", a))[0] != a
            for a in line.args
        )
    ]
    print(f"f32 lines with a non-NaN argument not exact in f32: {len(unrounded)}")
    if unrounded:
        fail(f"f32 inputs are not rounded: {unrounded[:MAX_REPORTED]}")
    serial = [outcome(line) for line in lines]
    for kind in ("f64", "f32"):
        rows = [(line, got) for line, got in zip(lines, serial, strict=True) if line.kind == kind]
        diffs = [
            f"{line}: rust {expected(line)}, python {got}"
            for line, got in rows
            if got != expected(line)
        ]
        values = sum(1 for line, _ in rows if line.status == 0)
        print(
            f"replay {kind}: {len(rows)} lines ({values} values, {len(rows) - values} errors), "
            f"{len(diffs)} differences"
        )
        for text in diffs[:MAX_REPORTED]:
            fail(text)
    return serial


def check_threads(lines: list[Line], serial: list[str]) -> None:
    """D5.18: interleaved valid and invalid calls on two threads, then an 8-thread replay."""
    valid = [(line, s) for line, s in zip(lines, serial, strict=True) if line.status == 0]
    invalid = [(line, s) for line, s in zip(lines, serial, strict=True) if line.status != 0]
    reasons: dict[int, str] = {}

    def reason(line: Line) -> str:
        try:
            getattr(package, line.function + ("_f32" if line.kind == "f32" else ""))(
                *call_arguments(line)
            )
        except package.FluidCompressibleError as error:
            return f"{error.status}|{error.name}|{error.reason}|{error.position}"
        return "value"

    for line, _ in invalid:
        reasons[id(line)] = reason(line)
    steps = max(len(valid[i::2]) for i in (0, 1))
    steps = max(steps, *(len(invalid[i::2]) for i in (0, 1)))
    barrier = threading.Barrier(2, timeout=60)
    crossed: list[str] = []
    counts = [0, 0]

    def worker(index: int) -> None:
        # Thread 0 takes valid, invalid, valid, ...; thread 1 takes invalid, valid, ...
        # so that at each step one thread fails while the other succeeds.
        mine_valid = valid[index::2]
        mine_invalid = invalid[index::2]
        for step in range(steps):
            order = (0, 1) if (step + index) % 2 == 0 else (1, 0)
            for which in order:
                pool = mine_valid if which == 0 else mine_invalid
                if step >= len(pool):
                    continue
                line, want = pool[step]
                got = outcome(line)
                if got != want:
                    crossed.append(f"thread {index}: {line}: serial {want}, now {got}")
                if which == 1 and reason(line) != reasons[id(line)]:
                    crossed.append(f"thread {index}: {line}: detail differs")
                counts[index] += 1
            if step % 256 == 0:
                barrier.wait()  # both threads run the same steps, so they meet here

    threads = [threading.Thread(target=worker, args=(i,)) for i in (0, 1)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    print(
        f"two threads interleaved: {sum(counts)} calls ({len(valid)} valid, {len(invalid)} "
        f"invalid lines), {len(crossed)} calls with a crossed result or detail"
    )
    for text in crossed[:MAX_REPORTED]:
        fail(text)
    differ = 0
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(THREAD_ROUNDS):
            differ += sum(
                1 for want, got in zip(serial, pool.map(outcome, lines), strict=True) if want != got
            )
    print(f"eight threads, {THREAD_ROUNDS} rounds of {len(lines)} lines: {differ} differences")
    if differ:
        fail(f"{differ} threaded outcomes differ from serial")


def main() -> int:
    """Run every check; print a summary line."""
    started = monotonic()
    path = results_path()
    lines, end = read_lines(path)
    print(f"library version {package.__version__}; Rust table {path.name}: {len(lines)} lines")
    check_exports(lines)
    check_errors(lines)
    serial = check_replay(lines, end)
    check_threads(lines, serial)
    print(f"time {monotonic() - started:.1f} s; failures {len(FAILURES)}")
    print("PYTHON CHECK OK" if not FAILURES else "PYTHON CHECK FAILED")
    return 0 if not FAILURES else 1


if __name__ == "__main__":
    sys.exit(main())
