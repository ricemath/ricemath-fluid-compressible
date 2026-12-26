package com.ricemath.fluidcompressible;

/**
 * The input of the pipeline functions in double precision, in SI units.
 *
 * @param sg gas specific gravity (no unit)
 * @param tAvg average gas temperature (K)
 * @param length pipe length (m)
 * @param diameter pipe inner diameter (m)
 * @param p1 inlet pressure (Pa, absolute)
 * @param p2 outlet pressure (Pa, absolute)
 * @param zAvg average compressibility factor (no unit)
 * @param efficiency pipeline efficiency (no unit)
 * @param viscosity gas viscosity (Pa s)
 * @param tStd standard temperature (K)
 * @param pStd standard pressure (Pa)
 */
public record PipelineInput(double sg, double tAvg, double length, double diameter, double p1, double p2,
        double zAvg, double efficiency, double viscosity, double tStd, double pStd) {
    /**
     * Makes an input with the defaults: Z 1, efficiency 1, viscosity 1e-5 Pa s, standard state 288.7 K and 101325 Pa.
     * @param sg gas specific gravity (no unit)
     * @param tAvg average gas temperature (K)
     * @param length pipe length (m)
     * @param diameter pipe inner diameter (m)
     * @param p1 inlet pressure (Pa, absolute)
     * @param p2 outlet pressure (Pa, absolute)
     * @return the input record
     */
    public static PipelineInput of(double sg, double tAvg, double length, double diameter, double p1, double p2) {
        return new PipelineInput(sg, tAvg, length, diameter, p1, p2, 1.0, 1.0, 1.0e-5, 288.7, 101325.0);
    }

    double[] fields() {
        return new double[] {sg, tAvg, length, diameter, p1, p2, zAvg, efficiency, viscosity, tStd, pStd};
    }
}
