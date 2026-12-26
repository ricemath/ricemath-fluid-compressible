*> NOZZLE-PIPELINE: replays tests/data/nozzle_reference.tsv, the cases of tests/pipeline/refs.rs and the
*> values of tests/pipeline/refs_compression.rs (read in place; made by tools/oracle) at the tolerance of
*> tests/nozzle.rs, tests/pipeline.rs and tests/compression.rs, gives one invalid input to each function,
*> and checks that every double function of the two C headers has a "### name" section in
*> cobol/README.md. Run from the repository root. A decimal text goes through the C function sscanf,
*> so each double is read exactly. A float goes in the low 4 bytes of a COMP-2 (see rmcall.cob).
IDENTIFICATION DIVISION.
PROGRAM-ID. NOZZLE-PIPELINE.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT FIXTURE ASSIGN TO WS-PATH ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD FIXTURE.
01 FIXTURE-LINE PIC X(2048).
WORKING-STORAGE SECTION.
COPY RMCOMP.
01 WS-PATH      PIC X(80).
01 WS-EOF       PIC 9 VALUE 0.
01 WS-FAILURES  PIC 9(9) VALUE 0.
01 WS-TAB       PIC X VALUE X"09".
01 WS-K         PIC 9(4).
01 WS-N         PIC 9(4).
01 WS-I         PIC 9(4).
01 WS-J         PIC 9(4).
01 WS-Q         PIC 9(4).
01 WS-POS       PIC 9(4).
01 WS-TALLY     PIC 9(4).
01 WS-FOUND     PIC 9.
01 WS-IN-CASES  PIC 9 VALUE 0.
01 WS-ROWS      PIC 9(4) VALUE 0.
01 WS-CASES     PIC 9(4) VALUE 0.
01 WS-NAME      PIC X(48).
01 WS-TAG       PIC X(16).
01 WS-STATUS    PIC S9(9) COMP-5.
01 WS-KIND      PIC S9(9) COMP-5.
01 WS-TEXT      PIC X(80).
01 WS-ZTEXT     PIC X(81).
01 WS-FMT       PIC X(4) VALUE Z"%lf".
01 WS-SCANNED   PIC S9(9) COMP-5.
01 WS-VALUE     COMP-2.
01 WS-TOKENS.
   05 WS-TOKEN  PIC X(80) OCCURS 12 TIMES.
01 V            COMP-2 OCCURS 12 TIMES.
01 WS-GOT       COMP-2.
01 WS-WANT      COMP-2.
01 WS-TOL       COMP-2.
01 WS-LABEL     PIC X(48).
01 WS-FORMULA   PIC S9(9) COMP-5.
01 WS-CODE      PIC S9(9) COMP-5.
01 WS-WANT-CODE PIC S9(9) COMP-5.
01 WS-ETA       COMP-2.
01 WS-Q-FLOW    COMP-2.
01 C-ISO        COMP-2.
01 C-ISEN       COMP-2.
01 C-TR1        COMP-2.
01 C-TR2        COMP-2.
01 C-POLY       COMP-2.
01 C-ETAS       COMP-2.
01 W-1     .
   05 F-1  COMP-1.
   05 FILLER PIC X(4) VALUE LOW-VALUES.
01 S-1     REDEFINES W-1 COMP-2.
01 W-2     .
   05 F-2  COMP-1.
   05 FILLER PIC X(4) VALUE LOW-VALUES.
01 S-2     REDEFINES W-2 COMP-2.
01 W-3     .
   05 F-3  COMP-1.
   05 FILLER PIC X(4) VALUE LOW-VALUES.
01 S-3     REDEFINES W-3 COMP-2.
01 OUT-TAB.
   05 OUT-D     COMP-2 OCCURS 8 TIMES.
01 OUT-F-TAB.
   05 OUT-F     COMP-1 OCCURS 8 TIMES.
01 OUT-I        PIC S9(9) COMP-5.
01 PIPE-IN.
   05 PI-SG        COMP-2.
   05 PI-T-AVG     COMP-2.
   05 PI-LENGTH    COMP-2.
   05 PI-DIAMETER  COMP-2.
   05 PI-P1        COMP-2.
   05 PI-P2        COMP-2.
   05 PI-Z-AVG     COMP-2.
   05 PI-EFFICIENCY COMP-2.
   05 PI-VISCOSITY COMP-2.
   05 PI-T-STD     COMP-2.
   05 PI-P-STD     COMP-2.
