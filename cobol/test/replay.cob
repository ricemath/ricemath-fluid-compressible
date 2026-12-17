*> Replays tests/fixtures/values.tsv and values_f32.tsv of the repository through the C library.
*> Run from the repository root. Route O: |y - o| <= k * eps * scale.
*> nan and inf are built from their IEEE 754 bytes (little-endian machine).
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.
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
01 WS-PATH      PIC X(64).
01 WS-SINGLE    PIC 9 VALUE 0.
01 WS-EOF       PIC 9 VALUE 0.
01 WS-HEADER    PIC 9 VALUE 1.
01 WS-ROWS      PIC 9(9) VALUE 0.
01 WS-FAILURES  PIC 9(9) VALUE 0.
01 WS-TAB       PIC X VALUE X"09".
01 WS-CELL.
   05 WS-C1     PIC X(64).
   05 WS-C2     PIC X(64).
   05 WS-C3     PIC X(64).
   05 WS-C4     PIC X(64).
   05 WS-C5     PIC X(64).
   05 WS-C6     PIC X(64).
   05 WS-C7     PIC X(64).
   05 WS-C8     PIC X(64).
   05 WS-C9     PIC X(64).
   05 WS-C10    PIC X(64).
   05 WS-C11    PIC X(64).
   05 WS-C12    PIC X(64).
01 WS-TEXT      PIC X(64).
01 WS-VALUE     COMP-2.
01 WS-BYTES REDEFINES WS-VALUE PIC X(8).
01 WS-G         COMP-2.
01 WS-A1        COMP-2.
01 WS-A2        COMP-2.
01 WS-OUT       COMP-2.
01 WS-O         COMP-2.
01 WS-SCALE     COMP-2.
01 WS-K         COMP-2.
01 WS-EPS       COMP-2.
01 WS-BOUND     COMP-2.
01 WS-DIFF      COMP-2.
01 WS-BRANCH    PIC S9(9) COMP-5.
01 WS-STATUS    PIC S9(9) COMP-5.
01 WS-KIND      PIC S9(9) COMP-5.
01 WS-I         PIC 9(4).
01 WS-NAME      PIC X(43).
01 WS-NAMES-DATA.
   05 FILLER PIC X(43) VALUE "isentropic_temperature_ratio".
   05 FILLER PIC X(43) VALUE "isentropic_pressure_ratio".
   05 FILLER PIC X(43) VALUE "isentropic_density_ratio".
   05 FILLER PIC X(43) VALUE "isentropic_area_ratio".
   05 FILLER PIC X(43) VALUE "isentropic_mach_from_temperature_ratio".
   05 FILLER PIC X(43) VALUE "isentropic_mach_from_pressure_ratio".
   05 FILLER PIC X(43) VALUE "isentropic_mach_from_density_ratio".
   05 FILLER PIC X(43) VALUE "isentropic_mach_from_area_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_mach".
   05 FILLER PIC X(43) VALUE "normal_shock_pressure_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_density_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_temperature_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_total_pressure_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_pitot_ratio".
   05 FILLER PIC X(43) VALUE "oblique_shock_deflection".
   05 FILLER PIC X(43) VALUE "oblique_shock_downstream_mach".
   05 FILLER PIC X(43) VALUE "oblique_shock_max_deflection".
   05 FILLER PIC X(43) VALUE "oblique_shock_max_deflection_wave_angle".
   05 FILLER PIC X(43) VALUE "oblique_shock_sonic_wave_angle".
   05 FILLER PIC X(43) VALUE "oblique_shock_sonic_deflection".
   05 FILLER PIC X(43) VALUE "prandtl_meyer_angle".
   05 FILLER PIC X(43) VALUE "prandtl_meyer_max_angle".
   05 FILLER PIC X(43) VALUE "prandtl_meyer_mach".
   05 FILLER PIC X(43) VALUE "expansion_fan_mach".
   05 FILLER PIC X(43) VALUE "mach_angle".
   05 FILLER PIC X(43) VALUE "fanno_temperature_ratio".
   05 FILLER PIC X(43) VALUE "fanno_pressure_ratio".
   05 FILLER PIC X(43) VALUE "fanno_density_ratio".
   05 FILLER PIC X(43) VALUE "fanno_velocity_ratio".
   05 FILLER PIC X(43) VALUE "fanno_total_pressure_ratio".
   05 FILLER PIC X(43) VALUE "fanno_friction_parameter".
   05 FILLER PIC X(43) VALUE "rayleigh_pressure_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_temperature_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_density_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_velocity_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_total_temperature_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_total_pressure_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_mach_from_pressure_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_mach_from_density_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_mach_from_temperature_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_mach_from_total_pressure_ratio".
   05 FILLER PIC X(43) VALUE "normal_shock_mach_from_downstream_mach".
   05 FILLER PIC X(43) VALUE "fanno_mach_from_temperature_ratio".
   05 FILLER PIC X(43) VALUE "fanno_mach_from_pressure_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_mach_from_pressure_ratio".
   05 FILLER PIC X(43) VALUE "fanno_mach_from_friction_parameter".
   05 FILLER PIC X(43) VALUE "fanno_mach_from_total_pressure_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_mach_from_total_temperature_ratio".
   05 FILLER PIC X(43) VALUE "rayleigh_mach_from_total_pressure_ratio".
   05 FILLER PIC X(43) VALUE "oblique_shock_wave_angle".
