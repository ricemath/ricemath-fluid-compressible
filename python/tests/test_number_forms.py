# Copyright (c) 2027 Kevin J. Rice
"""Given Python numbers, when dispatched, then the registered form is used."""

import csv
import importlib
import struct
import subprocess
import sys
from pathlib import Path

from pyrmathfluidcompressible._number_specs import SPECS

from fractions import Fraction

import pytest
from pyrmathfluidcompressible import isentropic_temperature_ratio
from pyrmathfluidcompressible import nozzle_pipeline as nozzle


def test_exact_result_and_large_integer():
    """Given exact inputs, when multiplied, then no integer bits are lost."""
    assert nozzle.compression_power(2**53 + 1, 1) == Fraction(2**53 + 1)
    assert isinstance(nozzle.compression_power(3, Fraction(1, 2)), Fraction)


def test_rounded_large_integer():
    """Given an unrepresentable integer, when rounded, then it is refused."""
    with pytest.raises(ValueError, match="exactly"):
        isentropic_temperature_ratio(2, 2**53 + 1)


ROOT = Path(__file__).resolve().parents[2]


def _examples():
    # Use the standard-library parser already used by the C generator, without loading native code.
    spec = importlib.util.spec_from_file_location(
        "capi_forms", ROOT / "tools/gen_capi_forms.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    sigs = module.signatures()
    return {
        module.cname(row["function"], sigs).removeprefix("rm_comp_"): module.example(
            row["example"]
        )
        for row in module.rows()
        if row["example"]
        and module.cname(row["function"], sigs) is not None
        and row["module"] != "pipeline"
    }


def _owner(group):
    return importlib.import_module(
        "pyrmathfluidcompressible" + ("." + group if group else "")
    )


def _outcome(function, args):
    try:
        result = function(*args)
    except (ValueError, ArithmeticError) as error:
        return ("error", type(error).__name__)
    if isinstance(result, float):
        return struct.pack("d", result)
    if isinstance(result, tuple):
        return tuple(struct.pack("d", x) if isinstance(x, float) else x for x in result)
    return result


def test_register_coverage():
    """Given every registered form, when checked, then Python carries it or documents why."""
    page = (ROOT / "python/README.md").read_text()
    with (ROOT / "docs/number-forms.tsv").open() as source:
        for row in csv.DictReader(source, delimiter="\t"):
            name = row["function"]
            if row["module"] == "nozzle" and not name.startswith("nozzle_"):
                name = "nozzle_" + name
            if row["f64"] == "-":
                assert name in page
            elif row["module"] == "pipeline":
                assert name in page and "structure" in page
            else:
                assert name in SPECS, name
                group, _, f32, ratio, integer = SPECS[name]
                assert (f32, ratio, integer) == (
                    row["f32"],
                    row["ratio"],
                    row["integer"],
                )
                owner = _owner(group)
                assert callable(getattr(owner, name))
                if f32 != "-":
                    assert callable(getattr(owner, name + "_f32"))
                if ratio == "-":
                    assert name in page


def test_each_ratio_and_integer_example():
    """Given each list example, when dispatched, then ratio and integer match their plain call."""
    examples = _examples()
    for name, (group, params, _, ratio, _) in SPECS.items():
        if ratio == "-":
            continue
        function = getattr(_owner(group), name)
        exact_args = examples[name]
        plain = [
            float(x) if real else x
            for x, (_, real) in zip(exact_args, params, strict=True)
        ]
        if ratio == "exact":
            result = function(*exact_args)
            assert isinstance(result, Fraction), name
            if name == "compression_power":
                expected = exact_args[0] * exact_args[1]
            elif name == "compression_power_mass":
                expected = exact_args[0] * exact_args[2] / exact_args[1]
            else:
                expected = exact_args[0] * exact_args[1] * exact_args[3] / exact_args[2]
            assert result == expected, name
        else:
            assert _outcome(function, exact_args) == _outcome(function, plain), name
        integers = [
            round(x) if real else x
            for x, (_, real) in zip(exact_args, params, strict=True)
        ]
        floats = [
            float(x) if real else x
            for x, (_, real) in zip(integers, params, strict=True)
        ]
        if ratio != "exact":
            assert _outcome(function, integers) == _outcome(function, floats), name
        else:
            try:
                expected = Fraction(function(*floats))
            except (ValueError, ArithmeticError):
                with pytest.raises((ValueError, ArithmeticError)):
                    function(*integers)
            else:
                exact = [Fraction(value) for value in integers]
                if name == "compression_power":
                    expected = exact[0] * exact[1]
                elif name == "compression_power_mass":
                    expected = exact[0] * exact[2] / exact[1]
                else:
                    expected = exact[0] * exact[1] * exact[3] / exact[2]
                assert function(*integers) == expected, name


def test_each_float32_example():
    """Given every f32 example, when numpy scalars select it, then its bits match the explicit form."""
    import numpy as np

    for name, args in _examples().items():
        group, params, _, _, _ = SPECS[name]
        owner = _owner(group)
        converted = [
            np.float32(float(x)) if real else x
            for x, (_, real) in zip(args, params, strict=True)
        ]
        assert _outcome(getattr(owner, name), converted) == _outcome(
            getattr(owner, name + "_f32"), converted
        ), name


def test_large_integer_for_every_rounded_form():
    """Given 2^53+1, when any rounded form sees it, then an error precedes a computation."""
    for name, args in _examples().items():
        group, params, _, ratio, _ = SPECS[name]
        if ratio != "rounded":
            continue
        index = next(i for i, (_, real) in enumerate(params) if real)
        for mixed in (False, True):
            values = [
                float(x) if mixed and real else x
                for x, (_, real) in zip(args, params, strict=True)
            ]
            values[index] = 2**53 + 1
            with pytest.raises(ValueError, match="exactly"):
                getattr(_owner(group), name)(*values)


def test_invalid_denominator_bool_and_f32_range():
    """Given invalid numeric inputs, when called, then no silent conversion occurs."""
    with pytest.raises(ZeroDivisionError):
        nozzle.compression_power(1, Fraction(1, 0))
    for value in (True, False):
        with pytest.raises(TypeError, match="bool"):
            isentropic_temperature_ratio(1.4, value)
    with pytest.raises((ValueError, ArithmeticError)):
        _owner("").isentropic_temperature_ratio_f32(1.4, 1e40)
    with pytest.raises(OverflowError):
        nozzle.compression_power(Fraction(1, 2**64), 1)


def test_import_does_not_load_numpy():
    """Given a fresh interpreter, when the package imports, then numpy stays unloaded."""
    subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathfluidcompressible; "
            "assert 'numpy' not in sys.modules",
        ],
        check=True,
        timeout=10,
    )


