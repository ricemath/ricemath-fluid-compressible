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
from types import ModuleType
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[2]
RESULTS_VARIABLE = "RICEMATH_FLUID_COMPRESSIBLE_RESULTS"
DEFAULT_RESULTS = ROOT / "target" / "sverif" / "fixture_results.tsv"
MAX_REPORTED = 10
THREAD_ROUNDS = 4
BARRIER_EVERY = 256
BRANCH_PARAMETERS = frozenset({"regime", "branch"})
FAILURES: list[str] = []


def import_package() -> tuple[ModuleType, ModuleType, ModuleType]:
    """Import the package of python/ and its `_errors` and `_native` modules."""
    sys.path.insert(0, str(ROOT / "python"))
    package = importlib.import_module("ricemath_fluid_compressible")
    errors = importlib.import_module("ricemath_fluid_compressible._errors")
    native = importlib.import_module("ricemath_fluid_compressible._native")
    return package, errors, native


PACKAGE, ERRORS, NATIVE = import_package()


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


def read_lines(path: Path) -> tuple[list[Line], int]:
    """Return all `R` lines of the table and the count of its `END` line (-1 when missing)."""
    lines: list[Line] = []
    end = -1
    for text in path.read_text(encoding="utf-8").splitlines():
        if text.startswith("R\t"):
            f = text.split("\t")
            args = [struct.unpack(">d", bytes.fromhex(h))[0] for h in f[4].split(",") if h]
            lines.append(Line(f[1], f[2], int(f[3]), args, int(f[5]), f[6], f[7]))
        elif text.startswith("END "):
            end = int(text[4:])
    return lines, end


def package_name(line: Line) -> str:
    """Return the package function of `line`: the name, with `_f32` for an f32 line."""
    return line.function + ("_f32" if line.kind == "f32" else "")


def parameters(name: str) -> list[str]:
    """Return the parameter names of the package function `name`."""
    return list(inspect.signature(getattr(PACKAGE, name)).parameters)


def call_arguments(line: Line) -> list[float]:
    """Return the floats of `line` with the branch code at the place of its parameter."""
    full = list(line.args)
    for position, param in enumerate(parameters(line.function)):
        if param in BRANCH_PARAMETERS:
            full.insert(position, line.code)
    return full


def expected(line: Line) -> str:
    """Return the Rust outcome as text: `0 <bits>` or `<C status> <input name>`."""
    if line.status == 0:
        return f"0 {line.result}"
    status = line.status
    if status == 1:
        status += 256 * (parameters(line.function).index(line.invalid) + 1)
    return f"{status} {line.invalid}"


def outcome(line: Line) -> str:
    """Call the package for `line`; return the outcome in the form of `expected`."""
    try:
        value = getattr(PACKAGE, package_name(line))(*call_arguments(line))
    except PACKAGE.FluidCompressibleError as error:
        return f"{error.status} {error.name or '-'}"
    if type(value) is not float:
        return f"type {type(value).__name__}"
    return f"0 {bits(value)}"


def details(line: Line) -> str:
    """Return every detail field of the error of `line` as text ("value" for no error)."""
    try:
        getattr(PACKAGE, package_name(line))(*call_arguments(line))
    except PACKAGE.FluidCompressibleError as e:
        fields = (e.status, e.kind, e.name, e.reason, e.position, e.expected, e.found)
        return repr((*fields, e.index, e.expected_value, e.found_value))
    return "value"


def d1_inventory() -> list[str]:
    """Return the D1 inventory: every `pub fn` of src/ (the rule of tools/check_specs.py)."""
    names: list[str] = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        names += re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    return names


def stub_signatures() -> dict[str, tuple[list[tuple[str, str]], str]]:
    """Return the functions of __init__.pyi: name -> ([(parameter, annotation)], return)."""
    path = ROOT / "python" / "ricemath_fluid_compressible" / "__init__.pyi"
    found = {}
    for node in ast.parse(path.read_text(encoding="utf-8")).body:
        if isinstance(node, ast.FunctionDef):
            params = [(a.arg, ast.unparse(a.annotation)) for a in node.args.args if a.annotation]
            found[node.name] = (params, ast.unparse(node.returns) if node.returns else "")
    return found


