"""Enforce lint standard v1 and its counted exception baseline."""

EXPECTED_RUST = '[workspace.lints.rust]\nrust_2018_idioms = { level = "deny", priority = -1 }\nmissing_docs = "deny"\nmissing_debug_implementations = "deny"\nunreachable_pub = "deny"\ntrivial_casts = "deny"\ntrivial_numeric_casts = "deny"\nunused_qualifications = "deny"\nunsafe_op_in_unsafe_fn = "deny"\n'
EXPECTED_CLIPPY = '[workspace.lints.clippy]\nall = { level = "deny", priority = -1 }\npedantic = { level = "deny", priority = -1 }\nmany_single_char_names = "allow"\nallow_attributes = "deny"\nallow_attributes_without_reason = "deny"\ncognitive_complexity = "deny"\ndbg_macro = "deny"\nexpect_used = "deny"\nfloat_cmp_const = "deny"\nindexing_slicing = "deny"\nlossy_float_literal = "deny"\nmultiple_unsafe_ops_per_block = "deny"\npanic = "deny"\nprint_stderr = "deny"\nprint_stdout = "deny"\nstd_instead_of_core = "deny"\ntodo = "deny"\nundocumented_unsafe_blocks = "deny"\nunimplemented = "deny"\nunreachable = "deny"\nunwrap_used = "deny"\n'
EXPECTED_CONFIGS = {
    ".cargo/config.toml": '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n',
    "tools/lint/clippy.toml": "cognitive-complexity-threshold = 20\ntoo-many-lines-threshold = 80\ntoo-many-arguments-threshold = 8\nallow-unwrap-in-tests = true\nallow-expect-in-tests = true\nallow-panic-in-tests = true\nallow-indexing-slicing-in-tests = true\nallow-print-in-tests = true\n",
    "tools/lint/ruff.toml": 'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]\n',
    "tools/lint/clang-tidy.yaml": "Checks: -*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling\nWarningsAsErrors: *\nHeaderFilterRegex: capi/\nCheckOptions:\n  readability-function-cognitive-complexity.Threshold: 20\n  readability-function-size.LineThreshold: 80\n",
}
EXPECTED_OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP = {
    "target",
    ".git",
    "node_modules",
    ".codegraph",
    ".aws",
    ".codex",
    ".agents",
    ".venv",
    "__pycache__",
    ".ruff_cache",
}


def files(root):
    """Walk source paths without build outputs or session metadata."""
    for directory, dirs, names in os.walk(root):
        dirs[:] = sorted(name for name in dirs if name not in SKIP)
        for name in sorted(names):
            path = Path(directory) / name
            if not path.is_symlink():
                yield path


