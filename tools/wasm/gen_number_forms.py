"""Generate JavaScript form metadata, declarations and example calls from the number table."""

from __future__ import annotations

import ast
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import gen_capi_forms as c

ROOT = Path(__file__).resolve().parents[2]
JS = ROOT / "wasm/js/compressible.js"
DTS = ROOT / "wasm/js/compressible.d.ts"
TEST = ROOT / "wasm/tests/number_forms.mjs"
GROUPS = {
    "Functions": "",
    "HighSpeedFunctions": "highSpeed",
    "PipeFlowFunctions": "pipeFlow",
    "NozzleFunctions": "nozzle",
    "CompressionFunctions": "compression",
    "PipelineFunctions": "pipeline",
}


def camel(name: str) -> str:
    """Use the existing JavaScript spelling."""
    return re.sub(r"_([a-z])", lambda m: m[1].upper(), name)


def region(text: str, key: str, body: str, prefix: str = "//") -> str:
    """Replace or append one generated region."""
    start, end = (
        f"{prefix} @generated number forms {key}",
        f"{prefix} end number forms {key}",
    )
    block = start + "\n" + body + "\n" + end
    pattern = re.escape(start) + r"[\s\S]*?" + re.escape(end)
    return (
        re.sub(pattern, lambda _: block, text)
        if start in text
        else text + "\n" + block + "\n"
    )


def expression(node: ast.AST, names: list[str]) -> str:
    """Translate the exact formula into rational operations, without floating arithmetic."""
    if isinstance(node, ast.Name):
        return f"a[{names.index(node.id)}]"
    if isinstance(node, ast.BinOp):
        op = {ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.Div: "div"}[
            type(node.op)
        ]
        left, right = expression(node.left, names), expression(node.right, names)
        return f'rationalOp("{op}", {left}, {right})'
    raise ValueError(ast.dump(node))


def module_group(module: str) -> str:
    """Select the existing JavaScript namespace for a table module."""
    if module in {"conical", "reflection", "shock_polar", "vibrational"}:
        return "highSpeed"
    return {
        "nozzle": "nozzle",
        "compression": "compression",
        "pipe_flow": "pipeFlow",
        "pipeline": "pipeline",
    }.get(module, "")


def exact_parameters(
    fn: str, sigs: dict[str, tuple[str, list[tuple[str, str]]]]
) -> list[tuple[str, str]]:
    """Require a C signature before translating an exact formula or example."""
    name = c.cname(fn, sigs)
    if name is None:
        message = f"No C binding for exact form: {fn}"
        raise ValueError(message)
    return sigs[name][1]


def example_case(
    row: dict[str, str],
    group: str,
    member: str,
    indices: list[int],
    sigs: dict[str, tuple[str, list[tuple[str, str]]]],
) -> str:
    """Render one example with plain and rational arguments and its exact result."""
        values = c.example(row["example"])
        example = [
            f"{v.numerator}/{v.denominator}"
            if hasattr(v, "numerator") and i in indices
            else str(v)
            for i, v in enumerate(values)
        ]
        ratios = [
            f"{{num: {v.numerator}n, den: {v.denominator}n}}"
            if i in indices
            else str(v)
            for i, v in enumerate(values)
        ]
        want = "null"
        if row["ratio"] == "exact":
            value = c.exact_value(row, exact_parameters(row["function"], sigs), values)
            want = f"{{num: {value.numerator}n, den: {value.denominator}n}}"
        return (
            f"  [{json.dumps(group)}, {json.dumps(member)}, [{', '.join(example)}], "
            f"[{', '.join(ratios)}], {json.dumps(indices)}, "
            f"{json.dumps(row['ratio'])}, {want}],"
        )