01 CASE-TAB.
   05 CASE-ROW  OCCURS 64 TIMES.
      10 CASE-V COMP-2 OCCURS 11 TIMES.
01 WS-HEADINGS.
   05 WS-HEADING PIC X(64) OCCURS 600 TIMES.
01 WS-HEADING-COUNT PIC 9(4) VALUE 0.
PROCEDURE DIVISION.
MAIN-PARA.
    PERFORM NOZZLE-TABLE
    PERFORM PIPELINE-CASES
    PERFORM COMPRESSION
    PERFORM SINGLE-FORMS
    PERFORM INVALID-INPUTS
    PERFORM COVERAGE
    IF WS-FAILURES > 0
        DISPLAY "nozzle_pipeline: failures: " WS-FAILURES
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "nozzle_pipeline: ok"
    STOP RUN.

PARSE-NUMBER.
    MOVE SPACES TO WS-ZTEXT
    STRING FUNCTION TRIM(WS-TEXT) X"00" DELIMITED BY SIZE INTO WS-ZTEXT
    CALL STATIC "sscanf" USING BY REFERENCE WS-ZTEXT WS-FMT WS-VALUE
        RETURNING WS-SCANNED.

CHECK-STATUS.
    IF WS-STATUS NOT = 0
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL status " WS-STATUS ": " FUNCTION TRIM(WS-LABEL)
    END-IF.

NEAR.
    IF FUNCTION ABS(WS-GOT - WS-WANT) > WS-TOL * FUNCTION ABS(WS-WANT)
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL " FUNCTION TRIM(WS-LABEL) " got " WS-GOT " want " WS-WANT
    END-IF.

CHECK-INVALID.
    MOVE FUNCTION MOD(WS-STATUS, 256) TO WS-KIND
    IF WS-KIND NOT = RM-INVALID-INPUT
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL expected InvalidInput, status " WS-STATUS ": " FUNCTION TRIM(WS-LABEL)
    END-IF.

*> Read the V numbers (from token 2 on) of a tab-separated line of the nozzle table.
SPLIT-TSV-LINE.
    MOVE SPACES TO WS-TOKENS
    UNSTRING FIXTURE-LINE DELIMITED BY WS-TAB INTO WS-TAG WS-TOKEN (1) WS-TOKEN (2)
        WS-TOKEN (3) WS-TOKEN (4) WS-TOKEN (5) WS-TOKEN (6) WS-TOKEN (7) WS-TOKEN (8)
        WS-TOKEN (9)
    END-UNSTRING
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 9
        MOVE WS-TOKEN (WS-I) TO WS-TEXT
        MOVE 0 TO WS-VALUE
        IF WS-TEXT NOT = SPACES
            PERFORM PARSE-NUMBER
        END-IF
        MOVE WS-VALUE TO V (WS-I)
    END-PERFORM.

NOZZLE-TABLE.
    MOVE "tests/data/nozzle_reference.tsv" TO WS-PATH
    MOVE 0 TO WS-EOF WS-ROWS
    OPEN INPUT FIXTURE
    PERFORM UNTIL WS-EOF = 1
        READ FIXTURE
            AT END MOVE 1 TO WS-EOF
            NOT AT END
                IF FIXTURE-LINE (1:1) NOT = "#" AND FIXTURE-LINE NOT = SPACES
                    ADD 1 TO WS-ROWS
                    PERFORM SPLIT-TSV-LINE
                    PERFORM NOZZLE-ROW
                END-IF
        END-READ
    END-PERFORM
    CLOSE FIXTURE
    IF WS-ROWS < 80
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL the nozzle table has " WS-ROWS " rows"
    END-IF
    MOVE 0.001 TO V (1)
    MOVE 1000000.0 TO V (2)
    MOVE 1.5 TO V (3)
    MOVE "nozzle_thrust" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_thrust" USING BY VALUE V (1) V (2) V (3)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    MOVE OUT-D (1) TO WS-GOT
    MOVE 1500.0 TO WS-WANT
    MOVE 1.0E-15 TO WS-TOL
    PERFORM NEAR.

