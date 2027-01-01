"""Write the `_ratio` and `_i64` forms of the C library from docs/number-forms.tsv.

usage, always with `python3 -I tools/gen_capi_forms.py`:
  --write   write capi/src/number_forms.rs, capi/include/ricemath_fluid_compressible_number_forms.h
            and capi/tests/number_forms.rs
  --check   compare these files with what --write gives

Each function of the list with a `ratio` form other than `-` gets `rm_comp_NAME_ratio` (each real
parameter is an `rm_ratio`) and `rm_comp_NAME_i64` (each real parameter is an `int64_t`). A
`rounded` function gives the result of the plain function, with each input rounded one time to
`double`. An `exact` function gives an `rm_ratio`; a result that does not fit in it is an error.
The `_f32` forms are written by capi/src/lib.rs and its modules; this tool only checks their names.
Standard library only.
"""

from __future__ import annotations

import ast
import re
import sys
from contextlib import suppress
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[1]
TSV = ROOT / "docs/number-forms.tsv"
HEADERS = {
    "ricemath_fluid_compressible.h": "",
    "ricemath_fluid_compressible_nozzle_pipeline.h": "nozzle_pipeline::",
    "ricemath_fluid_compressible_pipe_flow.h": "pipe_flow::",
    "ricemath_fluid_compressible_x28.h": "x28::",
}
OUT_RS = ROOT / "capi/src/number_forms.rs"
OUT_H = ROOT / "capi/include/ricemath_fluid_compressible_number_forms.h"
OUT_T = ROOT / "capi/tests/number_forms.rs"
DECL = re.compile(r"int32_t (rm_comp_\w+?)(?:##S)?\(([^;]*?)\)\s*[;\\]")
BIG = 2**53 + 1
BRANCH = {
    "ShockBranch::Weak": 0,
    "ShockBranch::Strong": 1,
    "Regime::Subsonic": 0,
    "Regime::Supersonic": 1,
}


def signatures() -> dict[str, tuple[str, list[tuple[str, str]]]]:
    """Plain C functions: name -> (path prefix in the C library, [(type, name)])."""
    found: dict[str, tuple[str, list[tuple[str, str]]]] = {}
    for header, prefix in HEADERS.items():
        text = (ROOT / "capi/include" / header).read_text()
        for match in DECL.finditer(text):
            name, args = match.group(1), match.group(2)
            if name.endswith("_f32") or name in found:
                continue
            args = re.sub(r"\bT\b", "double", args)
            args = re.sub(r"\bP\b", "double *", args)
            params = []
            for raw in args.split(","):
                kind, _, ident = raw.strip().rpartition(" ")
                kind = kind + ("*" if ident.startswith("*") else "")
                params.append((kind.strip(), ident.lstrip("*")))
            found[name] = (prefix, params)
    return found


def rows() -> list[dict[str, str]]:
    """Read the rows of the list."""
    lines = TSV.read_text().splitlines()
    head = lines[0].split("\t")
    return [
        dict(zip(head, line.split("\t") + [""] * len(head), strict=False)) for line in lines[1:]
    ]


def cname(function: str, sigs: dict) -> str | None:
    """Find the plain C function of a function of the list."""
    for candidate in (f"rm_comp_{function}", f"rm_comp_nozzle_{function}"):
        if candidate in sigs:
            return candidate
    return None


def evaluate(node: ast.AST) -> Fraction:
    """Evaluate an example argument: a decimal literal or + - * / of them."""
    if isinstance(node, ast.Constant):
        return Fraction(str(node.value))
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        return -evaluate(node.operand)
    if isinstance(node, ast.BinOp):
        left, right = evaluate(node.left), evaluate(node.right)
        ops = {ast.Add: left + right, ast.Sub: left - right, ast.Mult: left * right}
        if isinstance(node.op, ast.Div):
            return left / right
        return ops[type(node.op)]
    raise ValueError(ast.dump(node))


def example(text: str) -> list[Fraction | int]:
    """Parse example arguments: a Fraction for a number, an int for a branch or regime."""
    values: list[Fraction | int] = []
    for part in re.split(r",\s*", text.strip()):
        if part in BRANCH:
            values.append(BRANCH[part])
            continue
        source = re.sub(r"_f64\b", "", part)
        source = re.sub(r"(?<=\d)_(?=\d)", "", source)
        values.append(evaluate(ast.parse(source, mode="eval").body))
    return values


