package com.ricemath.fluidcompressible;

import java.util.List;

/**
 * A result with its standard deviation, gradient and warnings, or an unavailable output.
 * Reading value, stdDev or gradient of an unavailable output throws
 * {@link FluidCompressibleException} of kind UNAVAILABLE.
 */
public final class Uncertain {
    private static final int UNAVAILABLE = 9;

    private final String output;
    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final List<Warning> warnings;
    private final String reason;

    private Uncertain(String output, double value, double stdDev, double[] gradient,
            List<Warning> warnings, String reason) {
        this.output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = List.copyOf(warnings);
        this.reason = reason;
    }

    /** Build an available result.
     * @param output output name
     * @param value value
     * @param stdDev standard deviation
     * @param gradient partial derivatives by input, in input order
     * @param warnings warnings of the call
     * @return the result */
    public static Uncertain available(String output, double value, double stdDev, double[] gradient,
            List<Warning> warnings) {
        return new Uncertain(output, value, stdDev, gradient.clone(), warnings, null);
    }

    /** Build an unavailable output.
     * @param output output name
     * @param reason why the output has no correct standard deviation
     * @param warnings warnings of the call
     * @return the result */
    public static Uncertain unavailable(String output, String reason, List<Warning> warnings) {
        return new Uncertain(output, Double.NaN, Double.NaN, null, warnings, reason);
    }

    /** Test the output.
     * @return true if value, stdDev and gradient can be read */
    public boolean isAvailable() { return reason == null; }

    private void require() {
        if (reason != null) throw new FluidCompressibleException(UNAVAILABLE, output, reason);
    }

    /** Get the output name.
     * @return output name */
    public String output() { return output; }
    /** Get the reason of an unavailable output.
     * @return reason, or null if available */
    public String reason() { return reason; }
    /** Get the value.
     * @return value
     * @throws FluidCompressibleException if unavailable */
    public double value() { require(); return value; }
    /** Get the standard deviation.
     * @return standard deviation
     * @throws FluidCompressibleException if unavailable */
    public double stdDev() { require(); return stdDev; }
    /** Get a copy of the gradient.
     * @return partial derivatives by input, in input order
     * @throws FluidCompressibleException if unavailable */
    public double[] gradient() { require(); return gradient.clone(); }
    /** Get the warnings.
     * @return immutable list, in order */
    public List<Warning> warnings() { return warnings; }

    @Override public String toString() {
        String text = isAvailable() ? output + " = " + value + " +/- " + stdDev
                : output + " unavailable: " + reason;
        return warnings.isEmpty() ? text : text + " " + warnings;
    }
}
