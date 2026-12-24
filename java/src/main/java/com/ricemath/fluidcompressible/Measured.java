package com.ricemath.fluidcompressible;

/**
 * A measured number: a value and its standard deviation, in the units of the value.
 * The value is checked by the function that receives it.
 *
 * @param value nominal value
 * @param stdDev finite, nonnegative standard deviation
 */
public record Measured(double value, double stdDev) {
    /** Native status of a bad standard deviation. */
    private static final int BAD_STD_DEV = 7;

    /** Check the standard deviation.
     * @throws FluidCompressibleException with kind BAD_STD_DEV and field std_dev if stdDev is negative, infinite or NaN */
    public Measured {
        if (!Double.isFinite(stdDev) || stdDev < 0) {
            throw new FluidCompressibleException(BAD_STD_DEV, "std_dev",
                    "a standard deviation is negative, infinite or NaN");
        }
    }

    /** Get a number with no uncertainty.
     * @param value nominal value
     * @return the value with standard deviation zero */
    public static Measured exact(double value) { return new Measured(value, 0.0); }
}