def check_names() -> list[str]:
    """D5.16: count the exports and compare them with D1 and the C symbols."""
    inventory = d1_inventory()
    lib = NATIVE.load()
    exported = [n for n in PACKAGE.__all__ if inspect.isfunction(getattr(PACKAGE, n, None))]
    singles = [n for n in exported if n.endswith("_f32")]
    doubles = [n for n in exported if not n.endswith("_f32")]
    print(f"D1 inventory: {len(inventory)} pub fn names in src/ ({len(set(inventory))} distinct)")
    print(f"exported names: {len(exported)} ({len(doubles)} names, {len(singles)} _f32 companions)")
    if (len(exported), len(doubles), len(singles)) != (100, 50, 50):
        fail("the count of exported names is not 100 (50 + 50)")
    if sorted(doubles) != sorted(set(inventory)):
        fail(f"exports differ from D1: {sorted(set(inventory) ^ set(doubles))}")
    if sorted(singles) != sorted(f"{n}_f32" for n in doubles):
        fail("a name has no _f32 companion")
    missing = [n for n in exported if not hasattr(lib, f"rm_comp_{n}")]
    print(f"C symbols rm_comp_<name> resolved: {len(exported) - len(missing)} of {len(exported)}")
    if missing:
        fail(f"C symbols missing: {missing}")
    return exported


def check_stubs(exported: list[str]) -> None:
    """D5.16: compare the runtime signatures with the stub file."""
    stubs = stub_signatures()
    differ = []
    textual = []
    for name in exported:
        runtime = [
            (p.name, "float" if p.annotation is float else "Regime | int")
            for p in inspect.signature(getattr(PACKAGE, name)).parameters.values()
        ]
        stub = stubs.get(name, ([], ""))
        # Regime is an IntEnum, so the stub type `int` accepts the same values as `Regime | int`.
        widened = [(n, "Regime | int" if a == "int" else a) for n, a in stub[0]]
        if stub == (runtime, "float"):
            continue
        (textual if (widened, stub[1]) == (runtime, "float") else differ).append(name)
    print(
        f"stub signatures equal to runtime signatures: {len(exported) - len(differ)} "
        f"({len(textual)} write `int` for `Regime | int`: {', '.join(textual) or 'none'})"
    )
    if differ:
        fail(f"stub and runtime signatures differ: {differ[:MAX_REPORTED]}")


def check_branches(lines: list[Line]) -> None:
    """D5.16: Regime values, and a value for both branch codes of each branch function."""
    regime = PACKAGE.Regime
    print(f"Regime: SUBSONIC={int(regime.SUBSONIC)} SUPERSONIC={int(regime.SUPERSONIC)}")
    if (int(regime.SUBSONIC), int(regime.SUPERSONIC), len(regime)) != (0, 1, 2):
        fail("Regime is not SUBSONIC=0, SUPERSONIC=1")
    names = {line.function for line in lines}
    branched = {n for n in names if BRANCH_PARAMETERS & set(parameters(n))}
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


def check_table_errors(lines: list[Line], classes: dict[int, type]) -> None:
    """D5.17: each error line of the table raises the class of its kind with its details."""
    seen: dict[int, int] = {}
    for line in lines:
        if line.status == 0:
            continue
        try:
            getattr(PACKAGE, package_name(line))(*call_arguments(line))
        except PACKAGE.FluidCompressibleError as error:
            seen[error.kind] = seen.get(error.kind, 0) + 1
            good = type(error) is classes.get(error.kind) and bool(error.reason)
            if error.kind == 1:
                good = good and error.name == line.invalid
                good = good and parameters(line.function)[error.position] == line.invalid
            if not good:
                fail(f"{line}: {type(error).__name__} {error.name} {error.position}")
        else:
            fail(f"{line}: no error")
    print(f"errors of the table by kind: {dict(sorted(seen.items()))}")


def check_boundary_errors(classes: dict[int, type]) -> None:
    """D5.17: null output, the status codes 3, 4, 5, 6 and 99, and a missing library."""
    detail = NATIVE.Detail()
    code = NATIVE.load().rm_comp_mach_angle_f32(ctypes.c_float(2.0), None, ctypes.byref(detail))
    try:
        ERRORS.check(code, detail)
        fail("a null output gave no error")
    except PACKAGE.NullPointerError as error:
        print(f"null output: status {error.status}, {error.kind_name}, field {error.name!r}")
    for status in (3, 4, 5, 6, 99):
        want = classes.get(status, PACKAGE.UnknownCoreError)
        try:
            ERRORS.check(status, NATIVE.Detail())
            fail(f"status {status}: no error")
        except PACKAGE.FluidCompressibleError as error:
            print(f"boundary status {status}: {type(error).__name__} ({error.kind_name})")
            if type(error) is not want:
                fail(f"status {status}: {type(error).__name__}, want {want.__name__}")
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


def not_f32(value: float) -> bool:
    """Return True when `value` is not NaN and is not exact in f32."""
    return not math.isnan(value) and struct.unpack("<f", struct.pack("<f", value))[0] != value


