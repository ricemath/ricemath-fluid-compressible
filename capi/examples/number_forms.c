/* One call of each number form. Build as capi/examples/example.c. */
#include <stdio.h>
#include "ricemath_fluid_compressible_number_forms.h"

int main(void) {
    double t = 0.0;
    float tf = 0.0f;
    rm_ratio work = {0, 1};
    rm_ratio gamma = {7, 5};
    rm_ratio mach = {2, 1};
    rm_ratio bad = {1, 0};
    int32_t status;

    status = rm_comp_isentropic_temperature_ratio_f32(1.4f, 2.0f, &tf, NULL);
    printf("f32: status %d, %.9g\n", (int)status, (double)tf);
    status = rm_comp_isentropic_temperature_ratio_ratio(gamma, mach, &t, NULL);
    printf("ratio: status %d, %.17g\n", (int)status, t);
    status = rm_comp_isentropic_temperature_ratio_i64(2, 2, &t, NULL);
    printf("i64: status %d, %.17g\n", (int)status, t);
    status = rm_comp_compression_power_ratio(gamma, mach, &work, NULL);
    printf("exact: status %d, %lld/%lld\n", (int)status, (long long)work.num, (long long)work.den);
    status = rm_comp_isentropic_temperature_ratio_i64(9007199254740993LL, 2, &t, NULL);
    printf("2^53 + 1: status %d\n", (int)status);
    status = rm_comp_isentropic_temperature_ratio_ratio(bad, mach, &t, NULL);
    printf("denominator 0: status %d\n", (int)status);
    return 0;
}
