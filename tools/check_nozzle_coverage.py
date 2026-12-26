"""Coverage check: every nozzle function of the C header exists in ada/ and in wasm/js/.

Usage: python3 -I tools/check_nozzle_coverage.py [--header FILE] [--ada DIR] [--js DIR]
       [--self-test]
Prints the missing names (C names without the rm_comp_ prefix) of each folder and exits 1 when
one is missing. The _f32 form counts with its f64 form. Standard library only.
"""

import argparse
import re
import sys
import tempfile
from pathlib import Path

HEADER = "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h"
C_NAME = re.compile(r"\brm_comp_((?:nozzle_[a-z0-9_]+|pipeline_flow_all))\s*\(")


def c_names(header: Path) -> set[str]:
    """Return the nozzle function names of the header, without the _f32 suffix."""
    text = re.sub(r"/\*.*?\*/", " ", header.read_text(), flags=re.DOTALL)
    return {n.removesuffix("_f32") for n in C_NAME.findall(text)}


def camel(name: str) -> str:
    """Return the camelCase form of a snake_case name."""
    parts = name.split("_")
    return parts[0] + "".join(p.title() for p in parts[1:])


def ada_candidates(name: str) -> set[str]:
    """Ada names that count for a C name (no Nozzle_ prefix, except in three names)."""
    base = name.removeprefix("nozzle_")
    return {n.lower() for n in (name.title(), base.title(), name.title() + "_Of")}


def ada_names(ada_dir: Path) -> set[str]:
    """Return the lower-case function names declared in the Ada specs."""
    out = set()
    for path in sorted(ada_dir.rglob("*.ads")):
        text = re.sub(r"--[^\n]*", "", path.read_text())
        out |= {
            m.lower()
            for m in re.findall(r"\bfunction\s+([A-Za-z][A-Za-z0-9_]*)", text, re.IGNORECASE)
        }
    return out


def js_candidates(name: str) -> str:
    """Return the JavaScript name that counts for a C name."""
    return "flowAll" if name == "pipeline_flow_all" else camel(name.removeprefix("nozzle_"))


def missing_ada(names: set[str], ada_dir: Path) -> list[str]:
    """Return the C names that have no Ada function."""
    have = ada_names(ada_dir)
    return sorted(n for n in names if not ada_candidates(n) & have)


def missing_js(names: set[str], js_dir: Path) -> list[str]:
    """Return the C names that have no JavaScript entry and type."""
    code = (js_dir / "compressible.js").read_text()
    types = (js_dir / "compressible.d.ts").read_text()
    out = []
    for n in sorted(names):
        name = re.escape(js_candidates(n))
        if not (re.search(rf'"{name}"|\b{name}:', code) and re.search(rf"\b{name}:", types)):
            out.append(n)
    return out


def self_test() -> int:
    """Test that a removed function is reported in each folder."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "h.h").write_text(
            "int32_t rm_comp_nozzle_thrust(double a);\n"
            "int32_t rm_comp_nozzle_thrust_f32(float a);\n"
            "int32_t rm_comp_pipeline_flow_all(int a);\n/* rm_comp_nozzle_hidden( */\n"
        )
        names = c_names(root / "h.h")
        assert names == {"nozzle_thrust", "pipeline_flow_all"}, names
        (root / "a.ads").write_text(
            "function Thrust (A : Real) return R;\n-- function Pipeline_Flow_All\n"
        )
        assert missing_ada(names, root) == ["pipeline_flow_all"]
        (root / "a.ads").write_text(
            "function Thrust (A : Real) return R;\nfunction Pipeline_Flow_All (I : T) return R;\n"
        )
        assert not missing_ada(names, root)
        (root / "compressible.js").write_text('["thrust", 1] ["flowAll"]')
        (root / "compressible.d.ts").write_text("thrust: 1;")
        assert missing_js(names, root) == ["pipeline_flow_all"]
        (root / "compressible.d.ts").write_text("thrust: 1; flowAll: 2;")
        assert not missing_js(names, root)
    print("check_nozzle_coverage: self-test ok")
    return 0


def main() -> int:
    """Run the coverage check."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--header", default=HEADER)
    ap.add_argument("--ada", default="ada/src")
    ap.add_argument("--js", default="wasm/js")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    names = c_names(Path(args.header))
    if not names:
        print("no nozzle function found in the header")
        return 1
    bad = False
    for label, found in (
        ("ada", missing_ada(names, Path(args.ada))),
        ("wasm/js", missing_js(names, Path(args.js))),
    ):
        if found:
            bad = True
            print(f"{label}: missing " + ", ".join(found))
    if not bad:
        print(f"check_nozzle_coverage: ok ({len(names)} functions in ada and in wasm/js)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
