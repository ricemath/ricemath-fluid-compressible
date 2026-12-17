*> RMCALL: one static CALL for each function of the header, chosen by name.
*> L-SINGLE 0 calls the double function (COMP-2); 1 calls the _f32 function (COMP-1).
*> L-A1 and L-A2 are the arguments after gamma; L-BRANCH is the regime or branch code.
*> L-STATUS is -1 when the name is not known.
IDENTIFICATION DIVISION.
PROGRAM-ID. RMCALL.
DATA DIVISION.
WORKING-STORAGE SECTION.
*> GnuCOBOL 3.2 declares each C function without a prototype and passes BY VALUE COMP-1
*> as a double. A C float argument is read from the low 4 bytes of the floating register.
*> So each float goes in the low 4 bytes of a COMP-2 (F-x is the COMP-1, S-x the carrier).
01 W-G     .
   05 F-G  COMP-1.
   05 FILLER PIC X(4) VALUE LOW-VALUES.
01 S-G     REDEFINES W-G COMP-2.
01 W-1     .
   05 F-1  COMP-1.
   05 FILLER PIC X(4) VALUE LOW-VALUES.
01 S-1     REDEFINES W-1 COMP-2.
01 W-2     .
   05 F-2  COMP-1.
   05 FILLER PIC X(4) VALUE LOW-VALUES.
01 S-2     REDEFINES W-2 COMP-2.
01 S-OUT   COMP-1.
LINKAGE SECTION.
01 L-NAME    PIC X(43).
01 L-SINGLE  PIC 9.
01 L-G       COMP-2.
01 L-A1      COMP-2.
01 L-A2      COMP-2.
01 L-BRANCH  PIC S9(9) COMP-5.
01 L-OUT     COMP-2.
01 L-STATUS  PIC S9(9) COMP-5.
COPY RMCOMP.
PROCEDURE DIVISION USING L-NAME L-SINGLE L-G L-A1 L-A2 L-BRANCH L-OUT L-STATUS RM-DETAIL.
MAIN-PARA.
    MOVE L-G TO F-G
    MOVE L-A1 TO F-1
    MOVE L-A2 TO F-2
    MOVE 0 TO L-STATUS
    EVALUATE FUNCTION TRIM(L-NAME)
    WHEN "isentropic_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "isentropic_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "isentropic_density_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_density_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_density_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "isentropic_area_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_area_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_area_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "isentropic_mach_from_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_mach_from_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_mach_from_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "isentropic_mach_from_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_mach_from_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_mach_from_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "isentropic_mach_from_density_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_mach_from_density_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_mach_from_density_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "isentropic_mach_from_area_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_isentropic_mach_from_area_ratio" USING BY VALUE L-G L-A1 L-BRANCH BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_isentropic_mach_from_area_ratio_f32" USING BY VALUE S-G S-1 L-BRANCH BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_mach"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_mach" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_mach_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_density_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_density_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_density_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_total_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_total_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_total_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_pitot_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_pitot_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_pitot_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "oblique_shock_deflection"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_oblique_shock_deflection" USING BY VALUE L-G L-A1 L-A2 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_oblique_shock_deflection_f32" USING BY VALUE S-G S-1 S-2 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "oblique_shock_downstream_mach"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_oblique_shock_downstream_mach" USING BY VALUE L-G L-A1 L-A2 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_oblique_shock_downstream_mach_f32" USING BY VALUE S-G S-1 S-2 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "oblique_shock_max_deflection"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_oblique_shock_max_deflection" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_oblique_shock_max_deflection_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "oblique_shock_max_deflection_wave_angle"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_oblique_shock_max_deflection_wave_angle" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_oblique_shock_max_deflection_wave_angle_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "oblique_shock_sonic_wave_angle"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_oblique_shock_sonic_wave_angle" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_oblique_shock_sonic_wave_angle_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "oblique_shock_sonic_deflection"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_oblique_shock_sonic_deflection" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_oblique_shock_sonic_deflection_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "prandtl_meyer_angle"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_prandtl_meyer_angle" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_prandtl_meyer_angle_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "prandtl_meyer_max_angle"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_prandtl_meyer_max_angle" USING BY VALUE L-G BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_prandtl_meyer_max_angle_f32" USING BY VALUE S-G BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "prandtl_meyer_mach"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_prandtl_meyer_mach" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_prandtl_meyer_mach_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "expansion_fan_mach"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_expansion_fan_mach" USING BY VALUE L-G L-A1 L-A2 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_expansion_fan_mach_f32" USING BY VALUE S-G S-1 S-2 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "mach_angle"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_mach_angle" USING BY VALUE L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_mach_angle_f32" USING BY VALUE S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_density_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_density_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_density_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_velocity_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_velocity_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_velocity_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_total_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_total_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_total_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_friction_parameter"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_friction_parameter" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_friction_parameter_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_density_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_density_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_density_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_velocity_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_velocity_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_velocity_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_total_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_total_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_total_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_total_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_total_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_total_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_mach_from_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_mach_from_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_mach_from_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_mach_from_density_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_mach_from_density_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_mach_from_density_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_mach_from_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_mach_from_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_mach_from_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_mach_from_total_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_mach_from_total_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_mach_from_total_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "normal_shock_mach_from_downstream_mach"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_normal_shock_mach_from_downstream_mach" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_normal_shock_mach_from_downstream_mach_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_mach_from_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_mach_from_temperature_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_mach_from_temperature_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_mach_from_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_mach_from_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_mach_from_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_mach_from_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_mach_from_pressure_ratio" USING BY VALUE L-G L-A1 BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_mach_from_pressure_ratio_f32" USING BY VALUE S-G S-1 BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_mach_from_friction_parameter"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_mach_from_friction_parameter" USING BY VALUE L-G L-A1 L-BRANCH BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_mach_from_friction_parameter_f32" USING BY VALUE S-G S-1 L-BRANCH BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "fanno_mach_from_total_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_fanno_mach_from_total_pressure_ratio" USING BY VALUE L-G L-A1 L-BRANCH BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_fanno_mach_from_total_pressure_ratio_f32" USING BY VALUE S-G S-1 L-BRANCH BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_mach_from_total_temperature_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_mach_from_total_temperature_ratio" USING BY VALUE L-G L-A1 L-BRANCH BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_mach_from_total_temperature_ratio_f32" USING BY VALUE S-G S-1 L-BRANCH BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "rayleigh_mach_from_total_pressure_ratio"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_rayleigh_mach_from_total_pressure_ratio" USING BY VALUE L-G L-A1 L-BRANCH BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_rayleigh_mach_from_total_pressure_ratio_f32" USING BY VALUE S-G S-1 L-BRANCH BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN "oblique_shock_wave_angle"
        IF L-SINGLE = 0
            CALL STATIC "rm_comp_oblique_shock_wave_angle" USING BY VALUE L-G L-A1 L-A2 L-BRANCH BY REFERENCE L-OUT RM-DETAIL RETURNING L-STATUS
        ELSE
            CALL STATIC "rm_comp_oblique_shock_wave_angle_f32" USING BY VALUE S-G S-1 S-2 L-BRANCH BY REFERENCE S-OUT RM-DETAIL RETURNING L-STATUS
        END-IF
    WHEN OTHER
        MOVE -1 TO L-STATUS
    END-EVALUATE
    IF L-SINGLE = 1 AND L-STATUS = 0
        MOVE S-OUT TO L-OUT
    END-IF
    GOBACK.
