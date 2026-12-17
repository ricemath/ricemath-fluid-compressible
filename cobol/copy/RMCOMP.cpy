*> RMCOMP: constants and the error detail struct of ricemath_fluid_compressible.h
*> (the C library of capi/). Free-format source: compile with cobc -free.
*> Status kinds: the low 8 bits of a compute return code.
78 RM-OK               VALUE 0.
78 RM-INVALID-INPUT    VALUE 1.
78 RM-NO-VALUE         VALUE 2.
78 RM-NO-CONVERGENCE   VALUE 3.
78 RM-NULL-POINTER     VALUE 4.
78 RM-PANIC            VALUE 5.
78 RM-UNKNOWN-ERROR    VALUE 6.
*> Regime codes and shock branch codes (int32_t, passed by value).
78 RM-SUBSONIC         VALUE 0.
78 RM-SUPERSONIC       VALUE 1.
78 RM-WEAK             VALUE 0.
78 RM-STRONG           VALUE 1.
*> Bits of RM-SET in the detail struct.
78 RM-DETAIL-EXPECTED        VALUE 1.
78 RM-DETAIL-FOUND           VALUE 2.
78 RM-DETAIL-INDEX           VALUE 4.
78 RM-DETAIL-EXPECTED-VALUE  VALUE 8.
78 RM-DETAIL-FOUND-VALUE     VALUE 16.
*> rm_comp_error_detail (int32_t code; uint32_t set; uint64_t expected, found,
*> index; double expected_value, found_value; char field[32]; char reason[128]).
*> Passed BY REFERENCE. Its size is 200 bytes; no padding is needed.
01 RM-DETAIL.
   05 RM-DETAIL-CODE      PIC S9(9) COMP-5.
   05 RM-SET              PIC 9(9) COMP-5.
   05 RM-EXPECTED         PIC 9(18) COMP-5.
   05 RM-FOUND            PIC 9(18) COMP-5.
   05 RM-INDEX            PIC 9(18) COMP-5.
   05 RM-EXPECTED-VALUE   COMP-2.
   05 RM-FOUND-VALUE      COMP-2.
   05 RM-FIELD            PIC X(32).
   05 RM-REASON           PIC X(128).