*> Tolerance of the rows: 1e-8 (1e-7 for a shock) for k below 1.01, else 1e-11 (1e-10).
NOZZLE-ROW.
    MOVE 1.0E-11 TO WS-TOL
    MOVE WS-TAG TO WS-LABEL
    EVALUATE FUNCTION TRIM(WS-TAG)
    WHEN "critical"
        CALL STATIC "rm_comp_nozzle_critical_pressure_ratio" USING BY VALUE V (1)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (2) TO WS-WANT
        PERFORM ROW-RESULT
    WHEN "choked_param"
        CALL STATIC "rm_comp_nozzle_choked_flow_parameter" USING BY VALUE V (1)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (2) TO WS-WANT
        PERFORM ROW-RESULT
    WHEN "param"
        CALL STATIC "rm_comp_nozzle_mass_flow_parameter" USING BY VALUE V (2) V (1)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (3) TO WS-WANT
        PERFORM ROW-RESULT
    WHEN "ratios"
        IF V (2) < 1.01 MOVE 1.0E-8 TO WS-TOL END-IF
        CALL STATIC "rm_comp_nozzle_pressure_ratios" USING BY VALUE V (2) V (1)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        PERFORM CHECK-STATUS
        PERFORM VARYING WS-J FROM 1 BY 1 UNTIL WS-J > 3
            MOVE OUT-D (WS-J) TO WS-GOT
            MOVE V (WS-J + 2) TO WS-WANT
            PERFORM NEAR
        END-PERFORM
    WHEN "cf"
        IF V (2) < 1.01 MOVE 1.0E-8 TO WS-TOL END-IF
        CALL STATIC "rm_comp_nozzle_thrust_coefficient" USING BY VALUE V (2) V (3) V (1)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (4) TO WS-WANT
        PERFORM ROW-RESULT
    WHEN "regime"
        CALL STATIC "rm_comp_nozzle_regime" USING BY VALUE V (2) V (3) V (1)
            BY REFERENCE OUT-I RM-DETAIL RETURNING WS-STATUS
        PERFORM CHECK-STATUS
        COMPUTE WS-WANT-CODE = V (4) + 0.5
        IF OUT-I NOT = WS-WANT-CODE
            ADD 1 TO WS-FAILURES
            DISPLAY "FAIL regime " OUT-I " want " WS-WANT-CODE
        END-IF
    WHEN "shock"
        IF V (2) < 1.01 MOVE 1.0E-7 TO WS-TOL ELSE MOVE 1.0E-10 TO WS-TOL END-IF
        CALL STATIC "rm_comp_nozzle_shock_location" USING BY VALUE V (2) V (3) V (1)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        PERFORM CHECK-STATUS
        PERFORM VARYING WS-J FROM 1 BY 1 UNTIL WS-J > 4
            MOVE OUT-D (WS-J) TO WS-GOT
            MOVE V (WS-J + 3) TO WS-WANT
            PERFORM NEAR
        END-PERFORM
    WHEN "choked_mdot"
        CALL STATIC "rm_comp_nozzle_choked_mass_flow" USING BY VALUE V (1) V (2) V (3) V (4) V (5)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (6) TO WS-WANT
        PERFORM ROW-RESULT
        CALL STATIC "rm_comp_nozzle_throat_area_for_mass_flow" USING BY VALUE V (6) V (2) V (3) V (4) V (5)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (1) TO WS-WANT
        PERFORM ROW-RESULT
        MOVE 1.0 TO WS-ETA
        CALL STATIC "rm_comp_nozzle_mass_flow" USING BY VALUE V (1) WS-ETA V (2) V (3) V (4) V (5)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (6) TO WS-WANT
        MOVE 1.0E-9 TO WS-TOL
        PERFORM ROW-RESULT
    WHEN "discharge"
        CALL STATIC "rm_comp_nozzle_discharge_mass_flow" USING BY VALUE V (1) V (2) V (3) V (4) V (5)
            V (6) V (7) BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        PERFORM CHECK-STATUS
        MOVE OUT-D (1) TO WS-GOT
        MOVE V (8) TO WS-WANT
        PERFORM NEAR
        IF FUNCTION ABS(OUT-D (2) - V (9)) > 0
            ADD 1 TO WS-FAILURES
            DISPLAY "FAIL discharge choked flag"
        END-IF
    WHEN "cstar"
        CALL STATIC "rm_comp_nozzle_characteristic_velocity" USING BY VALUE V (1) V (2) V (3)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (4) TO WS-WANT
        PERFORM ROW-RESULT
    WHEN "isp"
        CALL STATIC "rm_comp_nozzle_specific_impulse" USING BY VALUE V (1) V (2)
            BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
        MOVE V (3) TO WS-WANT
        PERFORM ROW-RESULT
    WHEN OTHER
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL unknown row tag " FUNCTION TRIM(WS-TAG)
    END-EVALUATE.

