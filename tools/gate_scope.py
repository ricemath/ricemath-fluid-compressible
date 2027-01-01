"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import shlex
import sys
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|[Ww][Aa][Ss][Mm]", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (
        r"XLL|Excel XLL",
        ("excel-xll/", "xll/"),
        ("excel-xll", "excel_xll", "xll"),
    ),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python", ("python/",), ("python",)),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "python": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|AVX2|NEON|no_std|ARM64|Microcontroller|"
    r"batch benchmark|validation report|(crate|crates\.io) package)\b"
)
# Steps that need the packages of all languages together.
TOGETHER = re.compile(r"\b(every|each|all) (language )?bindings?\b")
NEUTRAL = (
    "CHANGELOG.d/",
    "PROVENANCE.d/",
    "CHANGELOG.md",
    "AGENTS.md",
    "README.md",
    "docs/",
)
DOCUMENT_OWNERS = {
    "docs/validation-report.json": "rust",
    "docs/c-api.md": "capi",
    "docs/guide/numbers-with-an-uncertainty.md": "python",
}
REPOSITORY = (
    "Ada uncertainty coverage check:",
    "Python wheels workflow:",
    "Python lint v1",
    "Python: package name prefix",
)
PART_LOOP = re.compile(
    r"^for part in tools/gate\.d/[^\n]*; do\n.*?^done\n", re.MULTILINE | re.DOTALL
)
STEP = re.compile(r'^step "([^"]*)"')
END = re.compile(r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)")


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None for each other file."""
    if name.startswith("tests/") or name in DOCUMENT_OWNERS:
        return DOCUMENT_OWNERS.get(name, "rust")
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = (
                rf"(docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|"
                rf"tools/gen_{stem}(?:_\w+)?\.\w+)"
            )
            if re.fullmatch(own, name):
                return lang
    if name.startswith(("tools/gate.d/", "tools/language_gaps/", "tools/lint/")):
        owned = {
            lang
            for lang, (_, _, stems) in LANGUAGES.items()
            if any(
                re.search(
                    rf"(?:^|[/_.-]){re.escape(stem)}(?:$|[/_.-])",
                    name.rsplit(".", 1)[0],
                )
                for stem in stems
            )
        }
        if "xll" in owned:
            owned.discard("excel")
        return owned.pop() if len(owned) == 1 else None
    if any(name.startswith(path) if path.endswith("/") else name == path for path in NEUTRAL):
        return ""
    return None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not changed or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    for _ in NEEDS:
        langs |= {lang for lang, uses in NEEDS.items() if langs & set(uses)}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    if title.startswith(REPOSITORY) or title == "C library: release build":
        return None
    if CORE.match(title):
        return "rust"
    if title.startswith(("C library:", "C lint", "parts list and pkg-config")):
        return "capi"
    if title.startswith("JavaScript lint"):
        return "wasm"
    if title.startswith(("Installed Python", "Assistant descriptions:", "guide numbers-with")):
        return "python"
    found = [
        k for k, (words, _, _) in LANGUAGES.items() if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def is_setup(line: str) -> bool:
    """Recognize assignments and directory setup, excluding commands after assignments."""
    try:
        words = shlex.split(line, comments=True)
    except ValueError:
        return False
    if words[:2] == ["mkdir", "-p"]:
        return True
    if words[:1] == ["export"]:
        words = words[1:]
        return all(re.fullmatch(r"[A-Za-z_]\w*(=.*)?", word) for word in words)
    return all(re.fullmatch(r"[A-Za-z_]\w*=.*", word) for word in words)


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and is_setup(lines[at - 1]) and not lines[at - 2].rstrip().endswith("\\"):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE)
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    return bool(use and not (again and again.end() < use.start()))


def gate_parts(text: str) -> list[tuple[str, str]]:
    """Expand task gate parts so their binding steps can also be left out."""
    match = PART_LOOP.search(text)
    if not match:
        return sections(text)
    parts = sections(text[: match.start()])
    for path in sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh")):
        # Preserve the subshell isolation of the merge gate's part loop.
        parts += [("", "(\n:\n"), *sections(path.read_text()), ("", ")\n")]
    return [*parts, *sections(text[match.end() :])]


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    parts = gate_parts(text)
    out = {
        i
        for i, (title, _) in enumerate(parts[:-1])
        if title and (language(title) not in {None, *langs} or TOGETHER.search(title))
    }
    # The setup lines before a step belong to it.
    out |= {
        i
        for i, (title, body) in enumerate(parts)
        if i and not title and i + 1 in out and valid(body)
    }
    # Restore shared setup, never an unrelated language's tests. NEEDS lists test dependencies.
    for i in reversed(range(len(parts))):
        later = "".join(body for k, (_, body) in enumerate(parts) if k > i and k not in out)
        title, body = parts[i]
        if i in out and not title and any(uses(later, name) for name in names(body)):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program,
        *args,
        cwd=ROOT,
        stdin=pipe,
        stdout=pipe,
        stderr=asyncio.subprocess.DEVNULL,
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


@cache
def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def selection_tests(text: str) -> list[str]:
    """Given each scope, check the selected steps, their prerequisites and repository checks."""
    errors = []
    titles = [match[1] for line in text.splitlines() if (match := STEP.match(line))]
    repository = {title for title in titles if language(title) is None}
    for files in (
        ["tests/regression.rs"],
        ["docs/new-page.md"],
        *([folders[0] + "test"] for _, folders, _ in LANGUAGES.values()),
    ):
        langs = kept(files)
        if langs is None:
            errors.append(f"{files}: unexpected whole gate")
            continue
        short, left_out = shorten(text, langs)
        selected = {match[1] for line in short.splitlines() if (match := STEP.match(line))}
        unexpected = {title for title in selected if language(title) not in {None, *langs}}
        if unexpected or not repository <= selected:
            errors.append(f"{files}: unrelated steps {unexpected} or missing repository checks")
        if not valid(short) or not left_out:
            errors.append(f"{files}: invalid or unshortened gate")
        if "for part in tools/gate.d/" in short:
            errors.append(f"{files}: gate parts are not scoped")
    for lang, dependencies in NEEDS.items():
        langs = kept([LANGUAGES[lang][1][0] + "test"])
        if not langs or not {lang, *dependencies} <= langs:
            errors.append(f"{lang}: missing NEEDS")
    return errors


def ownership_tests() -> list[str]:
    """Given a language file or tool, classify it without matching a partial language name."""
    errors = []
    for lang, (_, folders, stems) in LANGUAGES.items():
        stem = stems[0]
        files = (
            folders[0] + "module",
            f"docs/{stem}.md",
            f"tools/{stem}/check.py",
            f"tools/gen_{stem}.py",
            f"tools/gate.d/50-{stem}.sh",
            f"tools/language_gaps/{stem}.txt",
            f"tools/lint/{stem}.toml",
        )
        errors.extend(f"{name}: expected owner {lang}" for name in files if owner(name) != lang)
    return errors


def setup_tests() -> list[str]:
    """When foreign tests are removed, shared setup stays and assignment commands leave."""
    text = """#!/usr/bin/env bash
