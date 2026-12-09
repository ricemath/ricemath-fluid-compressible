"""Check the action pins in .github/workflows/*.yml.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not
exist (aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b), or when a `uses: owner/repo@<ref>`
line has a ref that is not 40 lowercase hexadecimal characters. Standard library only,
no network. Run with --self-test to check the three self-test cases.
"""

import pathlib
import re
import sys

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s@#]+)@(\S+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def pin_errors(name: str, text: str) -> list[str]:
    """Return one error per bad pin, naming the file and line."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            errors.append(
                f"{name}:{number}: pins {BAD_PYPI_PIN}, "
                "which does not exist in pypa/gh-action-pypi-publish"
            )
            continue
        found = USES.match(line)
        if found and not SHA.match(found.group(2)):
            errors.append(
                f"{name}:{number}: {found.group(1)} is pinned to "
                f"{found.group(2)}, not a 40-character lowercase sha"
            )
    return errors


def self_test() -> None:
    """Check the bad pin, the short sha and the correct file, or raise AssertionError."""
    sha = "11bd71901bbe5b1630ceea73d27597364c9af683"
    good = f"jobs:\n  a:\n    steps:\n      - uses: actions/checkout@{sha} # v4.2.2\n"
    bad_pypi = good + f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short = good + "      - uses: actions/checkout@11bd719 # v4.2.2\n"
    if pin_errors("good.yml", good):
        problem = "correct workflow rejected"
        raise AssertionError(problem)
    if not pin_errors("bad.yml", bad_pypi):
        problem = "bad pypi pin accepted"
        raise AssertionError(problem)
    if not pin_errors("short.yml", short):
        problem = "short sha accepted"
        raise AssertionError(problem)


def main() -> int:
    """Run the self-test with --self-test, otherwise check every workflow file."""
    if "--self-test" in sys.argv:
        try:
            self_test()
        except AssertionError as error:
            message = f"action pins self-test: {error}"
            raise SystemExit(message) from error
        print("action pins self-test: bad pin, short sha and correct file")
        return 0
    errors = []
    for path in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
        errors.extend(pin_errors(str(path), path.read_text(encoding="utf-8")))
    if errors:
        message = "action pins: " + "; ".join(errors)
        raise SystemExit(message)
    print("action pins: every uses: line is a 40-character sha; no bad pypi pin")
    return 0


if __name__ == "__main__":
    sys.exit(main())
