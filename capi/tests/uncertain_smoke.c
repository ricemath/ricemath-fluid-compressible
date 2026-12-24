/* C smoke test of the optional uncertainty headers against the built library (C99). */
#include <math.h>
#include <stdio.h>
#include "ricemath_fluid_compressible_uncertain_calls.h"

int main(void)
{
    rm_measured_out out = {0.0, 0.0, 0};
    rm_comp_error_detail detail;
    const rm_measured gamma = {1.4, 0.01};
    const rm_measured mach = {2.0, 0.05};
    const rm_measured bad = {1.4, -1.0};
    const double values[2] = {1.4, 2.0};
    const double std_devs[2] = {0.01, 0.05};
    double grad[2] = {0.0, 0.0};
    double plain = 0.0;
    int failures = 0;

    if (rm_comp_isentropic_pressure_ratio(1.4, 2.0, &plain, NULL) != RM_COMP_OK) {
        failures += 1;
    }
    /* Status 0 is not the end: the note is read as well. */
    if (rm_comp_isentropic_pressure_ratio_u(gamma, mach, &out, &detail) != RM_COMP_OK || out.note != 0 ||
        out.value != plain || !(out.std_dev > 0.0)) {
        failures += 1;
    }
    out.value = -1.0;
    if ((rm_comp_isentropic_pressure_ratio_u(bad, mach, &out, &detail) & 255) != RM_COMP_BAD_STD_DEV ||
        out.value != -1.0) {
        failures += 1;
    }
    if (rm_comp_isentropic_pressure_ratio_propagate(values, std_devs, NULL, &out, grad, &detail) != RM_COMP_OK ||
        !(fabs(grad[1]) > 0.0)) {
        failures += 1;
    }
    if (rm_fluid_compressible_note_text(RM_NOTE_NEAR_LIMIT) == NULL) {
        failures += 1;
    }
    if (failures != 0) {
        printf("FAILED: %d uncertain smoke checks\n", failures);
        return 1;
    }
    printf("uncertain smoke ok\n");
    return 0;
}
