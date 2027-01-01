# Copyright (c) 2027 Kevin J. Rice
"""Given Python numbers, when dispatched, then the registered form is used."""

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
