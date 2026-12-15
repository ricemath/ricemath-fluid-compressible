"""Enforce lint standard v1 and its counted exception baseline."""

import argparse
import asyncio
import json
import os
import re
import shutil
import tempfile
import tomllib
from collections.abc import Callable, Iterator
from pathlib import Path

EXPECTED_RUST = (
    "[workspace.lints.rust]\n"
    'rust_2018_idioms = { level = "deny", priority = -1 }\n'
    'missing_docs = "deny"\n'
    'missing_debug_implementations = "deny"\n'
    'unreachable_pub = "deny"\n'
    'trivial_casts = "deny"\n'
    'trivial_numeric_casts = "deny"\n'
    'unused_qualifications = "deny"\n'
    'unsafe_op_in_unsafe_fn = "deny"\n'
)
EXPECTED_CLIPPY = (
    "[workspace.lints.clippy]\n"
    'all = { level = "deny", priority = -1 }\n'
    'pedantic = { level = "deny", priority = -1 }\n'
    'many_single_char_names = "allow"\n'
    'allow_attributes = "deny"\n'
    'allow_attributes_without_reason = "deny"\n'
    'cognitive_complexity = "deny"\n'
    'dbg_macro = "deny"\n'
    'expect_used = "deny"\n'
    'float_cmp_const = "deny"\n'
    'indexing_slicing = "deny"\n'
    'lossy_float_literal = "deny"\n'
    'multiple_unsafe_ops_per_block = "deny"\n'
    'panic = "deny"\n'
    'print_stderr = "deny"\n'
    'print_stdout = "deny"\n'
    'std_instead_of_core = "deny"\n'
    'todo = "deny"\n'
    'undocumented_unsafe_blocks = "deny"\n'
    'unimplemented = "deny"\n'
    'unreachable = "deny"\n'
    'unwrap_used = "deny"\n'
)
EXPECTED_CONFIGS = {
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "P'
        'LR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability"
        "-*,readability-*,-bugprone-easily-swappable-parameters,-readability-iden"
        "tifier-length,-readability-magic-numbers,-readability-math-missing-paren"
        "theses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyz"
        "er-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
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


def files(root: Path) -> Iterator[Path]:
    """Walk source paths without build outputs or session metadata."""
    for directory, dirs, names in os.walk(root):
        dirs[:] = sorted(name for name in dirs if name not in SKIP)
        for name in sorted(names):
            path = Path(directory) / name
            if not path.is_symlink():
                yield path


def normalized(text: str) -> list[str]:
    """Ignore blank lines and full-line comments in fixed configurations."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def load_toml(path: Path) -> dict[str, object]:
    """Read standard-library TOML."""
    return tomllib.loads(path.read_text())


def attributes(text: str) -> Iterator[str]:
    """Extract balanced Rust attributes, skipping comments and string contents."""
    # Consume strings as tokens so examples of attributes in strings are not policy sites.
    tokens = re.compile(
        r'//[^\n]*|/\*.*?\*/|r(#{0,255})".*?"\1|"(?:\\.|[^"\\])*"'
        r"|'(?:\\.|[^'\\])'|#!?\s*\[|[\[\]]",
        re.DOTALL,
    )
    start = None
    depth = 0
    comments = []
    for match in tokens.finditer(text):
        lexeme = match[0]
        if lexeme.startswith(("//", "/*")):
            if depth:
                comments.append((match.start(), match.end()))
        elif lexeme.startswith("#"):
            if depth:
                depth += 1
            else:
                start = match.end()
                depth = 1
                comments = []
        elif depth and lexeme in {"[", "]"}:
            depth += 1 if lexeme == "[" else -1
            if depth == 0:
                end = match.start()
                parts = []
                for left, right in comments:
                    parts.append(text[start:left])
                    parts.append(" ")
                    start = right
                parts.append(text[start:end])
                yield "".join(parts)


def lint_calls(attribute: str) -> Iterator[tuple[str, str]]:
    """Find lint calls while consuming quoted reasons as single tokens."""
    pattern = r'"(?:\\.|[^"\\])*"|\b(?P<kind>allow|expect)\s*\((?P<body>[^)]*)\)'
    for match in re.finditer(pattern, attribute, re.DOTALL):
        if match["kind"]:
            yield match["kind"], match["body"]


def exception_count(text: str) -> int:
    """Count individual Rust lint names and foreign suppression markers."""
    count = len(re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", text))
    for attribute in attributes(text):
        for kind, body in lint_calls(attribute):
            if kind == "expect":
                names = re.split(r"\breason\s*=", body, maxsplit=1)[0]
                count += len([name for name in names.split(",") if name.strip()])
    return count


async def ruff_output(root: Path, paths: list[str]) -> bytes:
    """Run resolved Ruff without a shell, with repository paths after the option delimiter."""
    executable = shutil.which("ruff")
    if executable is None:
        message = "ruff executable not found"
        raise FileNotFoundError(message)
    process = await asyncio.create_subprocess_exec(
        executable,
        "check",
        "--config",
        "tools/lint/ruff.toml",
        "--output-format",
        "json",
        "--",
        *paths,
        cwd=root,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    output, error = await process.communicate()
    if process.returncode not in {0, 1}:
        raise ValueError(error.decode().strip())
    return output


def ruff_pairs(root: Path) -> set[tuple[str, str]]:
    """Return the actual legacy file/code pairs from strict Ruff."""
    paths = [
        str(path.relative_to(root))
        for path in files(root)
        if path.suffix == ".py" and path.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    if not paths:
        return set()
    output = asyncio.run(ruff_output(root, paths))

    return {
        (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
        for item in json.loads(output)
    }


def check_rust_settings(root: Path, fault: Callable[[str, str], None]) -> None:
    """Check Rust lint tables, inheritance, and the unsafe prohibition."""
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
    source = (root / "src/lib.rs").read_text()
    for rule in (
        '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
        '#![cfg_attr(feature = "simd", deny(unsafe_code))]',
    ):
        if rule not in source:
            fault("src/lib.rs", f"missing {rule}")


def check_fixed_configs(root: Path, fault: Callable[[str, str], None]) -> None:
    """Check fixed lint tool configurations."""
    for name, expected_text in EXPECTED_CONFIGS.items():
        if normalized((root / name).read_text()) != normalized(expected_text):
            fault(name, "configuration differs from lint standard v1")
    ts = json.loads((root / "tools/lint/tsconfig.lint.json").read_text())
    if ts != {
        "compilerOptions": EXPECTED_OPTIONS,
        "include": ["../../wasm/js/*.js", "../../wasm/js/*.d.ts"],
    }:
        fault("tools/lint/tsconfig.lint.json", "configuration differs from lint standard v1")


def source_counts(root: Path, fault: Callable[[str, str], None]) -> dict[str, int]:
    """Collect exception counts and report invalid suppression forms."""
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
                for kind, body in lint_calls(attribute):
                    if kind == "allow":
                        fault(relative, "allow lint attribute is forbidden")
                    elif not re.search(r'\breason\s*=\s*"', body):
                        fault(relative, "expect attribute needs a quoted reason")
        if path.suffix == ".py" and re.search(r"\x23\s*noqa\b", text):
            fault(relative, "Python inline suppression is forbidden")
        count = exception_count(text) if path.suffix != ".py" else 0
        if count:
            counts[relative] = count
    return counts


def check_exception_baseline(
    root: Path, counts: dict[str, int], fault: Callable[[str, str], None]
) -> None:
    """Compare source exception counts with the exact baseline."""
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


def check_ruff_baseline(root: Path, fault: Callable[[str, str], None]) -> None:
    """Check exact Ruff file and code pairs."""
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
            if not re.fullmatch(r"[A-Z]+[0-9]{3,4}", code):
                fault("tools/lint/ruff-baseline.toml", "code prefixes are forbidden")
            pairs.add((name, code))
    if shutil.which("ruff") and pairs != ruff_pairs(root):
        fault(
            "tools/lint/ruff-baseline.toml", "file/code pairs differ from strict Ruff findings"
        )


def check(root: Path, *, emit: bool = True) -> list[str]:
    """Check fixed settings and exact baselines; return all faults."""
    faults = []
    counts = {}

    def fault(path: str, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    try:
        check_rust_settings(root, fault)
        check_fixed_configs(root, fault)
        counts = source_counts(root, fault)
        check_exception_baseline(root, counts, fault)
        check_ruff_baseline(root, fault)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        fault("configuration", str(error))
    if emit:
        for message in faults:
            print(message)
        if not faults:
            print(f"lint standard v1: ok, {sum(counts.values())} baseline exceptions")
    return faults


def self_test() -> int:
    """Prove a clean copy passes and independent policy mutations fail."""
    examples = [
        ('let text = "#[allow(dead_code)]";', []),
        ("/* #[allow(dead_code)] */", []),
        (
            '#[expect(dead_code, reason = "http://example.test/allow(x)")]',
            ['expect(dead_code, reason = "http://example.test/allow(x)")'],
        ),
    ]
    for source, expected in examples:
        if list(attributes(source)) != expected:
            print("check_lints: self-test: attribute tokenization failed")
            return 1
    if next(lint_calls('expect(dead_code, reason = "allow(x)")'))[0] != "expect":
        print("check_lints: self-test: quoted reason treated as a lint")
        return 1
    if exception_count('#[expect(dead_code, clippy::panic, reason = "x")]') != 2:
        print("check_lints: self-test: lint names must be counted individually")
        return 1
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns(*SKIP), symlinks=True)
        if check(root):
            return 1
        mutations = [
            (
                "src/lib.rs",
                lambda text: text.replace("forbid(unsafe_code)", "deny(unsafe_code)"),
                "missing default unsafe forbid",
            ),
            (
                "src/lib.rs",
                lambda text: text.replace("deny(unsafe_code)", "warn(unsafe_code)"),
                "missing SIMD unsafe deny",
            ),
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
            (
                "src/lib.rs",
                lambda text: text + "\n// NOLINTNEXTLINE(clang-diagnostic-unused)\n",
                "unlisted foreign suppression",
            ),
            (
                "tools/lint/baseline.txt",
                lambda text: text + "src/rayleigh_inverse.rs 1\n",
                "stale baseline entry",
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


def main() -> int:
    """Run the checker or its isolated mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    return self_test() if args.self_test else int(bool(check(ROOT)))


if __name__ == "__main__":
    raise SystemExit(main())