def check_replay(lines: list[Line], end: int) -> list[str]:
    """D5.18: every line at f64 and f32 gives the Rust status, bits and field name."""
    if len(lines) != end:
        fail(f"{len(lines)} R lines, END {end}")
    unrounded = [ln for ln in lines if ln.kind == "f32" and any(map(not_f32, ln.args))]
    print(f"f32 lines with a non-NaN argument not exact in f32: {len(unrounded)}")
    if unrounded:
        fail(f"f32 inputs are not rounded: {unrounded[:MAX_REPORTED]}")
    serial = [outcome(line) for line in lines]
    for kind in ("f64", "f32"):
        rows = [(ln, got) for ln, got in zip(lines, serial, strict=True) if ln.kind == kind]
        diffs = [f"{ln}: rust {expected(ln)}, python {g}" for ln, g in rows if g != expected(ln)]
        values = sum(1 for line, _ in rows if line.status == 0)
        print(
            f"replay {kind}: {len(rows)} lines ({values} values, {len(rows) - values} errors), "
            f"{len(diffs)} differences"
        )
        for text in diffs[:MAX_REPORTED]:
            fail(text)
    return serial


class Interleave:
    """Two threads: one makes a valid call while the other makes an invalid call."""

    def __init__(self, lines: list[Line], serial: list[str]) -> None:
        """Split the lines into valid and invalid ones; keep the serial outcomes and details."""
        pairs = list(zip(lines, serial, strict=True))
        self.valid = [p for p in pairs if p[0].status == 0]
        self.invalid = [p for p in pairs if p[0].status != 0]
        self.details = {id(line): details(line) for line, _ in self.invalid}
        self.steps = max(len(group[i::2]) for group in (self.valid, self.invalid) for i in (0, 1))
        self.barrier = threading.Barrier(2, timeout=60)
        self.crossed: list[str] = []
        self.calls = [0, 0]

    def call(self, index: int, line: Line, want: str) -> None:
        """Make one call; record a result or a detail that differs from the serial call."""
        got = outcome(line)
        if got != want:
            self.crossed.append(f"thread {index}: {line}: serial {want}, now {got}")
        if line.status != 0 and details(line) != self.details[id(line)]:
            self.crossed.append(f"thread {index}: {line}: detail differs")
        self.calls[index] += 1

    def worker(self, index: int) -> None:
        """Thread 0 starts each step with a valid call, thread 1 with an invalid call."""
        groups = (self.valid[index::2], self.invalid[index::2])
        for step in range(self.steps):
            for which in (index, 1 - index):
                if step < len(groups[which]):
                    self.call(index, *groups[which][step])
            if step % BARRIER_EVERY == 0:
                self.barrier.wait()  # both threads run the same steps, so they meet here

    def run(self) -> None:
        """Run both threads and report."""
        threads = [threading.Thread(target=self.worker, args=(i,)) for i in (0, 1)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        print(
            f"two threads interleaved: {sum(self.calls)} calls ({len(self.valid)} valid, "
            f"{len(self.invalid)} invalid lines), {len(self.crossed)} crossed results or details"
        )
        if sum(self.calls) != len(self.valid) + len(self.invalid):
            fail("the two threads did not make every call")
        for text in self.crossed[:MAX_REPORTED]:
            fail(text)


def check_pool(lines: list[Line], serial: list[str]) -> None:
    """D5.18: eight threads replay every line; the outcomes equal the serial outcomes."""
    differ = 0
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(THREAD_ROUNDS):
            got = pool.map(outcome, lines)
            differ += sum(1 for a, b in zip(serial, got, strict=True) if a != b)
    print(f"eight threads, {THREAD_ROUNDS} rounds of {len(lines)} lines: {differ} differences")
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
    print(f"library version {PACKAGE.__version__}; Rust table {path.name}: {len(lines)} lines")
    classes = {
        1: PACKAGE.InvalidInputError,
        2: PACKAGE.NoValueError,
        3: PACKAGE.NoConvergenceError,
        4: PACKAGE.NullPointerError,
        5: PACKAGE.CorePanicError,
    }
    check_stubs(check_names())
    check_branches(lines)
    check_table_errors(lines, classes)
    check_boundary_errors(classes)
    serial = check_replay(lines, end)
    Interleave(lines, serial).run()
    check_pool(lines, serial)
    print(f"time {monotonic() - started:.1f} s; failures {len(FAILURES)}")
    print("PYTHON CHECK OK" if not FAILURES else "PYTHON CHECK FAILED")
    return 0 if not FAILURES else 1


if __name__ == "__main__":
    sys.exit(main())