def rust_args(
    params: list[tuple[str, str]], form: str, exact: str | None
) -> tuple[list[str], list[str]]:
    """Give the Rust parameter list and the input names of one function."""
    types = {"ratio": "RmRatio", "i64": "i64"}
    args: list[str] = []
    names: list[str] = []
    for kind, ident in params:
        if kind == "double":
            args.append(f"{ident}: {types[form]}")
        elif kind == "int32_t":
            args.append(f"{ident}: i32")
        elif ident == "detail":
            args.append("detail: *mut RmCompErrorDetail")
            continue
        else:
            out_type = (
                "RmRatio"
                if exact
                else kind.replace("*", "").replace("double", "f64").replace("int32_t", "i32")
            )
            args.append(f"{ident}: *mut {out_type}")
        names.append(ident)
    return args, names


def rust_body(
    prefix: str, name: str, params: list[tuple[str, str]], form: str, exact: str | None
) -> list[str]:
    """Give the body lines of one function."""
    if exact:
        calls = [f"pair({i})" if form == "ratio" else i for k, i in params if k == "double"]
        return [f"    exact(out, &NAMES, detail, || {exact}({', '.join(calls)}))"]
    text: list[str] = []
    convert_with = "real" if form == "ratio" else "whole"
    for kind, ident in params:
        if kind == "double":
            text.extend(
                [
                    f"    let Some({ident}) = {convert_with}({ident}) else {{",
                    f'        return refuse("{ident}", &NAMES, detail);',
                    "    };",
                ]
            )
    call = ", ".join(ident for _, ident in params)
    text.extend(
        [
            "    // SAFETY: the caller keeps the contract of the plain function, as above.",
            f"    unsafe {{ super::{prefix}{name}({call}) }}",
        ]
    )
    return text


def rust_fn(
    name: str, prefix: str, params: list[tuple[str, str]], form: str, exact: str | None
) -> str:
    """Write one exported function (`form` is ratio or i64)."""
    args, names = rust_args(params, form, exact)
    joined = ", ".join(f'"{n}"' for n in names)
    title = f"`{name}` with each real input as " + (
        "an `rm_ratio`" if form == "ratio" else "an `int64_t`"
    )
    if exact:
        result = "an `rm_ratio`: the exact result, or an error when it does not fit"
    else:
        result = "the result of the plain function, with each input rounded one time to `double`"
    text = [
        f"/// {title}. It gives {result}.",
        "///",
        (
            "/// An integer that `double` cannot hold (above 2^53) and a ratio with the denominator"
            " 0 give"
        ),
        (
            "/// `RM_COMP_INVALID_INPUT` with the name of the input; nothing is rounded without a"
            " message."
        ),
        "/// # Safety",
        (
            "/// `out` is null, or points to writable memory as the plain function needs (aligned,"
            " exclusive)."
        ),
        (
            "/// `detail` is null, or aligned and valid for a write of one struct, and it does not"
            " overlap another"
        ),
        "/// argument. A thread or task uses its own struct for each call in progress.",
        "#[unsafe(no_mangle)]",
        f'pub unsafe extern "C" fn {name}_{form}({", ".join(args)}) -> i32 {{',
        f"    const NAMES: [&str; {len(names)}] = [{joined}];",
        *rust_body(prefix, name, params, form, exact),
        "}",
    ]
    return "\n".join(text)


def plan() -> list[dict]:
    """Join the rows of the list with the plain C signatures."""
    sigs = signatures()
    items = []
    for row in rows():
        if row["ratio"] == "-" or not row["function"]:
            continue
        name = cname(row["function"], sigs)
        if name is None:
            message = f"{row['function']}: no plain C function"
            raise SystemExit(message)
        prefix, params = sigs[name]
        exact = None
        if row["ratio"] == "exact":
            exact = f"math::{row['module']}::{row['function']}_ratio"
        items.append(
            {
                "row": row,
                "name": name,
                "prefix": prefix,
                "params": params,
                "exact": exact,
            }
        )
    return items


