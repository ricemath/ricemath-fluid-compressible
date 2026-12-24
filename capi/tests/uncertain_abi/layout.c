/* C99 test: sizes and offsets of the frozen measured types; shared use across two headers. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#ifdef SECOND_FIRST
#include "second_header.h"
#include "ricemath_fluid_compressible_uncertain.h"
#else
#include "ricemath_fluid_compressible_uncertain.h"
#include "second_header.h"
#endif

static int failures;
static void check(int passed, const char *name)
{
    if (!passed) {
        failures += 1;
        printf("FAILED: %s\n", name);
    }
}
#define CHECK(c) check((c), #c)

static void check_layouts(void)
{
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
}

int main(void)
{
    rm_measured m = { 1.5, 0.25 };
    check_layouts();
    CHECK(second_library_sum(m) == 1.75);
    CHECK(strstr(rm_fluid_compressible_note_text(0), "no note") != NULL);
    CHECK(strstr(rm_fluid_compressible_note_text(RM_NOTE_NEAR_LIMIT + 256 * 3), "near_limit") != NULL);
    CHECK(strstr(rm_fluid_compressible_note_text(RM_NOTE_UNAVAILABLE), "unavailable") != NULL);
    CHECK(RM_COMP_BAD_STD_DEV == 7 && RM_COMP_BAD_CORRELATION == 8 && RM_COMP_UNAVAILABLE == 9);
    CHECK(strcmp(rm_fluid_compressible_u_status_name(RM_COMP_BAD_STD_DEV + 256), "bad_std_dev") == 0);
    CHECK(strcmp(rm_fluid_compressible_u_status_name(RM_COMP_INVALID_INPUT), "invalid_input") == 0);
    if (failures) {
        return 1;
    }
    puts("ok");
    return 0;
}