ROW-RESULT.
    PERFORM CHECK-STATUS
    MOVE OUT-D (1) TO WS-GOT
    PERFORM NEAR.

*> Remove the characters "[", "]", ",", "_" and blanks of one token of a refs.rs row.
CLEAN-TEXT.
    MOVE SPACES TO WS-ZTEXT
    MOVE 0 TO WS-Q
    PERFORM VARYING WS-K FROM 1 BY 1 UNTIL WS-K > 80
        IF WS-TEXT (WS-K:1) NOT = "_" AND WS-TEXT (WS-K:1) NOT = "[" AND WS-TEXT (WS-K:1) NOT = "]"
           AND WS-TEXT (WS-K:1) NOT = "," AND WS-TEXT (WS-K:1) NOT = " "
            ADD 1 TO WS-Q
            MOVE WS-TEXT (WS-K:1) TO WS-ZTEXT (WS-Q:1)
        END-IF
    END-PERFORM
    MOVE WS-ZTEXT (1:80) TO WS-TEXT.

*> A row "    [0.0, 0.68, ...]," of refs.rs: 11 numbers into CASE-V of row WS-CASES.
LOAD-CASE-ROW.
    MOVE SPACES TO WS-TOKENS
    UNSTRING FIXTURE-LINE DELIMITED BY ", " INTO WS-TOKEN (1) WS-TOKEN (2) WS-TOKEN (3)
        WS-TOKEN (4) WS-TOKEN (5) WS-TOKEN (6) WS-TOKEN (7) WS-TOKEN (8) WS-TOKEN (9)
        WS-TOKEN (10) WS-TOKEN (11)
    END-UNSTRING
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 11
        MOVE WS-TOKEN (WS-I) TO WS-TEXT
        PERFORM CLEAN-TEXT
        PERFORM PARSE-NUMBER
        MOVE WS-VALUE TO CASE-V (WS-CASES, WS-I)
    END-PERFORM.

PIPELINE-CASES.
    MOVE "tests/pipeline/refs.rs" TO WS-PATH
    MOVE 0 TO WS-EOF WS-CASES WS-IN-CASES
    OPEN INPUT FIXTURE
    PERFORM UNTIL WS-EOF = 1
        READ FIXTURE
            AT END MOVE 1 TO WS-EOF
            NOT AT END
                MOVE 0 TO WS-TALLY
                INSPECT FIXTURE-LINE TALLYING WS-TALLY FOR ALL "const CASES:"
                IF WS-TALLY > 0
                    MOVE 1 TO WS-IN-CASES
                ELSE
                    IF FIXTURE-LINE (1:2) = "];"
                        MOVE 0 TO WS-IN-CASES
                    ELSE
                        IF WS-IN-CASES = 1 AND FIXTURE-LINE (1:5) = "    ["
                           AND WS-CASES < 64
                            ADD 1 TO WS-CASES
                            PERFORM LOAD-CASE-ROW
                        END-IF
                    END-IF
                END-IF
        END-READ
    END-PERFORM
    CLOSE FIXTURE
    IF WS-CASES NOT = 60
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL the pipeline table has " WS-CASES " cases, expected 60"
    END-IF
    PERFORM VARYING WS-N FROM 1 BY 1 UNTIL WS-N > WS-CASES
        PERFORM ONE-CASE
    END-PERFORM
    MOVE 0.693 TO PI-SG
    MOVE 277.15 TO PI-T-AVG
    MOVE 160000.0 TO PI-LENGTH
    MOVE 0.34 TO PI-DIAMETER
    MOVE 9.0E6 TO PI-P1
    MOVE 2.0E6 TO PI-P2
    MOVE 1.0 TO PI-Z-AVG PI-EFFICIENCY
    MOVE 1.0E-5 TO PI-VISCOSITY
    MOVE 288.7 TO PI-T-STD
    MOVE 101325.0 TO PI-P-STD
    MOVE "pipeline_flow_all" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_flow_all" USING BY REFERENCE PIPE-IN
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    PERFORM VARYING WS-J FROM 1 BY 1 UNTIL WS-J > 8
        MOVE WS-J TO WS-FORMULA
        SUBTRACT 1 FROM WS-FORMULA
        CALL STATIC "rm_comp_pipeline_flow" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
            OUT-F-TAB RM-DETAIL RETURNING WS-STATUS
        IF OUT-D (WS-J) NOT = OUT-D (WS-J) OR OUT-D (WS-J) <= 0
            ADD 1 TO WS-FAILURES
            DISPLAY "FAIL pipeline_flow_all entry " WS-J
        END-IF
    END-PERFORM.