def rust_text(items: list[dict]) -> str:
    """Give the text of capi/src/number_forms.rs."""
    out = [
        "// @generated by tools/gen_capi_forms.py from docs/number-forms.tsv. Do not edit.",
        "//! The `_ratio` and `_i64` forms of the C functions.",
        "use crate::ratio::{RmRatio, exact, pair, real, refuse, whole};",
        "use crate::RmCompErrorDetail;",
        "use ricemath_fluid_compressible as math;",
        "",
    ]
    for item in items:
        for form in ("ratio", "i64"):
            text = rust_fn(item["name"], item["prefix"], item["params"], form, item["exact"])
            out.extend((text, ""))
    return "\n".join(out)


def c_type(kind: str, form: str, *, exact: bool) -> str:
    """Give the C type of a parameter."""
    if kind == "double":
        return "rm_ratio" if form == "ratio" else "int64_t"
    if kind == "double*":
        return "rm_ratio *" if exact else "double *"
    return kind


def header_text(items: list[dict]) -> str:
    """Give the text of the new C header."""
    out = [
        "/* @generated by tools/gen_capi_forms.py from docs/number-forms.tsv. Do not edit.",
        (
            " * C99 number forms. `_ratio`: each real input is an rm_ratio."
            " `_i64`: each real input is an int64_t."
        ),
        (
            " * An integer above 2^53 and a denominator 0 give RM_COMP_INVALID_INPUT."
            " An exact function gives an"
        ),
        (
            " * rm_ratio; a result that does not fit is an error."
            " Codes: ricemath_fluid_compressible.h. */"
        ),
        "#ifndef RICEMATH_FLUID_COMPRESSIBLE_NUMBER_FORMS_H",
        "#define RICEMATH_FLUID_COMPRESSIBLE_NUMBER_FORMS_H",
        '#include "ricemath_fluid_compressible.h"',
        "#ifdef __cplusplus",
        'extern "C" {',
        "#endif",
        "typedef struct rm_ratio {",
        "    int64_t num;",
        "    int64_t den;",
        "} rm_ratio;",
    ]
    for item in items:
        for form in ("ratio", "i64"):
            args = []
            for kind, ident in item["params"]:
                ctype = "rm_comp_error_detail *" if kind == "rm_comp_error_detail*" else kind
                args.append(f"{c_type(ctype, form, exact=bool(item['exact']))} {ident}")
            out.append(f"int32_t {item['name']}_{form}({', '.join(args)});")
    out += ["#ifdef __cplusplus", "}", "#endif", "#endif", ""]
    return "\n".join(out)


def group(digits: str, *, left: bool) -> str:
    """Digits in groups of three, counted from the point (left is the fraction side)."""
    if len(digits) < 5 and not left:
        return digits
    if left:
        return "_".join(digits[i : i + 3] for i in range(0, len(digits), 3))
    head = len(digits) % 3
    parts = ([digits[:head]] if head else []) + [
        digits[i : i + 3] for i in range(head, len(digits), 3)
    ]
    return "_".join(parts)


def whole_literal(n: int) -> str:
    """Write an `i64` literal with groups of digits."""
    sign = "-" if n < 0 else ""
    return f"{sign}{group(str(abs(n)), left=False)}_i64"


def float_literal(x: float) -> str:
    """Write an `f64` literal with groups of digits."""
    text = repr(x) if "e" not in repr(x) else format(x, "f")
    if "." not in text:
        text += ".0"
    whole, _, fraction = text.partition(".")
    if len(fraction) > 5:
        fraction = group(fraction, left=True)
    return f"{group(whole, left=False)}.{fraction}"


def literal(value: Fraction) -> str:
    """Write a Rust pair of two `i64` literals."""
    return f"({whole_literal(value.numerator)}, {whole_literal(value.denominator)})"


SAFE = "    // SAFETY: each output has room for the values of the function; `detail` is null."


def example_args(params: list, values: list) -> dict[str, list[str]]:
    """Give the argument texts of the four calls of one function."""
    lists: dict[str, list[str]] = {"plain": [], "ratio": [], "int": [], "plain_int": []}
    pos = 0
    for kind, _ident in params:
        if kind == "double":
            v = values[pos]
            n = round(v)
            lists["plain"].append(float_literal(float(v)))
            lists["ratio"].append(f"r({literal(Fraction(v))})")
            lists["int"].append(whole_literal(n))
            lists["plain_int"].append(float_literal(float(n)))
            pos += 1
        elif kind == "int32_t":
            for lst in lists.values():
                lst.append(f"{values[pos]}_i32")
            pos += 1
    return lists