def row_forms(
    row: dict[str, str],
    group: str,
    interface: str,
    body: str,
    sigs: dict[str, tuple[str, list[tuple[str, str]]]],
) -> tuple[str, list[str], str | None]:
    """Render the metadata, declarations and optional example of one table row."""
    fn = row["function"]
    declarations = []
    member = camel(
        fn.removeprefix("nozzle_")
        if group == "nozzle"
        else fn.removeprefix("pipeline_")
        if group == "pipeline"
        else fn
    )
    found = re.search(
        rf"^  {member}(?:\(([^\n]*?)\):|: \(([^\n]*?)\) =>)\s*([\s\S]*?);$",
        body,
        re.MULTILINE,
    )
    if not found:
        message = f"No binding: {fn} ({interface}.{member})"
        raise ValueError(message)
    params, result = found[1] or found[2], " ".join(found[3].split())
    args = params.split(", ") if params else []
    indices = [i for i, arg in enumerate(args) if arg.endswith(": number")]
    exact = "null"
    if row["ratio"] == "exact":
        names = [n for k, n in exact_parameters(fn, sigs) if k == "double"]
        exact = "(a) => " + expression(
            ast.parse(row["formula"], mode="eval").body, names
        )
    metadata = (
        f"  [{json.dumps(group)}, {json.dumps(member)}, {len(args)}, "
        f"{json.dumps(indices)}, {json.dumps(row['ratio'])}, {exact}],"
    )
    declarations.append(f"  {member}F32({params}): {result};")
    if row["ratio"] != "-":
        ratio_params = params.replace(": number", ": RatioInput")
        declarations.append(
            f"  {member}Ratio({ratio_params}): "
            f"{'Ratio' if row['ratio'] == 'exact' else result};"
        )
    case = example_case(row, group, member, indices, sigs) if row["example"] else None
    return metadata, declarations, case


def outputs() -> dict[Path, str]:
    """Make all additions from the table and existing declaration signatures."""
    dts, js, test = DTS.read_text(), JS.read_text(), TEST.read_text()
    rows = c.rows()
    metadata, cases = [], []
    sigs = c.signatures()
    for interface, group in GROUPS.items():
        match = re.search(
            rf"export interface {interface} \{{\n([\s\S]*?)^\}}", dts, re.MULTILINE
        )
        if not match:
            raise ValueError(interface)
        body = re.sub(
            r"// @generated number forms[\s\S]*?// end number forms[^\n]*\n?",
            "",
            match[1],
        )
        declarations = []
        for row in rows:
            if group != module_group(row["module"]) or row["f32"] == "-":
                continue
            metadata_row, forms, case = row_forms(row, group, interface, body, sigs)
            metadata.append(metadata_row)
            declarations.extend(forms)
            if case is not None:
                cases.append(case)
        replacement = region(body.rstrip() + "\n", interface, "\n".join(declarations))
        dts = dts[: match.start(1)] + replacement + dts[match.end(1) :]
    js = region(
        js,
        "metadata",
        "/** @type {[string, string, number, number[], string, ((a: any[]) => any) | null][]} */\n"
        "const NUMBER_FORMS = [\n" + "\n".join(metadata) + "\n];",
    )
    test = region(test, "examples", "const examples = [\n" + "\n".join(cases) + "\n];")
    banner = (
        "// @generated number-form regions: tools/wasm/gen_number_forms.py; "
        "other code is maintained by hand.\n"
    )
    return {
        p: text if text.startswith(banner) else banner + text
        for p, text in {JS: js, DTS: dts, TEST: test}.items()
    }


def main() -> None:
    """Write generated regions or check that they are current."""
    if sys.argv[1:] not in (["--write"], ["--check"]):
        message = "use --write or --check"
        raise SystemExit(message)
    for path, text in outputs().items():
        if sys.argv[1] == "--write":
            path.write_text(text)
        elif path.read_text() != text:
            message = f"stale: {path.relative_to(ROOT)}"
            raise SystemExit(message)
    print("wasm number forms: good")


if __name__ == "__main__":
    main()