*> One case: the flow, and each of the four inverses gives the input back.
ONE-CASE.
    COMPUTE WS-FORMULA = CASE-V (WS-N, 1) + 0.5
    MOVE CASE-V (WS-N, 2) TO PI-SG
    MOVE CASE-V (WS-N, 3) TO PI-T-AVG
    MOVE CASE-V (WS-N, 4) TO PI-LENGTH
    MOVE CASE-V (WS-N, 5) TO PI-DIAMETER
    MOVE CASE-V (WS-N, 6) TO PI-P1
    MOVE CASE-V (WS-N, 7) TO PI-P2
    MOVE CASE-V (WS-N, 8) TO PI-Z-AVG
    MOVE CASE-V (WS-N, 9) TO PI-EFFICIENCY
    MOVE CASE-V (WS-N, 10) TO PI-VISCOSITY
    MOVE 288.7 TO PI-T-STD
    MOVE 101325.0 TO PI-P-STD
    MOVE CASE-V (WS-N, 11) TO WS-Q-FLOW
    MOVE "pipeline_flow" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_flow" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE 1.0E-12 TO WS-TOL
    MOVE WS-Q-FLOW TO WS-WANT
    PERFORM ROW-RESULT
    MOVE 1.0E-10 TO WS-TOL
    MOVE "pipeline_inlet_pressure" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_inlet_pressure" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE WS-Q-FLOW BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE PI-P1 TO WS-WANT
    PERFORM ROW-RESULT
    MOVE "pipeline_outlet_pressure" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_outlet_pressure" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE WS-Q-FLOW BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE PI-P2 TO WS-WANT
    PERFORM ROW-RESULT
    MOVE "pipeline_length" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_length" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE WS-Q-FLOW BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE PI-LENGTH TO WS-WANT
    PERFORM ROW-RESULT
    MOVE "pipeline_diameter" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_diameter" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE WS-Q-FLOW BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE PI-DIAMETER TO WS-WANT
    PERFORM ROW-RESULT.

