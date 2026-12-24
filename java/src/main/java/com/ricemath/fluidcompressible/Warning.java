package com.ricemath.fluidcompressible;

/**
 * A note on a result that is still complete.
 *
 * @param kind warning kind, for example near_limit
 * @param input zero-based input position as text, or the input name when known; empty if none
 */
public record Warning(String kind, String input) {
    /** The nominal value plus or minus two standard deviations leaves the range of an input. */
    public static final String NEAR_LIMIT = "near_limit";

    @Override public String toString() { return input.isEmpty() ? kind : kind + ": " + input; }
}