set -eu
step() { :; }
step "Go: build"
printf 'UNRELATED\\n'
export SHARED=ready
step "PHP package tests"
printf '%s\\n' "$SHARED"
step "Python number forms"
UNUSED=value printf 'UNRELATED\\n'
printf '\\nGATE GREEN\\n'
"""
    short, left_out = shorten(text, {"php"})
    code, output = asyncio.run(_run("bash", text=short))
    if code or output != "ready\n\nGATE GREEN (SCOPED)\n" or len(left_out) != 2:
        return ["shared setup or assignment-command isolation failed"]
    return []


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            (["tests/gate_scope_self_test.rs"], {"rust"}),
            (["src/lib.rs"], None),
            (["capi/src/lib.rs"], None),
            (["unknown/file"], None),
            (["README.md.backup"], None),
            (["AGENTS.md.backup"], None),
            (["README.md", "AGENTS.md", "docs/new-page.md"], set()),
            (["php/a.php", "docs/new-page.md"], {"php"}),
            (["tools/gate.d/50-php.sh"], {"php"}),
            (["tools/gate.d/50-common.sh"], None),
            (["tools/language_gaps/php.txt"], {"php"}),
            (["tools/lint/php.toml"], {"php"}),
            (["tools/language_gaps/php/functions.txt"], {"php"}),
            (["tools/gate.d/50-excel-xll.sh"], {"xll", "excel", "wasm"}),
            (["tools/gate.d/50-php-java.sh"], None),
            (["tools/gate.d/64-language-gate-tools.sh"], None),
            (["tools/language_gaps.txt"], None),
            (["tools/lint/clang-tidy.yaml"], None),
            (["tools/lint/cargo.toml"], None),
            (["tools/gen_php_page.py"], {"php"}),
            (["php/a.php", "unknown/file"], None),
            (["php/a.php", "capi/include/api.h"], None),
            (["docs/php.md"], {"php"}),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
        )
        if kept(files) != want
    ]
    errors += selection_tests(text)
    errors += setup_tests()
    errors += ownership_tests()
    for lang in LANGUAGES:
        langs = kept([LANGUAGES[lang][1][0] + "test"])
        short, left_out = shorten(text, langs or set())
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) == lang for title in left_out):
            errors.append(f"{lang}: its own step is left out")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(GATE.read_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print("\n".join(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
