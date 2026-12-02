/* Build and run commands are in docs/c-api.md. */
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include "ricemath_fluid_compressible.h"

static void show(int32_t status, const double *value)
{
    if (status != RM_COMP_OK) { exit(EXIT_FAILURE); }
    printf("%.17g\n", *value);
}

int main(void)
{
    double v = 0.0;
    float w = 0.0F;
    int32_t r;
    int32_t b;
    int32_t status;
    int32_t kind;
    rm_comp_error_detail d;

    show(rm_comp_isentropic_pressure_ratio(1.4, 2, &v, NULL), &v);
    if (rm_comp_isentropic_area_ratio_f32(1.4F, 2, &w, NULL) != RM_COMP_OK) { return 1; }
    printf("%.9g\n", (double)w);
    show(rm_comp_normal_shock_mach(1.4, 2, &v, NULL), &v);
    show(rm_comp_normal_shock_total_pressure_ratio(1.4, 2, &v, NULL), &v);
    for (r = RM_COMP_SUBSONIC; r <= RM_COMP_SUPERSONIC; r += 1) {
        show(rm_comp_isentropic_mach_from_area_ratio(1.4, 1.6875, r, &v, NULL), &v);
    }
    for (b = RM_COMP_WEAK; b <= RM_COMP_STRONG; b += 1) {
        show(rm_comp_oblique_shock_wave_angle(1.4, 2, 0.2, b, &v, NULL), &v);
    }
    show(rm_comp_prandtl_meyer_angle(1.4, 2, &v, NULL), &v);
    status = rm_comp_isentropic_pressure_ratio(1, 2, &v, &d);
    kind = rm_comp_error_kind(status);
    if (kind != RM_COMP_INVALID_INPUT) { return 1; }
    printf("%" PRId32 " %s %" PRId32 " %s: %s\n", status, rm_comp_error_kind_name(status),
           (status >> 8) - 1, d.field, d.reason);
    return 0;
}