01 WS-NAMES REDEFINES WS-NAMES-DATA.
   05 WS-FN OCCURS 50 TIMES PIC X(43).
01 WS-SEEN-TABLE.
   05 WS-SEEN OCCURS 50 TIMES PIC 9(9) VALUE 0.
PROCEDURE DIVISION.
MAIN-PARA.
    MOVE "tests/fixtures/values.tsv" TO WS-PATH
    MOVE 0 TO WS-SINGLE
    MOVE 2.220446049250313E-16 TO WS-EPS
    PERFORM REPLAY-FILE
    MOVE "tests/fixtures/values_f32.tsv" TO WS-PATH
    MOVE 1 TO WS-SINGLE
    MOVE 1.1920928955078125E-07 TO WS-EPS
    PERFORM REPLAY-FILE
    IF WS-FAILURES > 0
        DISPLAY "replay: failures: " WS-FAILURES
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "replay: ok"
    STOP RUN.

REPLAY-FILE.
    MOVE 0 TO WS-EOF WS-ROWS
    MOVE 1 TO WS-HEADER
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 50
        MOVE 0 TO WS-SEEN (WS-I)
    END-PERFORM
    OPEN INPUT FIXTURE
    PERFORM UNTIL WS-EOF = 1
        READ FIXTURE
            AT END MOVE 1 TO WS-EOF
            NOT AT END PERFORM ONE-LINE
        END-READ
    END-PERFORM
    CLOSE FIXTURE
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 50
        IF WS-SEEN (WS-I) = 0
            DISPLAY "no rows of " FUNCTION TRIM(WS-FN (WS-I)) " in " FUNCTION TRIM(WS-PATH)
            ADD 1 TO WS-FAILURES
        END-IF
    END-PERFORM
    DISPLAY FUNCTION TRIM(WS-PATH) " rows: " WS-ROWS.