*> Value of "pub(crate) const NAME: f64 = 1.5;" in refs_compression.rs, NAME in WS-TAG.
COMPRESSION.
    MOVE "tests/pipeline/refs_compression.rs" TO WS-PATH
    MOVE 0 TO WS-EOF
    OPEN INPUT FIXTURE
    PERFORM UNTIL WS-EOF = 1
        READ FIXTURE
            AT END MOVE 1 TO WS-EOF
            NOT AT END
                IF FIXTURE-LINE (1:17) = "pub(crate) const "
                    MOVE SPACES TO WS-TAG WS-TEXT
                    UNSTRING FIXTURE-LINE (18:) DELIMITED BY ": f64 = " INTO WS-TAG WS-TEXT
                    END-UNSTRING
                    UNSTRING WS-TEXT DELIMITED BY ";" INTO WS-TEXT
                    END-UNSTRING
                    PERFORM CLEAN-TEXT
                    PERFORM PARSE-NUMBER
                    EVALUATE FUNCTION TRIM(WS-TAG)
                    WHEN "ISO_WORK" MOVE WS-VALUE TO C-ISO
                    WHEN "ISEN_WORK" MOVE WS-VALUE TO C-ISEN
                    WHEN "T_RISE_ETA1" MOVE WS-VALUE TO C-TR1
                    WHEN "T_RISE_ETA078" MOVE WS-VALUE TO C-TR2
                    WHEN "POLY_EXP" MOVE WS-VALUE TO C-POLY
                    WHEN "ETA_S" MOVE WS-VALUE TO C-ETAS
                    END-EVALUATE
                END-IF
        END-READ
    END-PERFORM
    CLOSE FIXTURE
    MOVE 1.0E-13 TO WS-TOL
    MOVE 1.0E5 TO V (1)
    MOVE 1.0E6 TO V (2)
    MOVE 300.0 TO V (3)
    MOVE 1.0 TO V (4)
    MOVE "isothermal_work_compression" TO WS-LABEL
    CALL STATIC "rm_comp_isothermal_work_compression" USING BY VALUE V (1) V (2) V (3) V (4)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE C-ISO TO WS-WANT
    PERFORM ROW-RESULT
    MOVE 1.4 TO V (5)
    MOVE 0.78 TO V (6)
    MOVE "isentropic_work_compression" TO WS-LABEL
    CALL STATIC "rm_comp_isentropic_work_compression" USING BY VALUE V (3) V (5) V (1) V (2) V (4) V (6)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE C-ISEN TO WS-WANT
    PERFORM ROW-RESULT
    MOVE 286.8 TO V (7)
    MOVE 54050.0 TO V (8)
    MOVE 432400.0 TO V (9)
    MOVE "isentropic_t_rise_compression" TO WS-LABEL
    CALL STATIC "rm_comp_isentropic_t_rise_compression" USING BY VALUE V (7) V (8) V (9) V (5) V (4)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE C-TR1 TO WS-WANT
    PERFORM ROW-RESULT
    CALL STATIC "rm_comp_isentropic_t_rise_compression" USING BY VALUE V (7) V (8) V (9) V (5) V (6)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE C-TR2 TO WS-WANT
    PERFORM ROW-RESULT
    MOVE "polytropic_exponent" TO WS-LABEL
    CALL STATIC "rm_comp_polytropic_exponent" USING BY VALUE V (5) V (6)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE C-POLY TO WS-WANT
    PERFORM ROW-RESULT
    MOVE "polytropic_efficiency_from_exponent" TO WS-LABEL
    MOVE OUT-D (1) TO V (10)
    CALL STATIC "rm_comp_polytropic_efficiency_from_exponent" USING BY VALUE V (5) V (10)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE 0.78 TO WS-WANT
    PERFORM ROW-RESULT
    MOVE 10.0 TO V (11)
    MOVE "isentropic_efficiency_from_polytropic" TO WS-LABEL
    CALL STATIC "rm_comp_isentropic_efficiency_from_polytropic" USING BY VALUE V (11) V (5) V (6)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE C-ETAS TO WS-WANT
    PERFORM ROW-RESULT
    MOVE OUT-D (1) TO V (12)
    MOVE "polytropic_efficiency_from_isentropic" TO WS-LABEL
    MOVE 1.0E-12 TO WS-TOL
    CALL STATIC "rm_comp_polytropic_efficiency_from_isentropic" USING BY VALUE V (11) V (5) V (12)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE 0.78 TO WS-WANT
    PERFORM ROW-RESULT
    MOVE 1.0E-15 TO WS-TOL
    MOVE 5000.0 TO V (1)
    MOVE 3.0 TO V (2)
    MOVE "compression_power" TO WS-LABEL
    CALL STATIC "rm_comp_compression_power" USING BY VALUE V (1) V (2)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE 15000.0 TO WS-WANT
    PERFORM ROW-RESULT
    MOVE 0.016 TO V (2)
    MOVE 2.0 TO V (3)
    MOVE "compression_power_mass" TO WS-LABEL
    CALL STATIC "rm_comp_compression_power_mass" USING BY VALUE V (1) V (2) V (3)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE 625000.0 TO WS-WANT
    PERFORM ROW-RESULT.

*> The _f32 entry points: each float goes in the low 4 bytes of a COMP-2.
SINGLE-FORMS.
    MOVE 1.4 TO F-1
    MOVE "nozzle_critical_pressure_ratio_f32" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_critical_pressure_ratio_f32" USING BY VALUE S-1
        BY REFERENCE OUT-F-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    IF OUT-F (1) < 0.52 OR OUT-F (1) > 0.54
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL critical pressure ratio single " OUT-F (1)
    END-IF
    MOVE 5000.0 TO F-1
    MOVE 3.0 TO F-2
    MOVE "compression_power_f32" TO WS-LABEL
    CALL STATIC "rm_comp_compression_power_f32" USING BY VALUE S-1 S-2
        BY REFERENCE OUT-F-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    IF OUT-F (1) NOT = 15000.0
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL compression power single " OUT-F (1)
    END-IF.