def output_decls(outtype: str, init: str) -> list[str]:
    """Declare the outputs of the four calls."""
    if outtype == "i32":
        return [
            "    let mut plain = 0;",
            "    let mut ratio_out = 0;",
            "    let mut int_out = 0;",
            "    let mut plain_int = 0;",
        ]
    return [
        "    let mut plain = [0.0_f64; 6];",
        f"    let mut ratio_out = [{init}; 6];",
        f"    let mut int_out = [{init}; 6];",
        "    let mut plain_int = [0.0_f64; 6];",
    ]


def unsafe_call(var: str, path: str, args: list[str], ptr: str) -> list[str]:
    """Write one unsafe call of a C function."""
    return [
        SAFE,
        f"    let {var} = unsafe {{ {path}({', '.join([*args, ptr, 'detail'])}) }};",
    ]


def compare_lines(item: dict, params: list, values: list, outtype: str) -> list[str]:
    """Write the assertions that compare the forms with the plain function or the ratio."""
    if item["exact"]:
        expected = exact_value(item["row"], params, values)
        num, den = whole_literal(expected.numerator)[:-4], whole_literal(expected.denominator)[:-4]
        lines = [f"    assert_eq!((ratio_out[0].num, ratio_out[0].den), ({num}, {den}));"]
        with suppress(ZeroDivisionError):
            whole = exact_value(
                item["row"],
                params,
                [round(v) if isinstance(v, Fraction) else v for v in values],
            )
            num, den = whole_literal(whole.numerator)[:-4], whole_literal(whole.denominator)[:-4]
            lines.append(f"    assert_eq!((int_out[0].num, int_out[0].den), ({num}, {den}));")
        return lines
    if outtype == "i32":
        return [
            "    assert_eq!(ratio_out, plain);",
            "    assert_eq!(int_out, plain_int);",
        ]
    return [
        "    assert_eq!(ratio_out[0].to_bits(), plain[0].to_bits());",
        "    assert_eq!(int_out[0].to_bits(), plain_int[0].to_bits());",
    ]


def first_real(params: list) -> int:
    """Give the index of the first real parameter."""
    return next(i for i, p in enumerate(params) if p[0] == "double")


def edge_lines(item: dict, lists: dict[str, list[str]], ptr: Callable[[str], str]) -> list[str]:
    """2^53 + 1 on the `_i64` form and a denominator 0 on the `_ratio` form."""
    name = item["name"]
    at = first_real(item["params"])
    big_args = lists["int"].copy()
    big_args[at] = whole_literal(BIG)
    zero_args = lists["ratio"].copy()
    zero_args[at] = "r((1, 0))"
    lines = unsafe_call("big", f"c::number_forms::{name}_i64", big_args, ptr("int_out"))
    if item["exact"]:
        lines += [
            (
                "        // 2^53 + 1 is exact here: a value, or the error of a result that does not"
                " fit."
            ),
            (
                "    assert!(big == RM_COMP_OK ||"
                " [RM_COMP_NO_VALUE, RM_COMP_INVALID_INPUT].contains(&(big % 256)));"
            ),
        ]
    else:
        lines.append("    assert_eq!(big % 256, RM_COMP_INVALID_INPUT);")
    lines += unsafe_call("zero", f"c::number_forms::{name}_ratio", zero_args, ptr("ratio_out"))
    lines.append("    assert_eq!(zero % 256, RM_COMP_INVALID_INPUT);")
    return lines


def f32_lines(item: dict, values: list, outtype: str) -> list[str]:
    """Write the call that gives an error for a value above the range of `f32`."""
    f32_args: list[str] = []
    pos = 0
    for kind, _ident in item["params"]:
        if kind == "double":
            f32_args.append("f32::INFINITY" if not f32_args else "1.0_f32")
            pos += 1
        elif kind == "int32_t":
            f32_args.append(f"{values[pos]}_i32")
            pos += 1
    f32_out = "&raw mut f32_out" if outtype == "i32" else "f32_out.as_mut_ptr()"
    call = f"c::{item['prefix']}{item['name']}_f32"
    joined = ", ".join([*f32_args, f32_out, "detail"])
    return [
        SAFE,
        f"    let wide = unsafe {{ {call}({joined}) }};",
        "    assert_ne!(wide, RM_COMP_OK);",
    ]


