// C++ compatibility: both include orders, shared types.
#ifdef SECOND_FIRST
#include "second_header.h"
#include "ricemath_fluid_compressible_uncertain.h"
#else
#include "ricemath_fluid_compressible_uncertain.h"
#include "second_header.h"
#endif
static_assert(sizeof(rm_measured) == 16, "rm_measured");
static_assert(sizeof(rm_measured_out) == 24, "rm_measured_out");
static_assert(sizeof(rm_measured_f32) == 8, "rm_measured_f32");
static_assert(sizeof(rm_measured_out_f32) == 12, "rm_measured_out_f32");
int main() { rm_measured m = { 1.0, 0.5 }; return second_library_sum(m) == 1.5 ? 0 : 1; }
