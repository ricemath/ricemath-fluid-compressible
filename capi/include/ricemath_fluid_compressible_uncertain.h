/*
 * Optional uncertainty ABI of ricemath-fluid-compressible. The plain header is included unchanged.
 *
 * Frozen layouts (equal in every ricemath library; each type has its own guard, so a second
 * header that defines the same type can be included in either order):
 *   rm_measured         { double value, std_dev; }                 16 bytes, offsets 0, 8
 *   rm_measured_out     { double value, std_dev; int32_t note; }   24 bytes, offsets 0, 8, 16
 *   rm_measured_f32     { float value, std_dev; }                   8 bytes, offsets 0, 4
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }   12 bytes, offsets 0, 4, 8
 *
 * note: 0 is nothing to report; otherwise kind + 256 * (input position + 1), the position
 * being zero-based. Kind 1 is near_limit. Kind 2 is unavailable: value and std_dev are NaN.
 * A note of kind alone is a seam with no named input. A call with a note returns status 0:
 * inspect note even after status 0.
 * rm_fluid_compressible_note_text(note) returns static text; do not free it.
 *
 * New error kinds (low 8 bits of a status; the plain kinds 0 to 6 are unchanged):
 *   RM_COMP_BAD_STD_DEV     7  a standard deviation is negative, infinite or NaN
 *   RM_COMP_BAD_CORRELATION 8  the correlation matrix is not valid
 *   RM_COMP_UNAVAILABLE     9  the only output has no correct standard deviation
 * A failed call leaves every output buffer unchanged.
 */
#ifndef RICEMATH_FLUID_COMPRESSIBLE_UNCERTAIN_H
#define RICEMATH_FLUID_COMPRESSIBLE_UNCERTAIN_H

#include "ricemath_fluid_compressible.h"

#define RM_COMP_BAD_STD_DEV 7
#define RM_COMP_BAD_CORRELATION 8
#define RM_COMP_UNAVAILABLE 9
#define RM_NOTE_NEAR_LIMIT 1
#define RM_NOTE_UNAVAILABLE 2

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

#ifdef __cplusplus
extern "C" {
#endif
const char *rm_fluid_compressible_note_text(int32_t note);
const char *rm_fluid_compressible_u_status_name(int32_t status);
#ifdef __cplusplus
}
#endif
#endif
