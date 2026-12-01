/* Build and run commands are in docs/c-api.md. */
#include <inttypes.h>
#include <stdio.h>
#include "ricemath_fluid_compressible.h"

#define SHOW(call) do { \
    if ((call) != RM_COMP_OK) { return 1; } \
    printf("%.17g\n", v); \
} while (0)

int main(void)
{
    double v = 0.0;
    float w = 0.0F;
    int32_t r;
    int32_t b;
    int32_t status;
    rm_comp_error error;

    SHOW(rm_comp_isentropic_pressure_ratio(1.4, 2, &v));
    if (rm_comp_isentropic_area_ratio_f32(1.4F, 2, &w) != RM_COMP_OK) { return 1; }
    printf("%.9g\n", (double)w);
    SHOW(rm_comp_normal_shock_mach(1.4, 2, &v));
    SHOW(rm_comp_normal_shock_total_pressure_ratio(1.4, 2, &v));
    for (r = RM_COMP_SUBSONIC; r <= RM_COMP_SUPERSONIC; r += 1) {
        SHOW(rm_comp_isentropic_mach_from_area_ratio(1.4, 1.6875, r, &v));
    }
    for (b = RM_COMP_WEAK; b <= RM_COMP_STRONG; b += 1) {
        SHOW(rm_comp_oblique_shock_wave_angle(1.4, 2, 0.2, b, &v));
    }
    SHOW(rm_comp_prandtl_meyer_angle(1.4, 2, &v));
    status = rm_comp_isentropic_pressure_ratio(1, 2, &v);
    if (rm_comp_last_error(&error) != RM_COMP_OK) { return 1; }
    printf("%" PRId32 " %s %s %s\n", status, rm_comp_status_name(status),
           error.name, error.reason);
    return 0;
}