INVALID-INPUTS.
    MOVE 1.4 TO V (1)
    MOVE -1.0 TO V (2)
    MOVE 1.0E6 TO V (3)
    MOVE 300.0 TO V (4)
    MOVE 287.0 TO V (5)
    MOVE 0.001 TO V (6)
    MOVE 0.5 TO V (7)
    MOVE 0.0 TO V (8)
    MOVE "nozzle_mass_flow_parameter" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_mass_flow_parameter" USING BY VALUE V (2) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_choked_flow_parameter" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_choked_flow_parameter" USING BY VALUE V (7)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_critical_pressure_ratio" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_critical_pressure_ratio" USING BY VALUE V (7)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    IF RM-FIELD (1:5) NOT = "gamma"
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL bad k is not named"
    END-IF
    MOVE "nozzle_mass_flow" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_mass_flow" USING BY VALUE V (8) V (1) V (3) V (4) V (1) V (5)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_choked_mass_flow" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_choked_mass_flow" USING BY VALUE V (6) V (2) V (4) V (1) V (5)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_throat_area_for_mass_flow" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_throat_area_for_mass_flow" USING BY VALUE V (8) V (3) V (4) V (1) V (5)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_thrust_coefficient" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_thrust_coefficient" USING BY VALUE V (7) V (7) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_thrust" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_thrust" USING BY VALUE V (2) V (3) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_characteristic_velocity" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_characteristic_velocity" USING BY VALUE V (2) V (1) V (5)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_specific_impulse" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_specific_impulse" USING BY VALUE V (1) V (2)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_discharge_mass_flow" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_discharge_mass_flow" USING BY VALUE V (6) V (3) V (4) V (3) V (1) V (5) V (8)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_pressure_ratios" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_pressure_ratios" USING BY VALUE V (7) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "nozzle_shock_location" TO WS-LABEL
    MOVE 2.0 TO V (9)
    MOVE 0.95 TO V (10)
    CALL STATIC "rm_comp_nozzle_shock_location" USING BY VALUE V (9) V (10) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    MOVE FUNCTION MOD(WS-STATUS, 256) TO WS-KIND
    IF WS-KIND NOT = RM-NO-VALUE
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL expected NoValue, status " WS-STATUS ": nozzle_shock_location"
    END-IF
    MOVE "nozzle_regime" TO WS-LABEL
    CALL STATIC "rm_comp_nozzle_regime" USING BY VALUE V (2) V (7) V (1)
        BY REFERENCE OUT-I RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "isothermal_work_compression" TO WS-LABEL
    CALL STATIC "rm_comp_isothermal_work_compression" USING BY VALUE V (8) V (3) V (4) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    IF RM-FIELD (1:2) NOT = "p1"
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL bad p1 is not named"
    END-IF
    MOVE 1.0 TO V (9)
    MOVE "isentropic_work_compression" TO WS-LABEL
    CALL STATIC "rm_comp_isentropic_work_compression" USING BY VALUE V (4) V (9) V (3) V (3) V (9) V (7)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "isentropic_t_rise_compression" TO WS-LABEL
    CALL STATIC "rm_comp_isentropic_t_rise_compression" USING BY VALUE V (4) V (3) V (3) V (1) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "polytropic_exponent" TO WS-LABEL
    CALL STATIC "rm_comp_polytropic_exponent" USING BY VALUE V (1) V (8)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "polytropic_efficiency_from_exponent" TO WS-LABEL
    CALL STATIC "rm_comp_polytropic_efficiency_from_exponent" USING BY VALUE V (9) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "isentropic_efficiency_from_polytropic" TO WS-LABEL
    CALL STATIC "rm_comp_isentropic_efficiency_from_polytropic" USING BY VALUE V (2) V (1) V (7)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "polytropic_efficiency_from_isentropic" TO WS-LABEL
    CALL STATIC "rm_comp_polytropic_efficiency_from_isentropic" USING BY VALUE V (1) V (1) V (8)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "compression_power" TO WS-LABEL
    CALL STATIC "rm_comp_compression_power" USING BY VALUE V (3) V (2)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "compression_power_mass" TO WS-LABEL
    CALL STATIC "rm_comp_compression_power_mass" USING BY VALUE V (3) V (8) V (1)
        BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE 0.693 TO PI-SG
    MOVE 277.15 TO PI-T-AVG
    MOVE 160000.0 TO PI-LENGTH
    MOVE 0.34 TO PI-DIAMETER
    MOVE 9.0E6 TO PI-P1
    MOVE 9.0E6 TO PI-P2
    MOVE 1.0 TO PI-Z-AVG PI-EFFICIENCY
    MOVE 1.0E-5 TO PI-VISCOSITY
    MOVE 288.7 TO PI-T-STD
    MOVE 101325.0 TO PI-P-STD
    MOVE 0 TO WS-FORMULA
    MOVE "pipeline_flow" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_flow" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    IF RM-FIELD (1:2) NOT = "p2"
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL bad p2 is not named"
    END-IF
    MOVE "pipeline_flow_all" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_flow_all" USING BY REFERENCE PIPE-IN
        OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "pipeline_inlet_pressure" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_inlet_pressure" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE V (2) BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "pipeline_outlet_pressure" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_outlet_pressure" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE V (2) BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "pipeline_length" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_length" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE V (2) BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID
    MOVE "pipeline_diameter" TO WS-LABEL
    CALL STATIC "rm_comp_pipeline_diameter" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN
        BY VALUE V (2) BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
    PERFORM CHECK-INVALID.

