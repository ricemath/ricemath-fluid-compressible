# ricemath_fluid_compressible, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/pages/under-construction.md#vb)

This library calculates compressible flow of a gas: the flow of a gas that moves so fast that its density changes. It covers isentropic flow, normal and oblique shock waves, expansion fans, flow in a duct with friction (Fanno flow) and flow with heating (Rayleigh flow).

The COBOL binding calls the C library of this project with `CALL STATIC`. The source folder is [cobol/](https://github.com/ricemath/ricemath-fluid-compressible/tree/main/cobol).

## Install

You need GnuCOBOL 3 or later (`cobc`) and the Rust tool `cargo`. These commands are for Linux.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-fluid-compressible.git
cd ricemath-fluid-compressible
cargo build --release -p ricemath-fluid-compressible-capi
```

2. Compile your program. Name the copybook folder with `-I`, and link the C library:

```sh
cobc -x -free -I cobol/copy cobol/example/quickstart.cob -o quickstart \
  -L target/release -lricemath_fluid_compressible_capi
```

3. Tell the program where the C library is, and run it:

```sh
LD_LIBRARY_PATH=target/release ./quickstart
```

## Example

This program finds the pressure rise and the Mach number behind a normal shock at Mach 2 in air. Then it gives a wrong input on purpose.

```cobol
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
01 WS-SHOW    PIC 9.9999.
PROCEDURE DIVISION.
    CALL STATIC "rm_comp_normal_shock_pressure_ratio" USING
        BY VALUE WS-GAMMA BY VALUE WS-MACH
        BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
        RETURNING WS-STATUS
    IF WS-STATUS NOT = RM-OK
        DISPLAY "pressure ratio failed"
        STOP RUN RETURNING 1
    END-IF
    MOVE WS-OUT TO WS-SHOW
    DISPLAY "pressure ratio:  " WS-SHOW
    CALL STATIC "rm_comp_normal_shock_mach" USING
        BY VALUE WS-GAMMA BY VALUE WS-MACH
        BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
        RETURNING WS-STATUS
    IF WS-STATUS NOT = RM-OK
        DISPLAY "downstream Mach failed"
        STOP RUN RETURNING 1
    END-IF
    MOVE WS-OUT TO WS-SHOW
    DISPLAY "downstream Mach: " WS-SHOW
    CALL STATIC "rm_comp_normal_shock_mach" USING
        BY VALUE WS-GAMMA BY VALUE WS-BAD
        BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
        RETURNING WS-STATUS
    DISPLAY "status:          " WS-STATUS
    INSPECT RM-FIELD REPLACING ALL LOW-VALUE BY SPACE
    DISPLAY "input at fault:  " FUNCTION TRIM(RM-FIELD)
    STOP RUN.
```

Output:

<!-- expected output of cobol/example/quickstart.cob -->
```text
pressure ratio:  4.5000
downstream Mach: 0.5773
status:          +0000000513
input at fault:  mach
```

The C library ends the name in `RM-FIELD` with a NUL byte, so the example turns each NUL into a space first. The picture `WS-SHOW` cuts the digits that it cannot show, so 0.57735 shows as 0.5773.

## How to read an error

Each call returns a status in `WS-STATUS`. A status of `RM-OK` (0) means success. Any other value is an error. Then `WS-OUT` has no result.

The low 8 bits of the status are the kind of error. The bits above them are the number of the refused argument. The first argument is 0. In the example, 513 is 2 times 256 plus 1: kind 1 (`RM-INVALID-INPUT`) and argument 2, which is `mach`.

| Kind | Meaning |
| --- | --- |
| `RM-INVALID-INPUT` (1) | An input is outside its range. |
| `RM-NO-VALUE` (2) | The inputs are valid, but no finite result exists. |
| `RM-NO-CONVERGENCE` (3) | The solver did not finish. |
| `RM-NULL-POINTER` (4) | A pointer argument is null. |
| `RM-PANIC` (5) | The library failed inside. |
| `RM-UNKNOWN-ERROR` (6) | An error that this version does not know. |
| `RM-BAD-STD-DEV` (7) | A standard deviation of a measured call is bad. |
| `RM-BAD-CORRELATION` (8) | A correlation table of a measured call is bad. |
| `RM-UNAVAILABLE` (9) | A measured call has no result for these inputs. |

To learn more, read the record `RM-DETAIL` after the call. `RM-FIELD` is the name of the refused input. `RM-REASON` is a short text.

## Numbers and constants

All real inputs and results are `COMP-2` (a double). Pass them `BY VALUE`. Pass the result and `RM-DETAIL` `BY REFERENCE`. `WS-STATUS` is `PIC S9(9) COMP-5`. A regime or branch input is `PIC S9(9) COMP-5` and passed `BY VALUE`: use `RM-SUBSONIC` or `RM-SUPERSONIC` for a regime, and `RM-WEAK` or `RM-STRONG` for a branch. All angles are in radians. The copybook `cobol/copy/RMCOMP.cpy` holds these constants and the record `RM-DETAIL`.

## Functions

Each call below names its C function. Declare `WS-OUT` as `COMP-2` and use the copybook `RMCOMP` for `RM-DETAIL`. In each call, the names `WS-GAMMA`, `WS-MACH` and so on are your own `COMP-2` fields.

### fanno_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with friction.

```cobol
CALL STATIC "rm_comp_fanno_density_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit). It goes in `WS-OUT`.

### fanno_density_ratio_u

**In plain words:** Gives the same density ratio as [fanno_density_ratio](#fanno_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-FANNO-DENSITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_density_ratio](#fanno_density_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_friction_parameter

**In plain words:** Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.

```cobol
CALL STATIC "rm_comp_fanno_friction_parameter" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit). It goes in `WS-OUT`.

### fanno_friction_parameter_u

**In plain words:** Gives the same friction parameter as [fanno_friction_parameter](#fanno_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-FANNO-FRICTION-PARAMETER-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_friction_parameter](#fanno_friction_parameter), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with friction.

```cobol
CALL STATIC "rm_comp_fanno_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). It goes in `WS-OUT`.

### fanno_pressure_ratio_u

**In plain words:** Gives the same pressure ratio as [fanno_pressure_ratio](#fanno_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-FANNO-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_pressure_ratio](#fanno_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_temperature_ratio

**In plain words:** Tells you how the gas temperature compares with its value at Mach 1 in a duct with friction.

```cobol
CALL STATIC "rm_comp_fanno_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). It goes in `WS-OUT`.

### fanno_temperature_ratio_u

**In plain words:** Gives the same temperature ratio as [fanno_temperature_ratio](#fanno_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-FANNO-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_temperature_ratio](#fanno_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with friction. It shows how much pressure friction has taken.

```cobol
CALL STATIC "rm_comp_fanno_total_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). It goes in `WS-OUT`.

### fanno_total_pressure_ratio_u

**In plain words:** Gives the same total pressure ratio as [fanno_total_pressure_ratio](#fanno_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-FANNO-TOTAL-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_total_pressure_ratio](#fanno_total_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with friction.

```cobol
CALL STATIC "rm_comp_fanno_velocity_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit). It goes in `WS-OUT`.

### fanno_velocity_ratio_u

**In plain words:** Gives the same velocity ratio as [fanno_velocity_ratio](#fanno_velocity_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-FANNO-VELOCITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_velocity_ratio](#fanno_velocity_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_mach_from_friction_parameter

**In plain words:** Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.

```cobol
CALL STATIC "rm_comp_fanno_mach_from_friction_parameter" USING BY VALUE WS-GAMMA BY VALUE WS-VALUE BY VALUE WS-REGIME
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `value` (no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.
- `regime` (`RM-SUBSONIC` or `RM-SUPERSONIC`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose. It goes in `WS-OUT`.

### fanno_mach_from_friction_parameter_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the friction parameter is a measured number.

`CALL STATIC RM-FANNO-MACH-FROM-FRICTION-PARAMETER-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_mach_from_friction_parameter](#fanno_mach_from_friction_parameter), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `value`. The regime or branch code goes BY VALUE after `RM-CORR-PTR`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

```cobol
CALL STATIC "rm_comp_fanno_mach_from_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite and above 0.

**Result:** The Mach number (no unit). It goes in `WS-OUT`.

### fanno_mach_from_pressure_ratio_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the pressure ratio is a measured number.

`CALL STATIC RM-FANNO-MACH-FROM-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_mach_from_pressure_ratio](#fanno_mach_from_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the temperature compared with its value at Mach 1.

```cobol
CALL STATIC "rm_comp_fanno_mach_from_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T/T*, the temperature over that at Mach 1. It is finite, above 0 and below (gamma + 1) / 2.

**Result:** The Mach number (no unit). It goes in `WS-OUT`.

### fanno_mach_from_temperature_ratio_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the temperature ratio is a measured number.

`CALL STATIC RM-FANNO-MACH-FROM-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_mach_from_temperature_ratio](#fanno_mach_from_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### fanno_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

```cobol
CALL STATIC "rm_comp_fanno_mach_from_total_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO BY VALUE WS-REGIME
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 1.
- `regime` (`RM-SUBSONIC` or `RM-SUPERSONIC`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose. It goes in `WS-OUT`.

### fanno_mach_from_total_pressure_ratio_u

**In plain words:** Gives the same Mach number as [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the total pressure ratio is a measured number.

`CALL STATIC RM-FANNO-MACH-FROM-TOTAL-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [fanno_mach_from_total_pressure_ratio](#fanno_mach_from_total_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. The regime or branch code goes BY VALUE after `RM-CORR-PTR`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_area_ratio

**In plain words:** Tells you how large the flow area must be at a given Mach number, compared with the narrowest area (the throat, where the Mach number is 1). You need it to size a nozzle.

```cobol
CALL STATIC "rm_comp_isentropic_area_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio A/A*, the flow area over the throat area (no unit). It goes in `WS-OUT`.

### isentropic_area_ratio_u

**In plain words:** Gives the same area ratio as [isentropic_area_ratio](#isentropic_area_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-ISENTROPIC-AREA-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_area_ratio](#isentropic_area_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_density_ratio

**In plain words:** Tells you how much less dense the moving gas is than the same gas at rest. You need it to find the gas density along a flow.

```cobol
CALL STATIC "rm_comp_isentropic_density_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio rho0/rho, the stagnation density over the local density (no unit). It goes in `WS-OUT`.

### isentropic_density_ratio_u

**In plain words:** Gives the same density ratio as [isentropic_density_ratio](#isentropic_density_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-ISENTROPIC-DENSITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_density_ratio](#isentropic_density_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_pressure_ratio

**In plain words:** Tells you how much lower the pressure is in the moving gas than in the same gas at rest. You need it to find the pressure along a nozzle from the pressure in the tank.

```cobol
CALL STATIC "rm_comp_isentropic_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p, the stagnation pressure over the local pressure (no unit). It goes in `WS-OUT`.

### isentropic_pressure_ratio_u

**In plain words:** Gives the same pressure ratio as [isentropic_pressure_ratio](#isentropic_pressure_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-ISENTROPIC-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_pressure_ratio](#isentropic_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_temperature_ratio

**In plain words:** Tells you how much colder the moving gas is than the same gas at rest. You need it to find the gas temperature from the temperature in the tank.

```cobol
CALL STATIC "rm_comp_isentropic_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T, the stagnation temperature over the local temperature (no unit). It goes in `WS-OUT`.

### isentropic_temperature_ratio_u

**In plain words:** Gives the same temperature ratio as [isentropic_temperature_ratio](#isentropic_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the Mach number is a measured number.

`CALL STATIC RM-ISENTROPIC-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_temperature_ratio](#isentropic_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in a nozzle when you know its area compared with the throat. One area ratio fits two Mach numbers, so you choose one.

```cobol
CALL STATIC "rm_comp_isentropic_mach_from_area_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO BY VALUE WS-REGIME
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): A/A*, the flow area over the throat area. It is finite and at least 1.
- `regime` (`RM-SUBSONIC` or `RM-SUPERSONIC`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose. It goes in `WS-OUT`.

### isentropic_mach_from_density_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank density to local density.

```cobol
CALL STATIC "rm_comp_isentropic_mach_from_density_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho0/rho, the stagnation density over the local density. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0. It goes in `WS-OUT`.

### isentropic_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank pressure to local pressure. You need it when you measure two pressures and want the speed.

```cobol
CALL STATIC "rm_comp_isentropic_mach_from_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p, the stagnation pressure over the local pressure. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0. It goes in `WS-OUT`.

### isentropic_mach_from_pressure_ratio_u

**In plain words:** Gives the same Mach number as [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio) (isentropic mach from pressure ratio) and also the standard deviation from the standard deviations of gamma and of the pressure ratio p0/p. The slope is exact and is not finite at ratio = 1, where the call gives an error.

`CALL STATIC RM-ISENTROPIC-MACH-FROM-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_mach_from_pressure_ratio](#isentropic_mach_from_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_mach_from_temperature_ratio

**In plain words:** Tells you the Mach number when you know the ratio of tank temperature to local temperature. You need it when you measure two temperatures and want the speed.

```cobol
CALL STATIC "rm_comp_isentropic_mach_from_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T, the stagnation temperature over the local temperature. It is finite and at least 1.

**Result:** The Mach number (no unit), at least 0. It goes in `WS-OUT`.

### isentropic_mach_from_temperature_ratio_u

**In plain words:** Gives the same Mach number as [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma or the stagnation temperature ratio is a measured number.

`CALL STATIC RM-ISENTROPIC-MACH-FROM-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_mach_from_temperature_ratio](#isentropic_mach_from_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_density_ratio

**In plain words:** Tells you how much denser the gas gets across a straight shock.

```cobol
CALL STATIC "rm_comp_normal_shock_density_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio rho2/rho1, the density after the shock over the density before it (no unit). It goes in `WS-OUT`.

### normal_shock_mach

**In plain words:** Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.

```cobol
CALL STATIC "rm_comp_normal_shock_mach" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio the Mach number after the shock (no unit). It goes in `WS-OUT`.

### normal_shock_pitot_ratio

**In plain words:** Tells you what a Pitot tube (a probe that faces the flow) reads behind a shock, compared with the pressure before the shock. You need it to turn a Pitot reading into a Mach number.

```cobol
CALL STATIC "rm_comp_normal_shock_pitot_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p1, the stagnation pressure after the shock over the pressure before it (no unit). It goes in `WS-OUT`.

### normal_shock_pressure_ratio

**In plain words:** Tells you how much the pressure rises across a straight shock. You need it to find the load on a surface behind a shock.

```cobol
CALL STATIC "rm_comp_normal_shock_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p2/p1, the pressure after the shock over the pressure before it (no unit). It goes in `WS-OUT`.

### normal_shock_temperature_ratio

**In plain words:** Tells you how much hotter the gas gets across a straight shock. Use absolute temperatures with the result.

```cobol
CALL STATIC "rm_comp_normal_shock_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio T2/T1, the temperature after the shock over the temperature before it (no unit). It goes in `WS-OUT`.

### normal_shock_total_pressure_ratio

**In plain words:** Tells you how much of the stagnation pressure a straight shock destroys. A value near 1 means a small loss.

```cobol
CALL STATIC "rm_comp_normal_shock_total_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.

**Result:** The ratio p02/p01, the stagnation pressure after the shock over that before it (no unit). It goes in `WS-OUT`.

### normal_shock_mach_from_density_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the density jump.

```cobol
CALL STATIC "rm_comp_normal_shock_mach_from_density_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): rho2/rho1, the density after the shock over that before it. It is finite, at least 1 and below (gamma + 1) / (gamma - 1).

**Result:** The Mach number before the shock (no unit), at least 1. It goes in `WS-OUT`.

### normal_shock_mach_from_downstream_mach

**In plain words:** Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.

```cobol
CALL STATIC "rm_comp_normal_shock_mach_from_downstream_mach" USING BY VALUE WS-GAMMA BY VALUE WS-MACH2
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach2` (no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.

**Result:** The Mach number before the shock (no unit), at least 1. It goes in `WS-OUT`.

### normal_shock_mach_from_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the pressure jump.

```cobol
CALL STATIC "rm_comp_normal_shock_mach_from_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p2/p1, the pressure after the shock over that before it. It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1. It goes in `WS-OUT`.

### normal_shock_mach_from_temperature_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know the temperature jump.

```cobol
CALL STATIC "rm_comp_normal_shock_mach_from_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T2/T1, the temperature after the shock over that before it (absolute temperatures). It is finite and at least 1.

**Result:** The Mach number before the shock (no unit), at least 1. It goes in `WS-OUT`.

### normal_shock_mach_from_total_pressure_ratio

**In plain words:** Tells you how fast the flow was before a straight shock, when you know how much stagnation pressure it lost.

```cobol
CALL STATIC "rm_comp_normal_shock_mach_from_total_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p02/p01, the stagnation pressure after the shock over that before it. It is finite, above 0 and at most 1.

**Result:** The Mach number before the shock (no unit), at least 1. It goes in `WS-OUT`.

### oblique_shock_deflection

**In plain words:** Tells you how far a slanted shock turns the flow, when you know the angle of the shock. You need it to find the wedge angle behind a shock.

```cobol
CALL STATIC "rm_comp_oblique_shock_deflection" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-BETA
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The flow turning angle (radian). It goes in `WS-OUT`.

### oblique_shock_downstream_mach

**In plain words:** Tells you how fast the gas moves behind a slanted shock, when you know the angle of the shock.

```cobol
CALL STATIC "rm_comp_oblique_shock_downstream_mach" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-BETA
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `beta` (radian): the angle between the shock wave and the flow direction. It is finite, greater than 0 and at most pi / 2.

**Result:** The Mach number after the shock (no unit). It goes in `WS-OUT`.

### oblique_shock_max_deflection

**In plain words:** Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).

```cobol
CALL STATIC "rm_comp_oblique_shock_max_deflection" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The largest turning angle (radian). It goes in `WS-OUT`.

### oblique_shock_max_deflection_wave_angle

**In plain words:** Tells you the angle of the shock when the turn is the largest one possible.

```cobol
CALL STATIC "rm_comp_oblique_shock_max_deflection_wave_angle" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at the largest turn. It goes in `WS-OUT`.

### oblique_shock_sonic_deflection

**In plain words:** Tells you the turn at which the flow behind a slanted shock is exactly at Mach 1.

```cobol
CALL STATIC "rm_comp_oblique_shock_sonic_deflection" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The turning angle (radian) at which the Mach number after the shock is 1. It goes in `WS-OUT`.

### oblique_shock_sonic_wave_angle

**In plain words:** Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.

```cobol
CALL STATIC "rm_comp_oblique_shock_sonic_wave_angle" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The shock angle (radian) at which the Mach number after the shock is 1. It goes in `WS-OUT`.

### oblique_shock_wave_angle

**In plain words:** Tells you the angle of the shock that a wedge makes, when you know the wedge turn. One turn fits two shocks, a weak one and a strong one, so you choose one.

```cobol
CALL STATIC "rm_comp_oblique_shock_wave_angle" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-THETA BY VALUE WS-BRANCH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.
- `theta` (radian): the angle by which the flow turns. It is finite and at least 0.
- `branch` (`RM-WEAK` or `RM-STRONG`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** The shock angle (radian) of the branch that you chose. It goes in `WS-OUT`.

### expansion_fan_mach

**In plain words:** Tells you the Mach number after a flow turns around a convex corner. You need it to find the speed after the corner.

```cobol
CALL STATIC "rm_comp_expansion_fan_mach" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-TURN
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the Mach number before the corner. It is finite and at least 1.
- `turn` (radian): the angle of the corner. It is finite and at least 0.

**Result:** The Mach number after the corner (no unit). It goes in `WS-OUT`.

### mach_angle

**In plain words:** Tells you the angle of the faint wave that a supersonic flow makes. You need it to see how far a disturbance reaches.

```cobol
CALL STATIC "rm_comp_mach_angle" USING BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Mach angle (radian). It is pi / 2 at Mach 1. It goes in `WS-OUT`.

### prandtl_meyer_angle

**In plain words:** Tells you how far a flow has turned from Mach 1 to reach a given Mach number in an expansion. You need it to compute the speed after a corner.

```cobol
CALL STATIC "rm_comp_prandtl_meyer_angle" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 1.

**Result:** The Prandtl-Meyer angle (radian). It is 0 at Mach 1. It goes in `WS-OUT`.

### prandtl_meyer_mach

**In plain words:** Tells you the Mach number that goes with a given Prandtl-Meyer angle.

```cobol
CALL STATIC "rm_comp_prandtl_meyer_mach" USING BY VALUE WS-GAMMA BY VALUE WS-NU
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `nu` (radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.

**Result:** The Mach number (no unit), at least 1. It goes in `WS-OUT`.

### prandtl_meyer_max_angle

**In plain words:** Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.

```cobol
CALL STATIC "rm_comp_prandtl_meyer_max_angle" USING BY VALUE WS-GAMMA
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.

**Result:** The limit angle (radian). It goes in `WS-OUT`.

### rayleigh_density_ratio

**In plain words:** Tells you how the density compares with its value at Mach 1 in a duct with heating.

```cobol
CALL STATIC "rm_comp_rayleigh_density_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.

**Result:** The ratio rho/rho*, the density over the density at Mach 1 (no unit). It goes in `WS-OUT`.

### rayleigh_pressure_ratio

**In plain words:** Tells you how the pressure compares with its value at Mach 1 in a duct with heating.

```cobol
CALL STATIC "rm_comp_rayleigh_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p/p*, the pressure over the pressure at Mach 1 (no unit). It goes in `WS-OUT`.

### rayleigh_temperature_ratio

**In plain words:** Tells you how the temperature compares with its value at Mach 1 in a duct with heating.

```cobol
CALL STATIC "rm_comp_rayleigh_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T/T*, the temperature over the temperature at Mach 1 (no unit). It goes in `WS-OUT`.

### rayleigh_total_pressure_ratio

**In plain words:** Tells you how the stagnation pressure compares with its value at Mach 1 in a duct with heating.

```cobol
CALL STATIC "rm_comp_rayleigh_total_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio p0/p0*, the stagnation pressure over that at Mach 1 (no unit). It goes in `WS-OUT`.

### rayleigh_total_temperature_ratio

**In plain words:** Tells you how much heat the flow can still take before it reaches Mach 1. It compares the stagnation temperature with its value at Mach 1.

```cobol
CALL STATIC "rm_comp_rayleigh_total_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio T0/T0*, the stagnation temperature over that at Mach 1 (no unit). It goes in `WS-OUT`.

### rayleigh_velocity_ratio

**In plain words:** Tells you how the gas speed compares with its value at Mach 1 in a duct with heating.

```cobol
CALL STATIC "rm_comp_rayleigh_velocity_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `mach` (no unit): the flow speed divided by the speed of sound. It is finite and at least 0.

**Result:** The ratio u/u*, the speed over the speed at Mach 1 (no unit). It goes in `WS-OUT`.

### rayleigh_mach_from_pressure_ratio

**In plain words:** Tells you the Mach number when you know the pressure compared with its value at Mach 1.

```cobol
CALL STATIC "rm_comp_rayleigh_mach_from_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p/p*, the pressure over that at Mach 1. It is finite, above 0 and below gamma + 1.

**Result:** The Mach number (no unit). It goes in `WS-OUT`.

### rayleigh_mach_from_total_pressure_ratio

**In plain words:** Tells you the Mach number when you know the stagnation pressure compared with its value at Mach 1. One value fits two Mach numbers, so you choose one.

```cobol
CALL STATIC "rm_comp_rayleigh_mach_from_total_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO BY VALUE WS-REGIME
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): p0/p0*, the stagnation pressure over that at Mach 1. It is finite and at least 0. The branch gives the range.
- `regime` (`RM-SUBSONIC` or `RM-SUPERSONIC`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose. It goes in `WS-OUT`.

### rayleigh_mach_from_total_temperature_ratio

**In plain words:** Tells you the Mach number when you know how close the stagnation temperature is to its value at Mach 1. One value fits two Mach numbers, so you choose one.

```cobol
CALL STATIC "rm_comp_rayleigh_mach_from_total_temperature_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-RATIO BY VALUE WS-REGIME
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.
- `ratio` (no unit): T0/T0*, the stagnation temperature over that at Mach 1. It is finite and at least 0. The branch gives the upper limit.
- `regime` (`RM-SUBSONIC` or `RM-SUPERSONIC`): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.

**Result:** The Mach number (no unit) on the branch that you chose. It goes in `WS-OUT`.

### expansion_fan_mach_u

**In plain words:** Gives the same result as [expansion_fan_mach](#expansion_fan_mach) (the Mach number after an expansion turn) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, turn are measured numbers.

`CALL STATIC RM-EXPANSION-FAN-MACH-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [expansion_fan_mach](#expansion_fan_mach), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `turn`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### mach_angle_u

**In plain words:** Gives the same result as [mach_angle](#mach_angle) (the Mach angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when mach are measured numbers.

`CALL STATIC RM-MACH-ANGLE-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [mach_angle](#mach_angle), in the same order and units: `RM-VALUES(1)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### prandtl_meyer_angle_u

**In plain words:** Gives the same result as [prandtl_meyer_angle](#prandtl_meyer_angle) (the Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-PRANDTL-MEYER-ANGLE-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [prandtl_meyer_angle](#prandtl_meyer_angle), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### prandtl_meyer_mach_u

**In plain words:** Gives the same result as [prandtl_meyer_mach](#prandtl_meyer_mach) (the Mach number for a Prandtl-Meyer angle) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, nu are measured numbers.

`CALL STATIC RM-PRANDTL-MEYER-MACH-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [prandtl_meyer_mach](#prandtl_meyer_mach), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `nu`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### prandtl_meyer_max_angle_u

**In plain words:** Gives the same result as [prandtl_meyer_max_angle](#prandtl_meyer_max_angle) (the largest Prandtl-Meyer angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma are measured numbers.

`CALL STATIC RM-PRANDTL-MEYER-MAX-ANGLE-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [prandtl_meyer_max_angle](#prandtl_meyer_max_angle), in the same order and units: `RM-VALUES(1)` is `gamma`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_density_ratio_u

**In plain words:** Gives the same result as [rayleigh_density_ratio](#rayleigh_density_ratio) (the density ratio rho/rho*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-RAYLEIGH-DENSITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_density_ratio](#rayleigh_density_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_pressure_ratio](#rayleigh_pressure_ratio) (the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-RAYLEIGH-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_pressure_ratio](#rayleigh_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_temperature_ratio_u

**In plain words:** Gives the same result as [rayleigh_temperature_ratio](#rayleigh_temperature_ratio) (the temperature ratio T/T*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-RAYLEIGH-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_temperature_ratio](#rayleigh_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_velocity_ratio_u

**In plain words:** Gives the same result as [rayleigh_velocity_ratio](#rayleigh_velocity_ratio) (the velocity ratio V/V*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-RAYLEIGH-VELOCITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_velocity_ratio](#rayleigh_velocity_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_mach_from_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio) (the Mach number from the pressure ratio p/p*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-RAYLEIGH-MACH-FROM-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_mach_from_pressure_ratio](#rayleigh_mach_from_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_mach_from_total_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio) (the Mach number from the total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-RAYLEIGH-MACH-FROM-TOTAL-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_mach_from_total_pressure_ratio](#rayleigh_mach_from_total_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. The regime or branch code goes BY VALUE after `RM-CORR-PTR`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_mach_from_total_temperature_ratio_u

**In plain words:** Gives the same result as [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio) (the Mach number from the total temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-RAYLEIGH-MACH-FROM-TOTAL-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_mach_from_total_temperature_ratio](#rayleigh_mach_from_total_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. The regime or branch code goes BY VALUE after `RM-CORR-PTR`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_total_pressure_ratio_u

**In plain words:** Gives the same result as [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio) (the total pressure ratio p0/p0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-RAYLEIGH-TOTAL-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_total_pressure_ratio](#rayleigh_total_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### rayleigh_total_temperature_ratio_u

**In plain words:** Gives the same result as [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio) (the total temperature ratio T0/T0*) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-RAYLEIGH-TOTAL-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [rayleigh_total_temperature_ratio](#rayleigh_total_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_mach_from_area_ratio_u

**In plain words:** Gives the same result as [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio) (isentropic mach from area ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-ISENTROPIC-MACH-FROM-AREA-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_mach_from_area_ratio](#isentropic_mach_from_area_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. The regime or branch code goes BY VALUE after `RM-CORR-PTR`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### isentropic_mach_from_density_ratio_u

**In plain words:** Gives the same result as [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio) (isentropic mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-ISENTROPIC-MACH-FROM-DENSITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [isentropic_mach_from_density_ratio](#isentropic_mach_from_density_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_density_ratio_u

**In plain words:** Gives the same result as [normal_shock_density_ratio](#normal_shock_density_ratio) (density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-DENSITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_density_ratio](#normal_shock_density_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_mach_from_density_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio) (normal shock mach from density ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-MACH-FROM-DENSITY-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_mach_from_density_ratio](#normal_shock_mach_from_density_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_mach_from_downstream_mach_u

**In plain words:** Gives the same result as [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach) (normal shock mach from downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach2 are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-MACH-FROM-DOWNSTREAM-MACH-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_mach_from_downstream_mach](#normal_shock_mach_from_downstream_mach), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach2`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_mach_from_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio) (normal shock mach from pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-MACH-FROM-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_mach_from_pressure_ratio](#normal_shock_mach_from_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_mach_from_temperature_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio) (normal shock mach from temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-MACH-FROM-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_mach_from_temperature_ratio](#normal_shock_mach_from_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_mach_from_total_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio) (normal shock mach from total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, ratio are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-MACH-FROM-TOTAL-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_mach_from_total_pressure_ratio](#normal_shock_mach_from_total_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `ratio`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_mach_u

**In plain words:** Gives the same result as [normal_shock_mach](#normal_shock_mach) (downstream Mach number) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-MACH-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_mach](#normal_shock_mach), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_pitot_ratio_u

**In plain words:** Gives the same result as [normal_shock_pitot_ratio](#normal_shock_pitot_ratio) (Pitot pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-PITOT-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_pitot_ratio](#normal_shock_pitot_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_pressure_ratio](#normal_shock_pressure_ratio) (static pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_pressure_ratio](#normal_shock_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_temperature_ratio_u

**In plain words:** Gives the same result as [normal_shock_temperature_ratio](#normal_shock_temperature_ratio) (temperature ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-TEMPERATURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_temperature_ratio](#normal_shock_temperature_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### normal_shock_total_pressure_ratio_u

**In plain words:** Gives the same result as [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio) (total pressure ratio) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-NORMAL-SHOCK-TOTAL-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [normal_shock_total_pressure_ratio](#normal_shock_total_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### oblique_shock_deflection_u

**In plain words:** Gives the same result as [oblique_shock_deflection](#oblique_shock_deflection) (deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-DEFLECTION-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_deflection](#oblique_shock_deflection), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `beta`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### oblique_shock_downstream_mach_u

**In plain words:** Gives the same result as [oblique_shock_downstream_mach](#oblique_shock_downstream_mach) (downstream mach) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-DOWNSTREAM-MACH-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_downstream_mach](#oblique_shock_downstream_mach), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `beta`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### oblique_shock_max_deflection_u

**In plain words:** Gives the same result as [oblique_shock_max_deflection](#oblique_shock_max_deflection) (largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-MAX-DEFLECTION-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_max_deflection](#oblique_shock_max_deflection), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### oblique_shock_max_deflection_wave_angle_u

**In plain words:** Gives the same result as [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle) (the wave angle of the largest attached deflection (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-MAX-DEFLECTION-WAVE-ANGLE-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_max_deflection_wave_angle](#oblique_shock_max_deflection_wave_angle), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### oblique_shock_sonic_deflection_u

**In plain words:** Gives the same result as [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection) (the deflection at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-SONIC-DEFLECTION-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_sonic_deflection](#oblique_shock_sonic_deflection), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### oblique_shock_sonic_wave_angle_u

**In plain words:** Gives the same result as [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle) (the wave angle at which the flow behind the shock is at Mach 1 (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-SONIC-WAVE-ANGLE-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_sonic_wave_angle](#oblique_shock_sonic_wave_angle), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### oblique_shock_wave_angle_u

**In plain words:** Gives the same result as [oblique_shock_wave_angle](#oblique_shock_wave_angle) (the wave angle (radians) for a deflection) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, theta are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-WAVE-ANGLE-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_wave_angle](#oblique_shock_wave_angle), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `theta`. The regime or branch code goes BY VALUE after `RM-CORR-PTR`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### conical_shock_flow_taylor_maccoll

**In plain words:** Tells you the cone shape and surface flow that fit a known shock angle around a sharp cone pointed into the flow.

```cobol
CALL STATIC "rm_comp_conical_shock_flow_taylor_maccoll" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-BETA
    BY REFERENCE WS-OUT-TAB BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.
- `beta` (radian): the angle of the shock wave, from the Mach angle to pi/2.

**Result:** Three numbers in `WS-OUT-TAB(1)` to `WS-OUT-TAB(3)`: the cone half angle (radian), the Mach number at the cone surface, and the pressure ratio of the cone surface to the upstream gas. `WS-OUT-TAB` is a table of 3 `COMP-2` items.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### conical_shock_flow_taylor_maccoll_u

**In plain words:** Gives the same result as [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll) (the cone angle, surface Mach number and surface pressure ratio of a conical shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

`CALL STATIC RM-CONICAL-SHOCK-FLOW-TAYLOR-MACCOLL-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUTS-ITEM(1) BY REFERENCE RM-GRAD(1) BY REFERENCE RM-COV(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [conical_shock_flow_taylor_maccoll](#conical_shock_flow_taylor_maccoll), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `beta`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The values of the plain call in `RM-OUTS-VALUE(k)` and their standard deviations in `RM-OUTS-STD-DEV(k)`, for k from 1 to `RM-CONICAL-SHOCK-FLOW-TAYLOR-MACCOLL-U-OUTS`. `RM-GRAD` holds the gradient of result k by input i at position (k-1) times N plus i, and `RM-COV` holds the K by K covariance. A result without a correct deviation is NaN with a note in `RM-OUTS-NOTE`.

### conical_shock_max_cone_angle_taylor_maccoll

**In plain words:** Tells you the widest sharp cone whose shock can remain attached at the given speed.

```cobol
CALL STATIC "rm_comp_conical_shock_max_cone_angle_taylor_maccoll" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.

**Result:** The largest cone half angle (radian) for which the shock stays attached. It goes in `WS-OUT`.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### conical_shock_max_cone_angle_taylor_maccoll_u

**In plain words:** Gives the same result as [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll) (the largest attached cone half angle (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

`CALL STATIC RM-CONICAL-SHOCK-MAX-CONE-ANGLE-TAYLOR-MACCOLL-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [conical_shock_max_cone_angle_taylor_maccoll](#conical_shock_max_cone_angle_taylor_maccoll), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### conical_shock_wave_angle_taylor_maccoll

**In plain words:** Tells you the shock angle around a sharp cone when you know the cone half angle.

```cobol
CALL STATIC "rm_comp_conical_shock_wave_angle_taylor_maccoll" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-THETA BY VALUE WS-BRANCH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.
- `theta` (radian): the cone half angle, positive and not more than the attached maximum.
- `branch` (`RM-WEAK` or `RM-STRONG`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** The wave angle (radian) of the branch that you chose. It goes in `WS-OUT`.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### conical_shock_wave_angle_taylor_maccoll_u

**In plain words:** Gives the same result as [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll) (the wave angle of a conical shock (radians)) and also the standard deviation that the standard deviations of the inputs cause. Use it when the inputs are measured numbers.

`CALL STATIC RM-CONICAL-SHOCK-WAVE-ANGLE-TAYLOR-MACCOLL-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY VALUE WS-BRANCH BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [conical_shock_wave_angle_taylor_maccoll](#conical_shock_wave_angle_taylor_maccoll), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `theta`. `RM-CORR-PTR` is `NULL` or the address of a correlation table. The branch code is a plain number that follows `RM-CORR-PTR`.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### shock_polar_velocity

**In plain words:** Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.

```cobol
CALL STATIC "rm_comp_shock_polar_velocity" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-BETA
    BY REFERENCE WS-OUT-TAB BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.
- `beta` (radian): the angle of the shock wave, from the Mach angle to pi/2.

**Result:** Two numbers in `WS-OUT-TAB(1)` and `WS-OUT-TAB(2)`: the velocity behind the shock along the flow and across the flow, each divided by the upstream speed (no unit). `WS-OUT-TAB` is a table of 2 `COMP-2` items.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### shock_polar_velocity_u

**In plain words:** Gives the same result as [shock_polar_velocity](#shock_polar_velocity) (the two velocity values of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

`CALL STATIC RM-SHOCK-POLAR-VELOCITY-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUTS-ITEM(1) BY REFERENCE RM-GRAD(1) BY REFERENCE RM-COV(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [shock_polar_velocity](#shock_polar_velocity), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `beta`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The values of the plain call in `RM-OUTS-VALUE(k)` and their standard deviations in `RM-OUTS-STD-DEV(k)`, for k from 1 to `RM-SHOCK-POLAR-VELOCITY-U-OUTS`. `RM-GRAD` holds the gradient of result k by input i at position (k-1) times N plus i, and `RM-COV` holds the K by K covariance. A result without a correct deviation is NaN with a note in `RM-OUTS-NOTE`.

### shock_polar_pressure

**In plain words:** Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.

```cobol
CALL STATIC "rm_comp_shock_polar_pressure" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-BETA
    BY REFERENCE WS-OUT-TAB BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.
- `beta` (radian): the angle of the shock wave, from the Mach angle to pi/2.

**Result:** Two numbers in `WS-OUT-TAB(1)` and `WS-OUT-TAB(2)`: the flow deflection (radian) and the static pressure ratio p2/p1 (no unit). `WS-OUT-TAB` is a table of 2 `COMP-2` items.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### shock_polar_pressure_u

**In plain words:** Gives the same result as [shock_polar_pressure](#shock_polar_pressure) (the deflection and the pressure ratio of the shock polar) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, beta are measured numbers.

`CALL STATIC RM-SHOCK-POLAR-PRESSURE-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUTS-ITEM(1) BY REFERENCE RM-GRAD(1) BY REFERENCE RM-COV(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [shock_polar_pressure](#shock_polar_pressure), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `beta`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The values of the plain call in `RM-OUTS-VALUE(k)` and their standard deviations in `RM-OUTS-STD-DEV(k)`, for k from 1 to `RM-SHOCK-POLAR-PRESSURE-U-OUTS`. `RM-GRAD` holds the gradient of result k by input i at position (k-1) times N plus i, and `RM-COV` holds the K by K covariance. A result without a correct deviation is NaN with a note in `RM-OUTS-NOTE`.

### oblique_shock_regular_reflection

**In plain words:** Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.

```cobol
CALL STATIC "rm_comp_oblique_shock_regular_reflection" USING BY VALUE WS-GAMMA BY VALUE WS-MACH BY VALUE WS-BETA BY VALUE WS-BRANCH
    BY REFERENCE WS-OUT-TAB BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.
- `beta` (radian): the angle of the incident shock wave, from the Mach angle to pi/2.
- `branch` (`RM-WEAK` or `RM-STRONG`): which of the two possible shocks you want. The weak shock is the usual one.

**Result:** Six numbers in `WS-OUT-TAB(1)` to `WS-OUT-TAB(6)`: the turning angle (radian), the Mach number between the shocks, the angle of the reflected wave (radian), the wall angle (radian), the downstream Mach number, and the pressure ratio p3/p1 (no unit). `WS-OUT-TAB` is a table of 6 `COMP-2` items.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### oblique_shock_regular_reflection_u

**In plain words:** Gives the same result as [oblique_shock_regular_reflection](#oblique_shock_regular_reflection) (the state after a regular reflection of an oblique shock) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, mach, incident_beta are measured numbers.

`CALL STATIC RM-OBLIQUE-SHOCK-REGULAR-REFLECTION-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUTS-ITEM(1) BY REFERENCE RM-GRAD(1) BY REFERENCE RM-COV(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [oblique_shock_regular_reflection](#oblique_shock_regular_reflection), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`, `RM-VALUES(3)` is `beta`. `RM-CORR-PTR` is `NULL` or the address of a correlation table. The branch code is a plain number that follows `RM-CORR-PTR`.

**Result:** The values of the plain call in `RM-OUTS-VALUE(k)` and their standard deviations in `RM-OUTS-STD-DEV(k)`, for k from 1 to `RM-OBLIQUE-SHOCK-REGULAR-REFLECTION-U-OUTS`. `RM-GRAD` holds the gradient of result k by input i at position (k-1) times N plus i, and `RM-COV` holds the K by K covariance. A result without a correct deviation is NaN with a note in `RM-OUTS-NOTE`.

### end_wall_reflected_shock_pressure_ratio

**In plain words:** Tells you how much a moving shock raises the pressure again when it reflects from the closed end of a tube.

```cobol
CALL STATIC "rm_comp_end_wall_reflected_shock_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-MACH
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.

**Result:** The pressure ratio p5/p2 across the reflected shock (no unit). It goes in `WS-OUT`.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### end_wall_reflected_shock_pressure_ratio_u

**In plain words:** Gives the same result as [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio) (the pressure ratio at the closed end of a tube) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, incident_mach are measured numbers.

`CALL STATIC RM-END-WALL-REFLECTED-SHOCK-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [end_wall_reflected_shock_pressure_ratio](#end_wall_reflected_shock_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `mach`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### vibrational_gamma

**In plain words:** Tells you how molecular vibration changes the way a hot gas stores heat.

```cobol
CALL STATIC "rm_comp_vibrational_gamma" USING BY VALUE WS-GAMMA BY VALUE WS-THETA-V BY VALUE WS-TEMP
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `theta_v` (kelvin): the vibration temperature of the gas, positive and finite.
- `temperature` (kelvin): the static temperature, positive and finite.

**Result:** The local ratio of specific heats (no unit). It goes in `WS-OUT`.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### vibrational_gamma_u

**In plain words:** Gives the same result as [vibrational_gamma](#vibrational_gamma) (the ratio of specific heats of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, temperature are measured numbers.

`CALL STATIC RM-VIBRATIONAL-GAMMA-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [vibrational_gamma](#vibrational_gamma), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `theta_v`, `RM-VALUES(3)` is `temperature`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### vibrational_isentropic_mach

**In plain words:** Tells you the speed of a hot gas from its temperature drop while allowing the molecules to store energy in vibration.

```cobol
CALL STATIC "rm_comp_vibrational_isentropic_mach" USING BY VALUE WS-GAMMA BY VALUE WS-THETA-V BY VALUE WS-TOTAL-TEMP BY VALUE WS-TEMP
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `theta_v` (kelvin): the vibration temperature of the gas, positive and finite.
- `total_temperature` (kelvin): the total temperature, positive and finite.
- `temperature` (kelvin): the static temperature, positive and finite.

**Result:** The Mach number (no unit). It goes in `WS-OUT`.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### vibrational_isentropic_mach_u

**In plain words:** Gives the same result as [vibrational_isentropic_mach](#vibrational_isentropic_mach) (the Mach number from the static and the total temperature of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

`CALL STATIC RM-VIBRATIONAL-ISENTROPIC-MACH-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [vibrational_isentropic_mach](#vibrational_isentropic_mach), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `theta_v`, `RM-VALUES(3)` is `total_temperature`, `RM-VALUES(4)` is `temperature`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### vibrational_isentropic_pressure_ratio

**In plain words:** Tells you how pressure changes between a hot gas at rest and the moving gas while allowing molecular vibration.

```cobol
CALL STATIC "rm_comp_vibrational_isentropic_pressure_ratio" USING BY VALUE WS-GAMMA BY VALUE WS-THETA-V BY VALUE WS-TOTAL-TEMP BY VALUE WS-TEMP
    BY REFERENCE WS-OUT BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `theta_v` (kelvin): the vibration temperature of the gas, positive and finite.
- `total_temperature` (kelvin): the total temperature, positive and finite.
- `temperature` (kelvin): the static temperature, positive and finite.

**Result:** The stagnation-to-static pressure ratio p0/p (no unit). It goes in `WS-OUT`.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### vibrational_isentropic_pressure_ratio_u

**In plain words:** Gives the same result as [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio) (the isentropic pressure ratio of the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, total_temperature, temperature are measured numbers.

`CALL STATIC RM-VIBRATIONAL-ISENTROPIC-PRESSURE-RATIO-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUT BY REFERENCE RM-GRAD(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [vibrational_isentropic_pressure_ratio](#vibrational_isentropic_pressure_ratio), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `theta_v`, `RM-VALUES(3)` is `total_temperature`, `RM-VALUES(4)` is `temperature`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The value of the plain call in `RM-OUT-VALUE`, its standard deviation in `RM-OUT-STD-DEV`, and the gradient in `RM-GRAD(i)`.

### vibrational_normal_shock

**In plain words:** Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.

```cobol
CALL STATIC "rm_comp_vibrational_normal_shock" USING BY VALUE WS-GAMMA BY VALUE WS-THETA-V BY VALUE WS-MACH BY VALUE WS-TEMP
    BY REFERENCE WS-OUT-TAB BY REFERENCE RM-DETAIL
    RETURNING WS-STATUS
```

**Inputs:**
- `gamma` (no unit): the ratio of specific heats of the gas, finite and greater than 1.
- `theta_v` (kelvin): the vibration temperature of the gas, positive and finite.
- `mach` (no unit): the flow speed divided by the speed of sound, finite and at least 1.
- `temperature` (kelvin): the static temperature, positive and finite.

**Result:** Three numbers in `WS-OUT-TAB(1)` to `WS-OUT-TAB(3)`: the downstream-to-upstream pressure, density and temperature ratios (no unit). `WS-OUT-TAB` is a table of 3 `COMP-2` items.

**Errors:** a wrong input gives `RM-INVALID-INPUT` and the name of the input in `RM-FIELD`. A case with no answer gives `RM-NO-VALUE`. A failed call leaves the result unchanged.

### vibrational_normal_shock_u

**In plain words:** Gives the same result as [vibrational_normal_shock](#vibrational_normal_shock) (the three ratios across a normal shock in the vibrating gas) and also the standard deviation that the standard deviations of the inputs cause. Use it when gamma, theta_v, mach, temperature are measured numbers.

`CALL STATIC RM-VIBRATIONAL-NORMAL-SHOCK-U USING BY REFERENCE RM-VALUES(1) BY REFERENCE RM-STD-DEVS(1) BY VALUE RM-CORR-PTR BY REFERENCE RM-OUTS-ITEM(1) BY REFERENCE RM-GRAD(1) BY REFERENCE RM-COV(1) BY REFERENCE RM-DETAIL RETURNING WS-STATUS`

**Inputs:** the values and standard deviations of the inputs of [vibrational_normal_shock](#vibrational_normal_shock), in the same order and units: `RM-VALUES(1)` is `gamma`, `RM-VALUES(2)` is `theta_v`, `RM-VALUES(3)` is `mach`, `RM-VALUES(4)` is `temperature`. `RM-CORR-PTR` is `NULL` or the address of a correlation table.

**Result:** The values of the plain call in `RM-OUTS-VALUE(k)` and their standard deviations in `RM-OUTS-STD-DEV(k)`, for k from 1 to `RM-VIBRATIONAL-NORMAL-SHOCK-U-OUTS`. `RM-GRAD` holds the gradient of result k by input i at position (k-1) times N plus i, and `RM-COV` holds the K by K covariance. A result without a correct deviation is NaN with a note in `RM-OUTS-NOTE`.

### nozzle_mass_flow_parameter

**In plain words:** Gives the dimensionless mass flow of the gas at a Mach number. Multiply it by the area and the stagnation pressure and divide by the square root of R times T0 to get kg/s.

- **Call:** `CALL STATIC "rm_comp_nozzle_mass_flow_parameter"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_mass_flow_parameter_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `mach` (no unit): finite and at least 0. - `k` (no unit): ratio of specific heats, finite and greater than 1.

  | Name | Unit |
  | --- | --- |
  | `mach` | no unit |
  | `k` | no unit |

- **Result:** The dimensionless mass flow (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 2 TO D-1
MOVE 1.4 TO D-2
CALL STATIC "rm_comp_nozzle_mass_flow_parameter" USING BY VALUE D-1 D-2 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.405766788964
```

### nozzle_choked_flow_parameter

**In plain words:** Gives the dimensionless mass flow of a throat at Mach 1.

- **Call:** `CALL STATIC "rm_comp_nozzle_choked_flow_parameter"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_choked_flow_parameter_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `k` (no unit): finite and greater than 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |

- **Result:** The dimensionless choked mass flow (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 1.4 TO D-1
CALL STATIC "rm_comp_nozzle_choked_flow_parameter" USING BY VALUE D-1 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.684731456377
```

### nozzle_mass_flow

**In plain words:** Gives the mass flow through an area at a Mach number.

- **Call:** `CALL STATIC "rm_comp_nozzle_mass_flow"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_mass_flow_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `area` (m^2), `p0` (Pa), `t0` (K): greater than 0. - `mach` (no unit): at least 0. - `k` (no unit): greater than 1; `r` (J/(kg K)): greater than 0.

  | Name | Unit |
  | --- | --- |
  | `area` | m^2 |
  | `mach` | no unit |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The mass flow in kg/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 0.001 TO D-1
MOVE 1 TO D-2
MOVE 1000000 TO D-3
MOVE 300 TO D-4
MOVE 1.4 TO D-5
MOVE 287.05 TO D-6
CALL STATIC "rm_comp_nozzle_mass_flow" USING BY VALUE D-1 D-2 D-3 D-4 D-5 D-6 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 2.33335531551
```

### nozzle_choked_mass_flow

**In plain words:** Gives the mass flow of a choked throat: the largest flow that the stagnation state and the throat area allow.

- **Call:** `CALL STATIC "rm_comp_nozzle_choked_mass_flow"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_choked_mass_flow_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `throat_area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `throat_area` | m^2 |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The mass flow in kg/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 0.001 TO D-1
MOVE 1000000 TO D-2
MOVE 300 TO D-3
MOVE 1.4 TO D-4
MOVE 287.05 TO D-5
CALL STATIC "rm_comp_nozzle_choked_mass_flow" USING BY VALUE D-1 D-2 D-3 D-4 D-5 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 2.33335531551
```

### nozzle_throat_area_for_mass_flow

**In plain words:** Gives the throat area that passes a wanted choked mass flow.

- **Call:** `CALL STATIC "rm_comp_nozzle_throat_area_for_mass_flow"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_throat_area_for_mass_flow_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `mdot` (kg/s), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `mdot` | kg/s |
  | `p0` | Pa |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The throat area in m^2.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 2 TO D-1
MOVE 1000000 TO D-2
MOVE 300 TO D-3
MOVE 1.4 TO D-4
MOVE 287.05 TO D-5
CALL STATIC "rm_comp_nozzle_throat_area_for_mass_flow" USING BY VALUE D-1 D-2 D-3 D-4 D-5 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.000857134782133
```

### nozzle_critical_pressure_ratio

**In plain words:** Gives the pressure ratio p/p0 at which a nozzle chokes.

- **Call:** `CALL STATIC "rm_comp_nozzle_critical_pressure_ratio"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_critical_pressure_ratio_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |

- **Result:** The critical ratio p*/p0 (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 1.4 TO D-1
CALL STATIC "rm_comp_nozzle_critical_pressure_ratio" USING BY VALUE D-1 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.528281787717
```

### nozzle_thrust_coefficient

**In plain words:** Gives the thrust coefficient F/(p0 A*) of a nozzle with the supersonic design solution.

- **Call:** `CALL STATIC "rm_comp_nozzle_thrust_coefficient"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_thrust_coefficient_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `area_ratio` (no unit): at least 1. - `ambient_pressure_ratio` (no unit): pa/p0, at least 0 (0 is vacuum). - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `ambient_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** The thrust coefficient (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 2 TO D-1
MOVE 0.05 TO D-2
MOVE 1.4 TO D-3
CALL STATIC "rm_comp_nozzle_thrust_coefficient" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 1.35760009695
```

### nozzle_thrust

**In plain words:** Gives the thrust from the thrust coefficient.

- **Call:** `CALL STATIC "rm_comp_nozzle_thrust"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_thrust_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `throat_area` (m^2) and `p0` (Pa): greater than 0. - `coefficient` (no unit): finite.

  | Name | Unit |
  | --- | --- |
  | `throat_area` | m^2 |
  | `p0` | Pa |
  | `coefficient` | 1 |

- **Result:** The thrust in N.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 0.001 TO D-1
MOVE 1000000 TO D-2
MOVE 1.5 TO D-3
CALL STATIC "rm_comp_nozzle_thrust" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 1500
```

### nozzle_characteristic_velocity

**In plain words:** Gives the characteristic velocity c* of the gas in the chamber.

- **Call:** `CALL STATIC "rm_comp_nozzle_characteristic_velocity"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_characteristic_velocity_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `t0` (K), `r` (J/(kg K)): greater than 0. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `t0` | K |
  | `k` | no unit |
  | `r` | J/(kg K) |

- **Result:** The characteristic velocity in m/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 3000 TO D-1
MOVE 1.2 TO D-2
MOVE 400 TO D-3
CALL STATIC "rm_comp_nozzle_characteristic_velocity" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 1689.11713807
```

### nozzle_specific_impulse

**In plain words:** Gives the specific impulse in seconds from the thrust coefficient and the characteristic velocity.

- **Call:** `CALL STATIC "rm_comp_nozzle_specific_impulse"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_specific_impulse_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `thrust_coefficient` (no unit): finite. - `characteristic_velocity` (m/s): greater than 0.

  | Name | Unit |
  | --- | --- |
  | `thrust_coefficient` | 1 |
  | `characteristic_velocity` | m/s |

- **Result:** The specific impulse in seconds.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 1.5 TO D-1
MOVE 1689 TO D-2
CALL STATIC "rm_comp_nozzle_specific_impulse" USING BY VALUE D-1 D-2 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 258.345102558
```

### nozzle_discharge_mass_flow

**In plain words:** Gives the mass flow of a convergent nozzle or an orifice from the back pressure, and tells whether it is choked.

- **Call:** `CALL STATIC "rm_comp_nozzle_discharge_mass_flow"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_discharge_mass_flow_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `area` (m^2), `p0` (Pa), `t0` (K), `r` (J/(kg K)): greater than 0. - `back_pressure` (Pa): greater than 0 and at most `p0`. - `k` (no unit): greater than 1; `discharge_coefficient`: greater than 0 (1 for the ideal nozzle).

  | Name | Unit |
  | --- | --- |
  | `area` | m^2 |
  | `p0` | Pa |
  | `t0` | K |
  | `back_pressure` | Pa |
  | `k` | no unit |
  | `r` | J/(kg K) |
  | `discharge_coefficient` | no unit |

- **Result:** The pair (mass flow in kg/s, choked). `out` holds 2 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 0.001 TO D-1
MOVE 1000000 TO D-2
MOVE 300 TO D-3
MOVE 800000 TO D-4
MOVE 1.4 TO D-5
MOVE 287.05 TO D-6
MOVE 0.9 TO D-7
CALL STATIC "rm_comp_nozzle_discharge_mass_flow" USING BY VALUE D-1 D-2 D-3 D-4 D-5 D-6 D-7 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 1.7195051015, 0
```

### nozzle_pressure_ratios

**In plain words:** Gives the three exit pressure ratios p/p0 that mark the regimes of a convergent-divergent nozzle.

- **Call:** `CALL STATIC "rm_comp_nozzle_pressure_ratios"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_pressure_ratios_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `area_ratio` (no unit): exit area over throat area, at least 1. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `k` | no unit |

- **Result:** The triple (r1, r2, r3) (no unit). `out` holds 3 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 2 TO D-1
MOVE 1.4 TO D-2
CALL STATIC "rm_comp_nozzle_pressure_ratios" USING BY VALUE D-1 D-2 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.937162502432, 0.513400727996, 0.0939326457328
```

### nozzle_shock_location

**In plain words:** Finds the normal shock inside the divergent part of a choked nozzle.

- **Call:** `CALL STATIC "rm_comp_nozzle_shock_location"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_shock_location_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `area_ratio` (no unit): at least 1. - `back_pressure_ratio` (no unit): greater than 0 and at most 1; the regime must be `ShockInside`. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `back_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** The tuple (shock Mach number, shock area ratio A/A*, exit Mach number, total pressure ratio across the shock). `out` holds 4 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 2 TO D-1
MOVE 0.6 TO D-2
MOVE 1.4 TO D-3
CALL STATIC "rm_comp_nozzle_shock_location" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 2.0471572961, 1.75574926198, 0.471861371556, 0.69883617976
```

### isothermal_work_compression

**In plain words:** Gives the work to compress a gas at constant temperature.

- **Call:** `CALL STATIC "rm_comp_isothermal_work_compression"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isothermal_work_compression_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `p1`, `p2` (Pa), `t` (K), `z`, all above 0.

  | Name | Unit |
  | --- | --- |
  | `p1` | Pa |
  | `p2` | Pa |
  | `t` | K |
  | `z` | no unit |

- **Result:** Work in J/mol.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 100000 TO D-1
MOVE 1000000 TO D-2
MOVE 300 TO D-3
MOVE 1 TO D-4
CALL STATIC "rm_comp_isothermal_work_compression" USING BY VALUE D-1 D-2 D-3 D-4 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 5743.42730424
```

### isentropic_work_compression

**In plain words:** Gives the work to compress a gas along an isentrope, with the compressor efficiency.

- **Call:** `CALL STATIC "rm_comp_isentropic_work_compression"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isentropic_work_compression_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `t1` (K), `k` above 1, `p1`, `p2` (Pa), `z`, `eta` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `t1` | K |
  | `k` | no unit |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z` | no unit |
  | `eta` | no unit |

- **Result:** Work in J/mol.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 300 TO D-1
MOVE 1.4 TO D-2
MOVE 100000 TO D-3
MOVE 1000000 TO D-4
MOVE 1 TO D-5
MOVE 0.78 TO D-6
CALL STATIC "rm_comp_isentropic_work_compression" USING BY VALUE D-1 D-2 D-3 D-4 D-5 D-6 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 10416.8769864
```

### isentropic_t_rise_compression

**In plain words:** Gives the outlet temperature of a compressor.

- **Call:** `CALL STATIC "rm_comp_isentropic_t_rise_compression"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isentropic_t_rise_compression_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `t1` (K), `p1`, `p2` (Pa), `k` above 1, `eta` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `t1` | K |
  | `p1` | Pa |
  | `p2` | Pa |
  | `k` | no unit |
  | `eta` | no unit |

- **Result:** Outlet temperature in K.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 286.8 TO D-1
MOVE 54050 TO D-2
MOVE 432400 TO D-3
MOVE 1.4 TO D-4
MOVE 0.78 TO D-5
CALL STATIC "rm_comp_isentropic_t_rise_compression" USING BY VALUE D-1 D-2 D-3 D-4 D-5 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 585.162940797
```

### polytropic_exponent

**In plain words:** Gives the polytropic exponent from the polytropic efficiency.

- **Call:** `CALL STATIC "rm_comp_polytropic_exponent"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_polytropic_exponent_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `k` above 1, `eta_p` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |
  | `eta_p` | no unit |

- **Result:** The exponent `n`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 1.4 TO D-1
MOVE 0.78 TO D-2
CALL STATIC "rm_comp_polytropic_exponent" USING BY VALUE D-1 D-2 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 1.57803468208
```

### polytropic_efficiency_from_exponent

**In plain words:** Gives the polytropic efficiency from the exponent (inverse of `polytropic_exponent`).

- **Call:** `CALL STATIC "rm_comp_polytropic_efficiency_from_exponent"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_polytropic_efficiency_from_exponent_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `k` above 1, `n` above 1.

  | Name | Unit |
  | --- | --- |
  | `k` | no unit |
  | `n` | no unit |

- **Result:** `eta_p` in (0, 1].
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 1.4 TO D-1
MOVE 1.5 TO D-2
CALL STATIC "rm_comp_polytropic_efficiency_from_exponent" USING BY VALUE D-1 D-2 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.857142857143
```

### isentropic_efficiency_from_polytropic

**In plain words:** Gives the isentropic efficiency of a compressor from its polytropic efficiency.

- **Call:** `CALL STATIC "rm_comp_isentropic_efficiency_from_polytropic"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isentropic_efficiency_from_polytropic_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_p` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `pressure_ratio` | no unit |
  | `k` | no unit |
  | `eta_p` | no unit |

- **Result:** `eta_s`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 10 TO D-1
MOVE 1.4 TO D-2
MOVE 0.78 TO D-3
CALL STATIC "rm_comp_isentropic_efficiency_from_polytropic" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.702761419126
```

### polytropic_efficiency_from_isentropic

**In plain words:** Gives the polytropic efficiency from the isentropic efficiency.

- **Call:** `CALL STATIC "rm_comp_polytropic_efficiency_from_isentropic"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_polytropic_efficiency_from_isentropic_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `pressure_ratio` above 1, `k` above 1, `eta_s` in (0, 1].

  | Name | Unit |
  | --- | --- |
  | `pressure_ratio` | no unit |
  | `k` | no unit |
  | `eta_s` | no unit |

- **Result:** `eta_p`.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 10 TO D-1
MOVE 1.4 TO D-2
MOVE 0.7 TO D-3
CALL STATIC "rm_comp_polytropic_efficiency_from_isentropic" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.777929219406
```

### compression_power

**In plain words:** Gives the compressor power from the work per mole and the molar flow.

- **Call:** `CALL STATIC "rm_comp_compression_power"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_compression_power_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `work_per_mol` (J/mol), `molar_flow` (mol/s), both above 0.

  | Name | Unit |
  | --- | --- |
  | `work_per_mol` | J/mol |
  | `molar_flow` | mol/s |

- **Result:** Power in W.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 5000 TO D-1
MOVE 3 TO D-2
CALL STATIC "rm_comp_compression_power" USING BY VALUE D-1 D-2 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 15000
```

### compression_power_mass

**In plain words:** Gives the compressor power from the work per mole, the molar mass and the mass flow.

- **Call:** `CALL STATIC "rm_comp_compression_power_mass"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_compression_power_mass_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** `work_per_mol` (J/mol), `molar_mass` (kg/mol), `mass_flow` (kg/s), all above 0.

  | Name | Unit |
  | --- | --- |
  | `work_per_mol` | J/mol |
  | `molar_mass` | kg/mol |
  | `mass_flow` | kg/s |

- **Result:** Power in W.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 5000 TO D-1
MOVE 0.016 TO D-2
MOVE 2 TO D-3
CALL STATIC "rm_comp_compression_power_mass" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 625000
```

### nozzle_regime

**In plain words:** Tells how a convergent-divergent nozzle runs at a given back pressure: subsonic, shock inside, overexpanded, design or underexpanded.

- **Call:** `CALL STATIC "rm_comp_nozzle_regime"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_nozzle_regime_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `area_ratio` (no unit): at least 1. - `back_pressure_ratio` (no unit): greater than 0 and at most 1. - `k` (no unit): greater than 1.

  | Name | Unit |
  | --- | --- |
  | `area_ratio` | no unit |
  | `back_pressure_ratio` | no unit |
  | `k` | no unit |

- **Result:** A `NozzleRegime` value. The result is an integer code: 0 subsonic, 1 shock inside, 2 overexpanded, 3 design, 4 underexpanded.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 2 TO D-1
MOVE 0.6 TO D-2
MOVE 1.4 TO D-3
CALL STATIC "rm_comp_nozzle_regime" USING BY VALUE D-1 D-2 D-3 BY REFERENCE OUT-I RM-DETAIL RETURNING WS-STATUS
*> result = 1
```

### pipeline_flow

**In plain words:** Gives the gas flow in a long pipeline from the named formula (Weymouth, Panhandle A and B, Spitzglass high pressure, Oliphant, Fritzsche, Muller or IGT).

- **Call:** `CALL STATIC "rm_comp_pipeline_flow"` (see the example). PIPE-IN is a group of 11 `COMP-2` items in the order of the C struct `rm_comp_pipeline_input` (passed BY REFERENCE); the formula code is a `PIC S9(9) COMP-5` item BY VALUE.
- **Inputs:** `formula`, and a `PipelineInput` (`PipelineInput::new` sets `t_std` = 288.7 K, `p_std` = 101325 Pa, `z_avg` = 1, `efficiency` = 1, `viscosity` = 1e-5 Pa s): `sg`, `t_avg` (K), `length` (m), `diameter` (m), `p1`, `p2` (Pa, absolute).

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The volume flow in m^3/s at the standard state.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
CALL STATIC "rm_comp_pipeline_flow" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> OUT-D (1..1) = 34.8666199205
```

### pipeline_flow_all

**In plain words:** Gives the flow of all eight formulas at once, in the order of the enum, so you see how far they differ.

- **Call:** `CALL STATIC "rm_comp_pipeline_flow_all"` (see the example). PIPE-IN is a group of 11 `COMP-2` items in the order of the C struct `rm_comp_pipeline_input` (passed BY REFERENCE); the formula code is a `PIC S9(9) COMP-5` item BY VALUE.
- **Inputs:** A `PipelineInput` and `out: &mut [T; 8]`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |

- **Result:** `out` holds the eight flows in m^3/s. `out` holds 8 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
CALL STATIC "rm_comp_pipeline_flow_all" USING BY REFERENCE PIPE-IN BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> OUT-D (1..8) = 34.8666199205, 46.2617605856, 46.0365878585, 29.4267024628, 28.8515145314, 39.421493844, 60.4575872166, 48.9234691619
```

### pipeline_inlet_pressure

**In plain words:** Gives the inlet pressure that carries a given flow with a given outlet pressure.

- **Call:** `CALL STATIC "rm_comp_pipeline_inlet_pressure"` (see the example). PIPE-IN is a group of 11 `COMP-2` items in the order of the C struct `rm_comp_pipeline_input` (passed BY REFERENCE); the formula code is a `PIC S9(9) COMP-5` item BY VALUE.
- **Inputs:** `formula`, a `PipelineInput` (the field `p1` is not used) and the flow `q` in m^3/s at the standard state.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The inlet pressure in Pa.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
CALL STATIC "rm_comp_pipeline_inlet_pressure" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN BY VALUE WS-Q BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> OUT-D (1..1) = 9000000
```

### pipeline_outlet_pressure

**In plain words:** Gives the outlet pressure that results from a given flow and inlet pressure.

- **Call:** `CALL STATIC "rm_comp_pipeline_outlet_pressure"` (see the example). PIPE-IN is a group of 11 `COMP-2` items in the order of the C struct `rm_comp_pipeline_input` (passed BY REFERENCE); the formula code is a `PIC S9(9) COMP-5` item BY VALUE.
- **Inputs:** `formula`, a `PipelineInput` (the field `p2` is not used) and `q` in m^3/s.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The outlet pressure in Pa.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
CALL STATIC "rm_comp_pipeline_outlet_pressure" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN BY VALUE WS-Q BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> OUT-D (1..1) = 2000000
```

### pipeline_length

**In plain words:** Gives the pipe length that carries a given flow between two pressures.

- **Call:** `CALL STATIC "rm_comp_pipeline_length"` (see the example). PIPE-IN is a group of 11 `COMP-2` items in the order of the C struct `rm_comp_pipeline_input` (passed BY REFERENCE); the formula code is a `PIC S9(9) COMP-5` item BY VALUE.
- **Inputs:** `formula`, a `PipelineInput` (the field `length` is not used) and `q`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The length in m.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
CALL STATIC "rm_comp_pipeline_length" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN BY VALUE WS-Q BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> OUT-D (1..1) = 160000
```

### pipeline_diameter

**In plain words:** Gives the inner diameter that carries a given flow between two pressures.

- **Call:** `CALL STATIC "rm_comp_pipeline_diameter"` (see the example). PIPE-IN is a group of 11 `COMP-2` items in the order of the C struct `rm_comp_pipeline_input` (passed BY REFERENCE); the formula code is a `PIC S9(9) COMP-5` item BY VALUE.
- **Inputs:** `formula`, a `PipelineInput` (the field `diameter` is not used) and `q`.

  | Name | Unit |
  | --- | --- |
  | `sg` | 1 |
  | `t_avg` | K |
  | `length` | m |
  | `diameter` | m |
  | `p1` | Pa |
  | `p2` | Pa |
  | `z_avg` | no unit |
  | `efficiency` | no unit |
  | `viscosity` | Pa s |
  | `t_std` | K |
  | `p_std` | Pa |
  | `q` | m^3/s |
  | `formula` | no unit; 0 Weymouth, 1 Panhandle A, 2 Panhandle B, 3 Spitzglass high, 4 Oliphant, 5 Fritzsche, 6 Muller, 7 IGT |

- **Result:** The diameter in m.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
CALL STATIC "rm_comp_pipeline_diameter" USING BY VALUE WS-FORMULA BY REFERENCE PIPE-IN BY VALUE WS-Q BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> OUT-D (1..1) = 0.34
```

### isothermal_choke_pressure_ratio

**In plain words:** Tells you how far the pressure can fall along a long pipe at constant temperature before the flow reaches its maximum.

- **Call:** `CALL STATIC "rm_comp_isothermal_choke_pressure_ratio"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isothermal_choke_pressure_ratio_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `loss` (no unit): `f L / D`, finite and at least 0.

  | Name | Unit |
  | --- | --- |
  | `loss` | 1 |

- **Result:** The ratio `p1 / p2*` (no unit).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 40 TO D-1
CALL STATIC "rm_comp_isothermal_choke_pressure_ratio" USING BY VALUE D-1 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 6.69344892804
```

### isothermal_mass_flux

**In plain words:** Tells you how much gas per area flows through a long pipe at constant temperature when you know the pressure at both ends.

- **Call:** `CALL STATIC "rm_comp_isothermal_mass_flux"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isothermal_mass_flux_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `p1`, `p2` (Pa): inlet and outlet pressure, `0 < p2 <= p1`. - `temperature` (K): the gas temperature. `gas_constant` (J/(kg K)): the gas constant of the gas. - `friction_factor` (no unit): the Darcy factor. `length`, `diameter` (m): the pipe length and inner diameter.

  | Name | Unit |
  | --- | --- |
  | `p1` | Pa |
  | `p2` | Pa |
  | `temperature` | K |
  | `gas_constant` | J/(kg K) |
  | `friction_factor` | 1 |
  | `length` | m |
  | `diameter` | m |

- **Result:** `IsothermalFlow` with `mass_flux` (kg/(m^2 s)), `outlet_pressure` (Pa) and `choked`. `out` holds 3 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 500000 TO D-1
MOVE 450000 TO D-2
MOVE 300 TO D-3
MOVE 287.05 TO D-4
MOVE 0.02 TO D-5
MOVE 100 TO D-6
MOVE 0.05 TO D-7
CALL STATIC "rm_comp_isothermal_mass_flux" USING BY VALUE D-1 D-2 D-3 D-4 D-5 D-6 D-7 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 117.121458382, 450000, 0
```

### isothermal_outlet_pressure

**In plain words:** Tells you the pressure at the end of a long pipe at constant temperature when you know the inlet pressure and the mass flux.

- **Call:** `CALL STATIC "rm_comp_isothermal_outlet_pressure"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isothermal_outlet_pressure_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** as [isothermal_mass_flux](#isothermal_mass_flux), with `p1` and `mass_flux` (kg/(m^2 s), at least 0) in place of `p1` and `p2`.

  | Name | Unit |
  | --- | --- |
  | `p1` | Pa |
  | `mass_flux` | kg/(m^2 s) |
  | `temperature` | K |
  | `gas_constant` | J/(kg K) |
  | `friction_factor` | 1 |
  | `length` | m |
  | `diameter` | m |

- **Result:** The outlet pressure `p2` (Pa).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 500000 TO D-1
MOVE 117.12 TO D-2
MOVE 300 TO D-3
MOVE 287.05 TO D-4
MOVE 0.02 TO D-5
MOVE 100 TO D-6
MOVE 0.05 TO D-7
CALL STATIC "rm_comp_isothermal_outlet_pressure" USING BY VALUE D-1 D-2 D-3 D-4 D-5 D-6 D-7 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 450001.322066
```

### isothermal_inlet_pressure

**In plain words:** Tells you the pressure at the start of a long pipe at constant temperature when you know the outlet pressure and the mass flux.

- **Call:** `CALL STATIC "rm_comp_isothermal_inlet_pressure"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_isothermal_inlet_pressure_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** as [isothermal_mass_flux](#isothermal_mass_flux), with `p2` and `mass_flux` (kg/(m^2 s), at least 0) in place of `p1` and `p2`.

  | Name | Unit |
  | --- | --- |
  | `p2` | Pa |
  | `mass_flux` | kg/(m^2 s) |
  | `temperature` | K |
  | `gas_constant` | J/(kg K) |
  | `friction_factor` | 1 |
  | `length` | m |
  | `diameter` | m |

- **Result:** The inlet pressure `p1` (Pa).
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 450000 TO D-1
MOVE 117.12 TO D-2
MOVE 300 TO D-3
MOVE 287.05 TO D-4
MOVE 0.02 TO D-5
MOVE 100 TO D-6
MOVE 0.05 TO D-7
CALL STATIC "rm_comp_isothermal_inlet_pressure" USING BY VALUE D-1 D-2 D-3 D-4 D-5 D-6 D-7 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 499998.811462
```

### adiabatic_mass_flux

**In plain words:** Tells you how much gas per area flows through a long insulated pipe when you know the pressure at both ends and the gas state at the start. It also gives the Mach numbers at both ends. Only the subsonic branch is solved.

- **Call:** `CALL STATIC "rm_comp_adiabatic_mass_flux"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_adiabatic_mass_flux_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `gamma` (no unit): the heat capacity ratio `k`, greater than 1. - `p1`, `p2` (Pa), `t1` (K): the inlet static pressure, the outlet pressure and the inlet static temperature. - `gas_constant` (J/(kg K)), `loss` (no unit): `f L / D` with the Darcy factor `f`; add the loss coefficient `K` of fittings to it.

  | Name | Unit |
  | --- | --- |
  | `gamma` | 1 |
  | `p1` | Pa |
  | `t1` | K |
  | `p2` | Pa |
  | `gas_constant` | J/(kg K) |
  | `loss` | 1 |

- **Result:** `AdiabaticFlow` with `mass_flux`, `mach1`, `mach2`, `temperature2` (K), `outlet_pressure` and `choked`. `out` holds 6 numbers, in the order of the C header.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 1.4 TO D-1
MOVE 300000 TO D-2
MOVE 300 TO D-3
MOVE 250000 TO D-4
MOVE 287.05 TO D-5
MOVE 0.5 TO D-6
CALL STATIC "rm_comp_adiabatic_mass_flux" USING BY VALUE D-1 D-2 D-3 D-4 D-5 D-6 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 625.641514037, 0.517225214918, 0.614298490441, 293.872049189, 250000, 0
```

### volumetric_flow_at_reference

**In plain words:** Turns a mass flow of gas into the volume flow at a pressure and temperature that you choose.

- **Call:** `CALL STATIC "rm_comp_volumetric_flow_at_reference"` (see the example). Each `D-n` is a `COMP-2` item, in the order of the Inputs table. The single-precision entry point is `rm_comp_volumetric_flow_at_reference_f32` (see `cobol/test/rmcall.cob` for the `COMP-1` carrier).
- **Inputs:** - `mass_flow` (kg/s, at least 0), `gas_constant` (J/(kg K)), `reference_pressure` (Pa), `reference_temperature` (K).

  | Name | Unit |
  | --- | --- |
  | `mass_flow` | kg/s |
  | `gas_constant` | J/(kg K) |
  | `reference_pressure` | Pa |
  | `reference_temperature` | K |

- **Result:** The volume flow in m^3/s.
- **Errors:** The status is not 0 and the result is not a number (NaN, or #NUM! in Excel).
  - An input is outside its allowed range (invalid input). Correct the input and call again.
  - No value exists, or the solver does not finish. Correct the input and call again.
- **Example:**

```cobol
MOVE 1 TO D-1
MOVE 287.05 TO D-2
MOVE 101325 TO D-3
MOVE 273.15 TO D-4
CALL STATIC "rm_comp_volumetric_flow_at_reference" USING BY VALUE D-1 D-2 D-3 D-4 BY REFERENCE OUT-TAB RM-DETAIL RETURNING WS-STATUS
*> result = 0.773823908216
```

## Measured calls

A worked example in each language is in the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/docs/guide/numbers-with-an-uncertainty.md).

A function with `_u` at the end takes measured numbers: values with standard deviations. Use the copybook `cobol/copy/RMCOMPU.cpy` (made by a tool; do not edit it). Values and deviations are in the order of the plain call. A deviation of zero means an exact input. A result with a note still has status 0. `RM-NOTE` holds the note: its low 8 bits are the kind (`RM-NOTE-NEAR-LIMIT` or `RM-NOTE-UNAVAILABLE`), and `RM-NOTE` divided by 256 is the position of the named input.

Not in this language: batch_kernel, isentropic_temperature_ratio_batch, normal_shock_pressure_ratio_batch, fanno_density_ratio_propagate, fanno_friction_parameter_propagate, fanno_pressure_ratio_propagate, fanno_temperature_ratio_propagate, fanno_total_pressure_ratio_propagate, fanno_velocity_ratio_propagate, fanno_mach_from_friction_parameter_propagate, fanno_mach_from_pressure_ratio_propagate, fanno_mach_from_temperature_ratio_propagate, fanno_mach_from_total_pressure_ratio_propagate, isentropic_area_ratio_propagate, isentropic_density_ratio_propagate, isentropic_pressure_ratio_propagate, isentropic_temperature_ratio_propagate, isentropic_mach_from_pressure_ratio_propagate, isentropic_mach_from_temperature_ratio_propagate, expansion_fan_mach_propagate, mach_angle_propagate, prandtl_meyer_angle_propagate, prandtl_meyer_mach_propagate, prandtl_meyer_max_angle_propagate, rayleigh_density_ratio_propagate, rayleigh_pressure_ratio_propagate, rayleigh_temperature_ratio_propagate, rayleigh_velocity_ratio_propagate, rayleigh_mach_from_pressure_ratio_propagate, rayleigh_mach_from_total_pressure_ratio_propagate, rayleigh_mach_from_total_temperature_ratio_propagate, rayleigh_total_pressure_ratio_propagate, rayleigh_total_temperature_ratio_propagate, isentropic_mach_from_area_ratio_propagate, isentropic_mach_from_density_ratio_propagate, normal_shock_density_ratio_propagate, normal_shock_mach_from_density_ratio_propagate, normal_shock_mach_from_downstream_mach_propagate, normal_shock_mach_from_pressure_ratio_propagate, normal_shock_mach_from_temperature_ratio_propagate, normal_shock_mach_from_total_pressure_ratio_propagate, normal_shock_mach_propagate, normal_shock_pitot_ratio_propagate, normal_shock_pressure_ratio_propagate, normal_shock_temperature_ratio_propagate, normal_shock_total_pressure_ratio_propagate, oblique_shock_deflection_propagate, oblique_shock_downstream_mach_propagate, oblique_shock_max_deflection_propagate, oblique_shock_max_deflection_wave_angle_propagate, oblique_shock_sonic_deflection_propagate, oblique_shock_sonic_wave_angle_propagate, oblique_shock_wave_angle_propagate, conical_shock_flow_taylor_maccoll_propagate, conical_shock_max_cone_angle_taylor_maccoll_propagate, conical_shock_wave_angle_taylor_maccoll_propagate, shock_polar_velocity_propagate, shock_polar_pressure_propagate, oblique_shock_regular_reflection_propagate, end_wall_reflected_shock_pressure_ratio_propagate, vibrational_gamma_propagate, vibrational_isentropic_mach_propagate, vibrational_isentropic_pressure_ratio_propagate, vibrational_normal_shock_propagate

The functions with the ending `_propagate` are the C functions that the `_u` entries call; you do not call them yourself. The 5 record functions of cones, polar curves, reflections and vibration (those with `-OUTS` in the copybook) write several results; their `_u` call has `RM-OUTS-ITEM` and `RM-COV` as shown in the copybook. `batch_kernel` and the batch functions work on arrays in Rust and have no COBOL entry.

## Release notes

The newest release is first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/CHANGELOG.md).

### Unreleased

- COBOL page: install, one example with its real output, how to read an error, and every function with inputs, units and result.
- The gate builds and runs the COBOL tests.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-compressible/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-compressible/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