def test_plain_calls_use_original_backend():
    """Given plain floats, when dispatched, then the installed backend remains responsible."""
    import pyrmathfluidcompressible as package

    expected = isentropic_temperature_ratio.__wrapped__(1.4, 2.0)
    assert struct.pack("d", isentropic_temperature_ratio(1.4, 2.0)) == struct.pack(
        "d", expected
    )
    if package._backend == "pyo3":
        assert (
            isentropic_temperature_ratio.__wrapped__
            is package._pyo3.isentropic_temperature_ratio
        )


def test_unavailable_ratio_forms():
    """Given a dash in the register, when exact inputs are supplied, then the form is refused."""
    for name, (group, params, _, ratio, _) in SPECS.items():
        if ratio == "-":
            args = [Fraction(2) if real else 0 for _, real in params]
            with pytest.raises(TypeError, match="no ratio"):
                getattr(_owner(group), name)(*args)


def test_pipeline_float32_and_unsupported_structure_forms():
    """Given pipeline fields, when all use f32, then the existing structure binding selects f32."""
    import numpy as np

    inputs = dict(sg=0.6, t_avg=288.7, length=10000.0, diameter=0.5, p1=6e6, p2=5e6)
    single = {name: np.float32(value) for name, value in inputs.items()}
    assert nozzle.pipeline_flow("weymouth", **single) == nozzle.pipeline_flow(
        "weymouth", single=True, **single
    )
    assert nozzle.pipeline_flow_all(**single) == nozzle.pipeline_flow_all(
        single=True, **single
    )
    q = np.float32(nozzle.pipeline_flow("weymouth", **single))
    for name in (
        "pipeline_inlet_pressure",
        "pipeline_outlet_pressure",
        "pipeline_length",
        "pipeline_diameter",
    ):
        function = getattr(nozzle, name)
        assert function("weymouth", q, **single) == function(
            "weymouth", q, single=True, **single
        )
    with pytest.raises(TypeError, match="no ratio"):
        nozzle.pipeline_flow(
            "weymouth", **{name: Fraction(value) for name, value in inputs.items()}
        )
    with pytest.raises(ValueError, match="exactly"):
        nozzle.pipeline_flow("weymouth", **(inputs | {"length": 2**53 + 1}))


def test_ratio_errors_use_public_error_classes():
    """Given a domain error in a ratio call, when caught, then it uses the package error API."""
    import pyrmathfluidcompressible as package

    with pytest.raises(package.InvalidInputError) as caught:
        package.isentropic_temperature_ratio(Fraction(1), Fraction(2))
    assert caught.value.name == "gamma"
    assert caught.value.position == 0
    assert caught.value.reason


def test_float32_input_overflow():
    """Given a value above f32 range, when selected through numpy, then the core refuses it."""
    import numpy as np

    with np.errstate(over="ignore"):
        above = np.float32(1e40)
    with pytest.raises((ValueError, ArithmeticError)):
        isentropic_temperature_ratio(np.float32(1.4), above)
