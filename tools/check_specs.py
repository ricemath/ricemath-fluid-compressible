"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file (or `all`); each function of the spec has rows in that file. Each
`pub fn` of a function module is in the `functions` list of exactly one spec of that module,
and each function of the fixture file is in a spec. A spec has status `implemented` exactly
when all its functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "batch",
    "isentropic",
    "isentropic_inverse",
    "normal_shock",
    "normal_shock_inverse",
    "oblique",
    "oblique_wave",
    "prandtl_meyer",
    "fanno",
    "fanno_inverse",
    "rayleigh",
    "rayleigh_inverse",
    "pipe_flow",
    "pipeline",
    "compression",
    "nozzle",
    "conical",
    "reflection",
    "shock_polar",
    "vibrational",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the function keys of a fixture, or None if the file is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }


def _check_fixture(
    top: dict[str, str],
    listed: list[str],
    where: pathlib.Path,
    fixture_functions: set[str],
    errors: list[str],
) -> None:
    """Check the spec fixture fields and append diagnostics in order."""
    parts = top["fixture"].split()
    if len(parts) != 2:
        errors.append(f"{where}: fixture must be '<file> <key>'")
    elif parts[0].endswith(".rs") or parts[0].startswith("tests/data/"):
        # A generated Rust reference file (tools/oracle/gen_*.py) instead of a values.tsv key.
        if not (ROOT / parts[0]).is_file():
            errors.append(f"{where}: fixture file {parts[0]} missing")
    else:
        ks = keys_of(parts[0])
        if ks is None:
            errors.append(f"{where}: fixture file {parts[0]} missing")
        elif parts[1] != "all" and parts[1] not in ks:
            errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")
        else:
            fixture_functions.update(ks)
            for f in listed:
                key = f.removesuffix("_batch") if top["module"] == "batch" else f
                if f != "batch_kernel" and key not in ks:
                    errors.append(f"{where}: {f} has no rows in {parts[0]}")


def _check_validation(text: str, where: pathlib.Path, errors: list[str]) -> list[str]:
    """Check the spec validation fields and append diagnostics in order."""
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return tests


def _check_status(
    top: dict[str, str],
    listed: list[str],
    fns: dict[str, str],
    where: pathlib.Path,
    errors: list[str],
) -> bool:
    """Check the spec status fields and append diagnostics in order."""
    mod, status = top["module"], top["status"]
    exist = [fns.get(f) == mod for f in listed]
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but the functions in src/{mod}.rs exist: {all(exist)}"
        )
    else:
        return status == "implemented"
    return False


def _functions(errors: list[str]) -> dict[str, str]:
    """Collect public function modules and report missing module declarations."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        source = path.read_text(encoding="utf-8")
        names = re.findall(r"^pub (?:const )?fn (\w+)", source, re.MULTILINE)
        if mod == "batch":
            names += re.findall(r"^batch_relation!\(\s*(\w+)", source, re.MULTILINE)
        for name in names:
            fns[name] = mod
    return fns


def _check_functions(
    spec: pathlib.Path,
    text: str,
    top: dict[str, str],
    owner: dict[str, pathlib.Path],
    errors: list[str],
) -> list[str]:
    """Check the function list, signatures and unique spec ownership."""
    where = spec.relative_to(ROOT)
    name, mod = top["name"], top["module"]
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if not re.search(rf"pub (?:const )?fn {re.escape(f)}[<(]", text):
            errors.append(f"{where}: signatures do not name pub fn {f}")
    return listed


def main() -> None:
    """Check that specs, fixtures and implemented functions agree."""
    errors = []
    fns = _functions(errors)
    owner = {}
    fixture_functions = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        listed = _check_functions(spec, text, top, owner, errors)
        _check_fixture(top, listed, where, fixture_functions, errors)
        tests = _check_validation(text, where, errors)
        if _check_status(top, listed, fns, where, errors):
            errors += [
                f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()
            ]
    errors += [
        f"src/{mod}.rs: pub fn {n} is in no spec" for n, mod in fns.items() if n not in owner
    ]
    errors += [
        f"tests/fixtures: function {n} is in no spec"
        for n in sorted(fixture_functions - {"function"})
        if n not in owner
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(specs)} specs, {len(owner)} functions, "
        f"{len(fns)} implemented, all consistent"
    )


if __name__ == "__main__":
    main()
