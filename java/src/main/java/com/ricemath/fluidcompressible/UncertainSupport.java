package com.ricemath.fluidcompressible;

import java.util.ArrayList;
import java.util.List;

/** Shared handling of the native note of an uncertain call. */
final class UncertainSupport {
    private static final System.Logger LOGGER = System.getLogger(UncertainSupport.class.getName());
    private static final int NEAR_LIMIT = 1;
    private static final int NOTE_UNAVAILABLE = 2;

    private UncertainSupport() {}

    /** Decode the output of one call; one WARNING is logged when a near_limit note exists. */
    static Uncertain decode(String output, double value, double stdDev, int note, String[] inputs,
            double[] gradient) {
        return decode(output, value, stdDev, note, inputs, gradient, LOGGER);
    }

    static Uncertain decode(String output, double value, double stdDev, int note, String[] inputs,
            double[] gradient, System.Logger logger) {
        List<Warning> warnings = new ArrayList<>();
        int kind = note & 255;
        int position = (note >> 8) - 1;
        if (kind == NEAR_LIMIT) {
            String input = position >= 0 && position < inputs.length ? inputs[position]
                    : position >= 0 ? "input " + position : "";
            Warning warning = new Warning(Warning.NEAR_LIMIT, input);
            warnings.add(warning);
            logger.log(System.Logger.Level.WARNING, "{0}: {1}", output, warning);
        }
        if (kind == NOTE_UNAVAILABLE || Double.isNaN(value) && Double.isNaN(stdDev) && note != 0) {
            return Uncertain.unavailable(output, "the output has no correct standard deviation", warnings);
        }
        return Uncertain.available(output, value, stdDev, gradient, warnings);
    }

    /** Raise the shared error of a failed uncertain call. */
    static FluidCompressibleException failure(int status, java.lang.foreign.MemorySegment detail) {
        return new FluidCompressibleException(status, detail);
    }
}