def test_item(item: dict) -> list[str]:
    """Write the test of one function."""
    name, prefix, params, exact = (
        item["name"],
        item["prefix"],
        item["params"],
        item["exact"],
    )
    values = example(item["row"]["example"])
    lists = example_args(params, values)
    outtype = "RmRatio" if exact else ("i32" if any(p[0] == "int32_t*" for p in params) else "f64")
    init = "RmRatio { num: 0, den: 1 }" if exact else ("0" if outtype == "i32" else "0.0")
    wide = item["row"]["f32"] != "-"

    def ptr(var: str) -> str:
        return f"&raw mut {var}" if outtype == "i32" else f"{var}.as_mut_ptr()"

    body = ["#[rustfmt::skip]", "#[test]", f"fn {name}_forms() {{"]
    if wide:
        body.append("    let mut f32_out = " + ("0;" if outtype == "i32" else "[0.0_f32; 6];"))
    body.append("    let detail = null_mut();")
    body += output_decls(outtype, init)
    body += unsafe_call("a", f"c::{prefix}{name}", lists["plain"], ptr("plain"))
    body.append("    assert_eq!(a, RM_COMP_OK);")
    body += unsafe_call("b", f"c::number_forms::{name}_ratio", lists["ratio"], ptr("ratio_out"))
    body.append("    assert_eq!(b, RM_COMP_OK);")
    body += unsafe_call("d", f"c::{prefix}{name}", lists["plain_int"], ptr("plain_int"))
    body += unsafe_call("e", f"c::number_forms::{name}_i64", lists["int"], ptr("int_out"))
    body.append("    assert_eq!(d == RM_COMP_OK, e == RM_COMP_OK);")
    body += compare_lines(item, params, values, outtype)
    body += edge_lines(item, lists, ptr)
    if wide:
        body += f32_lines(item, values, outtype)
    body += ["}", ""]
    return body


def test_text(items: list[dict]) -> str:
    """Give the text of capi/tests/number_forms.rs."""
    out = [
        "// @generated by tools/gen_capi_forms.py from docs/number-forms.tsv. Do not edit.",
        (
            "//! One call of each `_ratio` and `_i64` form with the example of the list,"
            " and the edge cases."
        ),
        "use c::ratio::RmRatio;",
        "use c::{RM_COMP_INVALID_INPUT, RM_COMP_NO_VALUE, RM_COMP_OK};",
        "use core::ptr::null_mut;",
        "use ricemath_fluid_compressible_capi as c;",
        "",
        "fn r(pair: (i64, i64)) -> RmRatio {",
        "    RmRatio {",
        "        num: pair.0,",
        "        den: pair.1,",
        "    }",
        "}",
        "",
    ]
    for item in items:
        out.extend(test_item(item))
    return "\n".join(out)


def exact_value(row: dict, params: list, values: list) -> Fraction:
    """Evaluate the formula of a row on the example values."""
    names = [ident for kind, ident in params if kind == "double"]
    env = dict(zip(names, values, strict=False))
    tree = ast.parse(row["formula"], mode="eval").body

    def go(node: ast.AST) -> Fraction:
        if isinstance(node, ast.Name):
            return Fraction(env[node.id])
        if isinstance(node, ast.BinOp):
            left, right = go(node.left), go(node.right)
            if isinstance(node.op, ast.Mult):
                return left * right
            if isinstance(node.op, ast.Div):
                return left / right
            if isinstance(node.op, ast.Add):
                return left + right
            return left - right
        raise ValueError(ast.dump(node))

    return go(tree)


def main(argv: list[str]) -> int:
    """Run the tool with --write or --check."""
    if len(argv) != 2 or argv[1] not in ("--write", "--check"):
        print(__doc__)
        return 2
    items = plan()
    files = {
        OUT_RS: rust_text(items),
        OUT_H: header_text(items),
        OUT_T: test_text(items),
    }
    bad = 0
    for path, text in files.items():
        if argv[1] == "--write":
            path.write_text(text)
        elif not path.exists() or path.read_text() != text:
            print(f"{path.relative_to(ROOT)}: differs from the generator; run --write")
            bad = 1
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv))