ONE-LINE.
    IF FIXTURE-LINE (1:1) = "#"
        EXIT PARAGRAPH
    END-IF
    IF WS-HEADER = 1
        MOVE 0 TO WS-HEADER
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WS-CELL
    UNSTRING FIXTURE-LINE DELIMITED BY WS-TAB INTO
        WS-C1 WS-C2 WS-C3 WS-C4 WS-C5 WS-C6 WS-C7 WS-C8 WS-C9 WS-C10 WS-C11 WS-C12
    END-UNSTRING
    ADD 1 TO WS-ROWS
    MOVE WS-C1 TO WS-NAME
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 50
        IF WS-FN (WS-I) = WS-NAME
            ADD 1 TO WS-SEEN (WS-I)
        END-IF
    END-PERFORM
    MOVE 0 TO WS-G WS-A1 WS-A2
    MOVE WS-C2 TO WS-TEXT
    IF WS-TEXT NOT = "-"
        PERFORM PARSE-NUMBER
        MOVE WS-VALUE TO WS-G
    END-IF
    MOVE WS-C4 TO WS-TEXT
    IF WS-TEXT NOT = "-"
        PERFORM PARSE-NUMBER
        MOVE WS-VALUE TO WS-A1
    END-IF
    MOVE WS-C5 TO WS-TEXT
    IF WS-TEXT NOT = "-"
        PERFORM PARSE-NUMBER
        MOVE WS-VALUE TO WS-A2
    END-IF
    MOVE 0 TO WS-BRANCH
    IF WS-C3 = "supersonic" OR WS-C3 = "strong"
        MOVE 1 TO WS-BRANCH
    END-IF
    MOVE 0 TO WS-OUT
    CALL "RMCALL" USING WS-NAME WS-SINGLE WS-G WS-A1 WS-A2 WS-BRANCH WS-OUT WS-STATUS RM-DETAIL
    MOVE FUNCTION MOD(WS-STATUS, 256) TO WS-KIND
    IF WS-STATUS < 0
        PERFORM FAIL-ROW
        MOVE "unknown function" TO WS-WHY
    ELSE IF WS-C6 = "NoValue"
        IF WS-KIND NOT = RM-NO-VALUE
            PERFORM FAIL-ROW
            DISPLAY "  expected NoValue, status " WS-STATUS
        END-IF
    ELSE IF WS-C6 (1:13) = "InvalidInput:"
        IF WS-KIND NOT = RM-INVALID-INPUT
            PERFORM FAIL-ROW
            DISPLAY "  expected InvalidInput, status " WS-STATUS
        ELSE IF RM-FIELD NOT = WS-C6 (14:)
            PERFORM FAIL-ROW
            DISPLAY "  wrong input name " FUNCTION TRIM(RM-FIELD)
        END-IF
        END-IF
    ELSE IF WS-STATUS NOT = 0
        PERFORM FAIL-ROW
        DISPLAY "  unexpected status " WS-STATUS
    ELSE
        MOVE WS-C7 TO WS-TEXT
        PERFORM PARSE-NUMBER
        MOVE WS-VALUE TO WS-O
        MOVE WS-C9 TO WS-TEXT
        PERFORM PARSE-NUMBER
        MOVE WS-VALUE TO WS-SCALE
        MOVE WS-C10 TO WS-TEXT
        PERFORM PARSE-NUMBER
        MOVE WS-VALUE TO WS-K
        COMPUTE WS-DIFF = FUNCTION ABS(WS-OUT - WS-O)
        COMPUTE WS-BOUND = WS-K * WS-EPS * WS-SCALE
        IF NOT (WS-DIFF <= WS-BOUND)
            PERFORM FAIL-ROW
            DISPLAY "  outside the bound: out " WS-OUT " oracle " WS-O
        END-IF
    END-IF
    END-IF
    END-IF
    END-IF.

PARSE-NUMBER.
    EVALUATE FUNCTION TRIM(WS-TEXT)
    WHEN "nan"
        MOVE X"000000000000F87F" TO WS-BYTES
    WHEN "inf"
        MOVE X"000000000000F07F" TO WS-BYTES
    WHEN "-inf"
        MOVE X"000000000000F0FF" TO WS-BYTES
    WHEN OTHER
        COMPUTE WS-VALUE = FUNCTION NUMVAL-F(WS-TEXT)
    END-EVALUATE.

FAIL-ROW.
    ADD 1 TO WS-FAILURES
    IF WS-FAILURES <= 20
        DISPLAY "FAIL " FUNCTION TRIM(WS-C1) " gamma=" FUNCTION TRIM(WS-C2) " " FUNCTION TRIM(WS-C3)
            " a1=" FUNCTION TRIM(WS-C4) " a2=" FUNCTION TRIM(WS-C5)
    END-IF.
