# Copyright (c) 2026 Kevin J. Rice
"""Offline wheel builder of `pyrmathfluidcompressible` with the layout that maturin makes.

The gate uses this script only when maturin is not installed (the gate runs offline and the
build boxes have no maturin). It reads `python/pyproject.toml` (name, version, Python
requirement), takes the compiled pyo3 module and the C library that cargo built, and writes
`<name>-<version>-cp311-abi3-<platform>.whl` with:

- `pyrmathfluidcompressible/*.py`, `*.pyi`, `py.typed` (the ctypes layer),
- `pyrmathfluidcompressible/_native_pyo3.abi3.so` (the pyo3 module),
- `pyrmathfluidcompressible/_lib/<C library>` (the library of the ctypes layer),
- `<name>-<version>.dist-info/` with METADATA, WHEEL, the licenses and RECORD.

Usage: build_wheel.py <pyo3 cdylib> <C library> <output directory>
"""

import base64
import hashlib
import sys
import sysconfig
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PYTHON = ROOT / "python"
PACKAGE = "pyrmathfluidcompressible"
TAG = "cp311-abi3"


def platform_tag() -> str:
    """Platform tag of this interpreter, for example `linux_x86_64`."""
    return sysconfig.get_platform().replace("-", "_").replace(".", "_")


def record_line(name: str, data: bytes) -> str:
    """One RECORD line: path, urlsafe base64 sha256 without padding, size."""
    digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
    return f"{name},sha256={digest},{len(data)}"


def metadata(project: dict) -> str:
    """METADATA (core metadata 2.4) from the [project] table."""
    lines = [
        "Metadata-Version: 2.4",
        f"Name: {project['name']}",
        f"Version: {project['version']}",
        f"Summary: {project['description']}",
        f"License-Expression: {project['license']}",
        f"Requires-Python: {project['requires-python']}",
    ]
    lines += [f"Classifier: {c}" for c in project.get("classifiers", [])]
    lines += [f"License-File: {f}" for f in project.get("license-files", [])]
    lines.append("Description-Content-Type: text/markdown")
    readme = (PYTHON / project["readme"]).read_text(encoding="utf-8")
    return "\n".join(lines) + "\n\n" + readme


def main(argv: list[str]) -> int:
    """Write the wheel; print its path."""
    if len(argv) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    native, library, out = Path(argv[1]), Path(argv[2]), Path(argv[3])
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    name, version = project["name"], project["version"]
    info = f"{name}-{version}.dist-info"
    source = PYTHON / PACKAGE
    files: list[tuple[str, bytes]] = [
        (f"{PACKAGE}/{path.name}", path.read_bytes())
        for path in sorted(source.iterdir())
        if path.is_file()
        and (path.suffix in {".py", ".pyi"} or path.name in {"py.typed", "assistant.json"})
    ]
    suffix = ".pyd" if sys.platform == "win32" else ".abi3.so"
    files.append((f"{PACKAGE}/_native_pyo3{suffix}", native.read_bytes()))
    files.append((f"{PACKAGE}/_lib/{library.name}", library.read_bytes()))
    files.append((f"{info}/METADATA", metadata(project).encode()))
    wheel = (
        "Wheel-Version: 1.0\n"
        "Generator: tools/python/build_wheel.py\n"
        "Root-Is-Purelib: false\n"
        f"Tag: {TAG}-{platform_tag()}\n"
    )
    files.append((f"{info}/WHEEL", wheel.encode()))
    files.extend(
        (f"{info}/licenses/{name}", (PYTHON / name).read_bytes())
        for name in project.get("license-files", [])
    )
    record = [record_line(n, d) for n, d in files] + [f"{info}/RECORD,,"]
    files.append((f"{info}/RECORD", ("\n".join(record) + "\n").encode()))
    out.mkdir(parents=True, exist_ok=True)
    target = out / f"{name}-{version}-{TAG}-{platform_tag()}.whl"
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
        for file_name, data in files:
            entry = zipfile.ZipInfo(file_name, date_time=(1980, 1, 1, 0, 0, 0))
            executable = file_name.endswith((".so", ".pyd", ".dylib", ".dll"))
            entry.external_attr = (0o755 if executable else 0o644) << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(entry, data)
    print(target)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
