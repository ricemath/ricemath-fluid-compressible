       IDENTIFICATION DIVISION.
       PROGRAM-ID. QUICKSTART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCOMP.
       01 WS-GAMMA   COMP-2 VALUE 1.4.
       01 WS-MACH    COMP-2 VALUE 2.0.
       01 WS-BAD     COMP-2 VALUE 0.5.
       01 WS-OUT     COMP-2.
       01 WS-STATUS  PIC S9(9) COMP-5.
       01 WS-SHOW    PIC -9.9999.
       PROCEDURE DIVISION.
           CALL STATIC "rm_comp_normal_shock_pressure_ratio" USING
               BY VALUE WS-GAMMA BY VALUE WS-MACH
               BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-STATUS
           MOVE WS-OUT TO WS-SHOW
           DISPLAY "pressure ratio:  " WS-SHOW
           CALL STATIC "rm_comp_normal_shock_mach" USING
               BY VALUE WS-GAMMA BY VALUE WS-MACH
               BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-STATUS
           MOVE WS-OUT TO WS-SHOW
           DISPLAY "downstream Mach: " WS-SHOW
           CALL STATIC "rm_comp_normal_shock_mach" USING
               BY VALUE WS-GAMMA BY VALUE WS-BAD
               BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
               RETURNING WS-STATUS
           DISPLAY "status: " WS-STATUS
           DISPLAY "error: " RM-FIELD
           STOP RUN.