*> Each function of the two headers has a "### name" section in the README of this folder.
COVERAGE.
    MOVE "cobol/README.md" TO WS-PATH
    MOVE 0 TO WS-EOF WS-HEADING-COUNT
    OPEN INPUT FIXTURE
    PERFORM UNTIL WS-EOF = 1
        READ FIXTURE
            AT END MOVE 1 TO WS-EOF
            NOT AT END
                IF FIXTURE-LINE (1:4) = "### " AND WS-HEADING-COUNT < 600
                    ADD 1 TO WS-HEADING-COUNT
                    MOVE FIXTURE-LINE (5:) TO WS-HEADING (WS-HEADING-COUNT)
                END-IF
        END-READ
    END-PERFORM
    CLOSE FIXTURE
    MOVE 0 TO WS-N
    MOVE "capi/include/ricemath_fluid_compressible_nozzle_pipeline.h" TO WS-PATH
    PERFORM READ-HEADER
    IF WS-N < 29
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL the nozzle header lists " WS-N " functions, expected at least 29"
    END-IF
    MOVE 0 TO WS-N
    MOVE "capi/include/ricemath_fluid_compressible_pipe_flow.h" TO WS-PATH
    PERFORM READ-HEADER
    IF WS-N < 6
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL the pipe flow header lists " WS-N " functions, expected at least 6"
    END-IF.

READ-HEADER.
    MOVE 0 TO WS-EOF
    OPEN INPUT FIXTURE
    PERFORM UNTIL WS-EOF = 1
        READ FIXTURE
            AT END MOVE 1 TO WS-EOF
            NOT AT END PERFORM ONE-HEADER-LINE
        END-READ
    END-PERFORM
    CLOSE FIXTURE.

ONE-HEADER-LINE.
    IF FIXTURE-LINE (1:16) NOT = "int32_t rm_comp_"
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WS-NAME
    UNSTRING FIXTURE-LINE (17:) DELIMITED BY "(" INTO WS-NAME
    END-UNSTRING
    MOVE FUNCTION LENGTH(FUNCTION TRIM(WS-NAME)) TO WS-POS
    IF WS-POS > 4 AND WS-NAME (WS-POS - 3:4) = "_f32"
        EXIT PARAGRAPH
    END-IF
    ADD 1 TO WS-N
    MOVE 0 TO WS-FOUND
    PERFORM VARYING WS-K FROM 1 BY 1 UNTIL WS-K > WS-HEADING-COUNT
        IF WS-HEADING (WS-K) = WS-NAME
            MOVE 1 TO WS-FOUND
        END-IF
    END-PERFORM
    IF WS-FOUND = 0
        ADD 1 TO WS-FAILURES
        DISPLAY "FAIL not in cobol/README.md: " FUNCTION TRIM(WS-NAME)
    END-IF.