def normalized(text):
    """Ignore blank lines and full-line comments in fixed configurations."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def load_toml(path):
    """Read standard-library TOML."""
    return tomllib.loads(path.read_text())


def attributes(text):
    """Extract balanced Rust attributes, including nested cfg_attr attributes."""
    text = re.sub(r"/\*.*?\*/|//[^\n]*", "", text, flags=re.DOTALL)
    for match in re.finditer(r"#!?\s*\[", text):
        start = match.end()
        depth = 1
        quoted = False
        escaped = False
        for index in range(start, len(text)):
            char = text[index]
            if quoted:
                if escaped:
                    escaped = False
                elif char == "\\":
                    escaped = True
                elif char == '"':
                    quoted = False
            elif char == '"':
                quoted = True
            elif char == "[":
                depth += 1
            elif char == "]":
                depth -= 1
                if depth == 0:
                    yield text[start:index]
                    break


def exception_count(text):
    """Count individual Rust lint names and foreign suppression markers."""
    count = len(re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", text))
    for attribute in attributes(text):
        for match in re.finditer(r"\bexpect\s*\(([^)]*)\)", attribute, re.DOTALL):
            names = re.split(r"\breason\s*=", match[1], maxsplit=1)[0]
            count += len([name for name in names.split(",") if name.strip()])
    return count


def ruff_pairs(root):
    """Return the actual legacy file/code pairs from strict Ruff."""
    paths = [
        str(path.relative_to(root))
        for path in files(root)
        if path.suffix == ".py" and path.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    if not paths:
        return set()
    result = subprocess.run(
        ["ruff", "check", "--config", "tools/lint/ruff.toml", "--output-format", "json", *paths],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in {0, 1}:
        raise ValueError(result.stderr.strip())
    return {
        (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }


def check(root, *, emit=True):
    """Check fixed settings and exact baselines; return all faults."""
    faults = []

    def fault(path, message):
        faults.append(f"check_lints: {path}: {message}")

    try:
        manifest = load_toml(root / "Cargo.toml")
        expected = tomllib.loads(EXPECTED_RUST + EXPECTED_CLIPPY)["workspace"]["lints"]
        if manifest.get("workspace", {}).get("lints") != expected:
            fault("Cargo.toml", "workspace lint tables differ from lint standard v1")
        text = (root / "Cargo.toml").read_text()
        for table in (EXPECTED_RUST, EXPECTED_CLIPPY):
            name = table.splitlines()[0]
            actual = re.search(re.escape(name) + r"[^\[]*", text)
            if actual is None or normalized(actual[0]) != normalized(table):
                fault("Cargo.toml", f"{name} must match the standard text and order")
        for path in files(root):
            relative = path.relative_to(root).as_posix()
            if path.name == "Cargo.toml" and load_toml(path).get("lints") != {"workspace": True}:
                fault(relative, "must inherit workspace lints without local lint tables")
        if "#![forbid(unsafe_code)]" not in (root / "src/lib.rs").read_text():
            fault("src/lib.rs", "missing forbid(unsafe_code)")
        for name, expected_text in EXPECTED_CONFIGS.items():
            if normalized((root / name).read_text()) != normalized(expected_text):
                fault(name, "configuration differs from lint standard v1")
        ts = json.loads((root / "tools/lint/tsconfig.lint.json").read_text())
        if ts != {
            "compilerOptions": EXPECTED_OPTIONS,
            "include": ["../../wasm/js/*.js", "../../wasm/js/*.d.ts"],
        }:
            fault("tools/lint/tsconfig.lint.json", "configuration differs from lint standard v1")
        counts = {}
        for path in files(root):
            if path.suffix not in {
                ".rs",
                ".py",
                ".c",
                ".h",
                ".cpp",
                ".cc",
                ".hpp",
                ".go",
                ".js",
                ".mjs",
                ".ts",
            }:
                continue
            relative = path.relative_to(root).as_posix()
            text = path.read_text()
            if path.suffix == ".rs":
                for attribute in attributes(text):
                    if re.search(r"\ballow\s*\(", attribute):
                        fault(relative, "allow lint attribute is forbidden")
                    for match in re.finditer(r"\bexpect\s*\(([^)]*)\)", attribute, re.DOTALL):
                        if not re.search(r'\breason\s*=\s*"', match[1]):
                            fault(relative, "expect attribute needs a quoted reason")
            if path.suffix == ".py" and re.search(r"\x23\s*noqa\b", text):
                fault(relative, "Python inline suppression is forbidden")
            count = exception_count(text) if path.suffix != ".py" else 0
            if count:
                counts[relative] = count
        baseline = {}
        for line in (root / "tools/lint/baseline.txt").read_text().splitlines():
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            name, count = line.split()
            if name in baseline or int(count) <= 0:
                fault("tools/lint/baseline.txt", "duplicate path or nonpositive count")
            baseline[name] = int(count)
        for name in sorted(counts.keys() | baseline.keys()):
            if counts.get(name, 0) != baseline.get(name, 0):
                fault(name, f"exceptions {counts.get(name, 0)} != baseline {baseline.get(name, 0)}")
        ruff = load_toml(root / "tools/lint/ruff-baseline.toml")
        ignores = ruff.get("lint", {}).get("extend-per-file-ignores", {})
        if ruff != {
            "extend": "ruff.toml",
            "lint": {"extend-per-file-ignores": ignores},
        } or not isinstance(ignores, dict):
            fault("tools/lint/ruff-baseline.toml", "only extend and per-file ignores are permitted")
        pairs = set()
        for name, codes in ignores.items():
            if not isinstance(codes, list) or not codes or len(set(codes)) != len(codes):
                fault("tools/lint/ruff-baseline.toml", "each path needs unique code names")
            for code in codes:
                if not re.fullmatch(r"[A-Z]+[0-9]{3}", code):
                    fault("tools/lint/ruff-baseline.toml", "code prefixes are forbidden")
                pairs.add((name, code))
        if shutil.which("ruff") and pairs != ruff_pairs(root):
            fault(
                "tools/lint/ruff-baseline.toml", "file/code pairs differ from strict Ruff findings"
            )
    except (OSError, ValueError, KeyError, TypeError) as error:
        fault("configuration", str(error))
    if emit:
        for message in faults:
            print(message)
        if not faults:
            print(f"lint standard v1: ok, {sum(counts.values())} baseline exceptions")
    return faults


def self_test():
    """Prove a clean copy passes and independent policy mutations fail."""
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns(*SKIP), symlinks=True)
        if check(root):
            return 1
        mutations = [
            (
                "src/lib.rs",
                lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n",
                "allow attribute",
            ),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
                "weakened pedantic",
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
                "unlisted expect",
            ),
            (
                "src/lib.rs",
                lambda text: text + "\n#[cfg_attr(test, allow(dead_code))]\nfn lint_probe() {}\n",
                "nested allow",
            ),
            (
                "src/lib.rs",
                lambda text: text + "\n#[expect(dead_code)]\nfn lint_probe() {}\n",
                "missing reason",
            ),
        ]
        for name, mutate, label in mutations:
            path = root / name
            original = path.read_text()
            path.write_text(mutate(original))
            faults = check(root, emit=False)
            path.write_text(original)
            if not faults:
                print(f"check_lints: {name}: self-test accepted {label}")
                return 1
        print("lint standard v1: self-test ok")
    return 0


def main():
    """Run the checker or its isolated mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    return self_test() if args.self_test else int(bool(check(ROOT)))


if __name__ == "__main__":
    raise SystemExit(main())
