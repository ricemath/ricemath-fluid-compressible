--  Copyright (c) 2026 Kevin J. Rice
--  Check the measured overloads of the Fanno, inverse, Prandtl-Meyer and
--  normal-shock functions against the reference table. A row with fewer
--  than 3N+2 numbers has no standard deviations: it checks value and
--  gradient only. The nominal value must equal the plain result bit for bit.
pragma Style_Checks (Off);
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Fluid_Compressible;
with Ricemath_Fanno;
with Ricemath_Fanno_Inverse;
with Ricemath_Isentropic_Inverse;
with Ricemath_Normal_Shock;
with Ricemath_Normal_Shock_Inverse;
with Ricemath_Prandtl_Meyer;
with Ricemath_Oblique;
with Ricemath_Oblique_Wave;
with Ricemath_Rayleigh;
with Ricemath_Rayleigh_Inverse;

procedure Check_Measured_More is
   package F is new Ricemath_Fluid_Compressible.Numerics (Long_Float);
   package P_Fanno is new Ricemath_Fanno (Long_Float, F);
   package P_Fanno_Inverse is new Ricemath_Fanno_Inverse (Long_Float, F);
   package P_Isentropic_Inverse is new Ricemath_Isentropic_Inverse (Long_Float, F);
   package P_Normal_Shock is new Ricemath_Normal_Shock (Long_Float, F);
   package P_Normal_Shock_Inverse is new Ricemath_Normal_Shock_Inverse (Long_Float, F);
   package P_Prandtl_Meyer is new Ricemath_Prandtl_Meyer (Long_Float, F);
   package P_Oblique is new Ricemath_Oblique (Long_Float, F);
   package P_Oblique_Wave is new Ricemath_Oblique_Wave (Long_Float, F);
   package P_Rayleigh is new Ricemath_Rayleigh (Long_Float, F);
   package P_Rayleigh_Inverse is new Ricemath_Rayleigh_Inverse (Long_Float, F);
   Path     : constant String :=
     (if Ada.Command_Line.Argument_Count > 0
      then Ada.Command_Line.Argument (1)
      else "tests/data/uncertain_reference.tsv");
   File     : Ada.Text_IO.File_Type;
   Rows     : Natural := 0;
   Failures : Natural := 0;
   Max_Tok  : constant := 12;
   Tok      : array (1 .. Max_Tok) of Long_Float;
   Count    : Natural;
   M        : array (1 .. 3) of F.Measured;
   Branch   : Ricemath_Fluid_Compressible.Regime;
   Sbr      : Ricemath_Fluid_Compressible.Shock_Branch;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-12 * (1.0 + abs B));

   procedure Verify
     (Name : String;
      RR   : F.Measured_Result;
      PL   : F.Result;
      N    : Positive;
      Full : Boolean);
   procedure Verify
     (Name : String;
      RR   : F.Measured_Result;
      PL   : F.Result;
      N    : Positive;
      Full : Boolean)
   is
      Value : constant Long_Float := Tok (N + (if Full then N else 0) + 1);
      First : constant Positive := N + (if Full then N else 0) + 2;
      Good  : Boolean := RR.Ok and then PL.Ok;
   begin
      Rows := Rows + 1;
      if Good then
         Good := RR.Item.Value = PL.Value and then Close (RR.Item.Value, Value);
         for K in 1 .. N loop
            Good := Good and then Close (RR.Grad (K), Tok (First + K - 1));
         end loop;
         if Full then
            Good := Good and then Close (RR.Item.Std_Dev, Tok (First + N));
         end if;
      end if;
      if not Good then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("MISMATCH " & Name);
         if RR.Ok then
            for K in 1 .. N loop
               Ada.Text_IO.Put_Line
                 ("  grad" & K'Image & Long_Float'Image (RR.Grad (K))
                  & " want" & Long_Float'Image (Tok (First + K - 1)));
            end loop;
            Ada.Text_IO.Put_Line
              ("  value" & Long_Float'Image (RR.Item.Value) & " want"
               & Long_Float'Image (Value));
         else
            Ada.Text_IO.Put_Line ("  failed");
         end if;
      end if;
   end Verify;

   procedure Row (Line : String);
   pragma Annotate
     (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
      "one flat dispatch over the table columns of a reference row");
   procedure Row (Line : String) is
      Pos   : Positive := Line'First;
      Field : Natural := 0;
      Start : Positive;
      Name_Last : Natural := 0;
      Br    : String (1 .. 8) := [others => ' '];
      Br_Len : Natural := 0;
   begin
      Count := 0;
      while Pos <= Line'Last + 1 loop
         Start := Pos;
         while Pos <= Line'Last and then Line (Pos) /= ASCII.HT loop
            Pos := Pos + 1;
         end loop;
         Field := Field + 1;
         if Field = 1 then
            Name_Last := Pos - 1;
         elsif Field = 2 then
            Br_Len := Natural'Min (Pos - Start, 8);
            Br (1 .. Br_Len) := Line (Start .. Start + Br_Len - 1);
         elsif Pos > Start and then Count < Max_Tok then
            Count := Count + 1;
            Tok (Count) := Long_Float'Value (Line (Start .. Pos - 1));
         end if;
         Pos := Pos + 1;
      end loop;
      Branch :=
        (if Br_Len >= 3 and then Br (1 .. 3) = "sup"
         then Ricemath_Fluid_Compressible.Supersonic
         else Ricemath_Fluid_Compressible.Subsonic);
      Sbr :=
        (if Br_Len >= 3 and then Br (1 .. 3) = "str"
         then Ricemath_Fluid_Compressible.Strong
         else Ricemath_Fluid_Compressible.Weak);
      declare
         Name : constant String := Line (Line'First .. Name_Last);
         N    : constant Natural :=
           (if Name = "expansion_fan_mach" then 3
            elsif Name = "mach_angle" or else Name = "prandtl_meyer_max_angle" then 1
            elsif Name = "oblique_shock_deflection" or else Name = "oblique_shock_downstream_mach"
              or else Name = "oblique_shock_wave_angle" then 3 else 2);
         Full : constant Boolean := Count = 3 * N + 2;
      begin
         if Count /= 2 * N + 1 and then not Full then
            return;
         end if;
         for K in 1 .. N loop
            M (K) :=
              (Tok (K), (if Full then Tok (N + K) else 0.01 * Tok (K)));
         end loop;
      if Name = "expansion_fan_mach" then
         declare
            RR : constant F.Measured_Result := P_Prandtl_Meyer.Expansion_Fan_Mach (M (1), M (2), M (3));
            PL : constant F.Result := P_Prandtl_Meyer.Expansion_Fan_Mach (M (1).Value, M (2).Value, M (3).Value);
         begin
            Verify (Name, RR, PL, 3, Full);
         end;
      elsif Name = "mach_angle" then
         declare
            RR : constant F.Measured_Result := P_Prandtl_Meyer.Mach_Angle (M (1));
            PL : constant F.Result := P_Prandtl_Meyer.Mach_Angle (M (1).Value);
         begin
            Verify (Name, RR, PL, 1, Full);
         end;
      elsif Name = "fanno_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno.Fanno_Temperature_Ratio (M (1), M (2));
            PL : constant F.Result := P_Fanno.Fanno_Temperature_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno.Fanno_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Fanno.Fanno_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_density_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno.Fanno_Density_Ratio (M (1), M (2));
            PL : constant F.Result := P_Fanno.Fanno_Density_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_velocity_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno.Fanno_Velocity_Ratio (M (1), M (2));
            PL : constant F.Result := P_Fanno.Fanno_Velocity_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_total_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno.Fanno_Total_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Fanno.Fanno_Total_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_friction_parameter" then
         declare
            RR : constant F.Measured_Result := P_Fanno.Fanno_Friction_Parameter (M (1), M (2));
            PL : constant F.Result := P_Fanno.Fanno_Friction_Parameter (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_mach_from_friction_parameter" then
         declare
            RR : constant F.Measured_Result := P_Fanno_Inverse.Fanno_Mach_From_Friction_Parameter (M (1), M (2), Branch);
            PL : constant F.Result := P_Fanno_Inverse.Fanno_Mach_From_Friction_Parameter (M (1).Value, M (2).Value, Branch);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_mach_from_total_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno_Inverse.Fanno_Mach_From_Total_Pressure_Ratio (M (1), M (2), Branch);
            PL : constant F.Result := P_Fanno_Inverse.Fanno_Mach_From_Total_Pressure_Ratio (M (1).Value, M (2).Value, Branch);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_mach_from_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno_Inverse.Fanno_Mach_From_Temperature_Ratio (M (1), M (2));
            PL : constant F.Result := P_Fanno_Inverse.Fanno_Mach_From_Temperature_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "fanno_mach_from_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Fanno_Inverse.Fanno_Mach_From_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Fanno_Inverse.Fanno_Mach_From_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "isentropic_mach_from_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Isentropic_Inverse.Isentropic_Mach_From_Temperature_Ratio (M (1), M (2));
            PL : constant F.Result := P_Isentropic_Inverse.Isentropic_Mach_From_Temperature_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "isentropic_mach_from_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Isentropic_Inverse.Isentropic_Mach_From_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Isentropic_Inverse.Isentropic_Mach_From_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "isentropic_mach_from_density_ratio" then
         declare
            RR : constant F.Measured_Result := P_Isentropic_Inverse.Isentropic_Mach_From_Density_Ratio (M (1), M (2));
            PL : constant F.Result := P_Isentropic_Inverse.Isentropic_Mach_From_Density_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "isentropic_mach_from_area_ratio" then
         declare
            RR : constant F.Measured_Result := P_Isentropic_Inverse.Isentropic_Mach_From_Area_Ratio (M (1), M (2), Branch);
            PL : constant F.Result := P_Isentropic_Inverse.Isentropic_Mach_From_Area_Ratio (M (1).Value, M (2).Value, Branch);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_density_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock.Normal_Shock_Density_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock.Normal_Shock_Density_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_mach" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock.Normal_Shock_Mach (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock.Normal_Shock_Mach (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_mach_from_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_mach_from_density_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Density_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Density_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_mach_from_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Temperature_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Temperature_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_mach_from_downstream_mach" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Downstream_Mach (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Downstream_Mach (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_mach_from_total_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Total_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock_Inverse.Normal_Shock_Mach_From_Total_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_pitot_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock.Normal_Shock_Pitot_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock.Normal_Shock_Pitot_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock.Normal_Shock_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock.Normal_Shock_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock.Normal_Shock_Temperature_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock.Normal_Shock_Temperature_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "normal_shock_total_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Normal_Shock.Normal_Shock_Total_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Normal_Shock.Normal_Shock_Total_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "oblique_shock_deflection" then
         declare
            RR : constant F.Measured_Result := P_Oblique.Oblique_Shock_Deflection (M (1), M (2), M (3));
            PL : constant F.Result := P_Oblique.Oblique_Shock_Deflection (M (1).Value, M (2).Value, M (3).Value);
         begin
            Verify (Name, RR, PL, 3, Full);
         end;
      elsif Name = "oblique_shock_downstream_mach" then
         declare
            RR : constant F.Measured_Result := P_Oblique.Oblique_Shock_Downstream_Mach (M (1), M (2), M (3));
            PL : constant F.Result := P_Oblique.Oblique_Shock_Downstream_Mach (M (1).Value, M (2).Value, M (3).Value);
         begin
            Verify (Name, RR, PL, 3, Full);
         end;
      elsif Name = "oblique_shock_max_deflection" then
         declare
            RR : constant F.Measured_Result := P_Oblique.Oblique_Shock_Max_Deflection (M (1), M (2));
            PL : constant F.Result := P_Oblique.Oblique_Shock_Max_Deflection (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "oblique_shock_max_deflection_wave_angle" then
         declare
            RR : constant F.Measured_Result := P_Oblique.Oblique_Shock_Max_Deflection_Wave_Angle (M (1), M (2));
            PL : constant F.Result := P_Oblique.Oblique_Shock_Max_Deflection_Wave_Angle (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "oblique_shock_sonic_deflection" then
         declare
            RR : constant F.Measured_Result := P_Oblique.Oblique_Shock_Sonic_Deflection (M (1), M (2));
            PL : constant F.Result := P_Oblique.Oblique_Shock_Sonic_Deflection (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "oblique_shock_sonic_wave_angle" then
         declare
            RR : constant F.Measured_Result := P_Oblique.Oblique_Shock_Sonic_Wave_Angle (M (1), M (2));
            PL : constant F.Result := P_Oblique.Oblique_Shock_Sonic_Wave_Angle (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "oblique_shock_wave_angle" then
         declare
            RR : constant F.Measured_Result := P_Oblique_Wave.Oblique_Shock_Wave_Angle (M (1), M (2), M (3), Sbr);
            PL : constant F.Result := P_Oblique_Wave.Oblique_Shock_Wave_Angle (M (1).Value, M (2).Value, M (3).Value, Sbr);
         begin
            Verify (Name, RR, PL, 3, Full);
         end;
      elsif Name = "prandtl_meyer_angle" then
         declare
            RR : constant F.Measured_Result := P_Prandtl_Meyer.Prandtl_Meyer_Angle (M (1), M (2));
            PL : constant F.Result := P_Prandtl_Meyer.Prandtl_Meyer_Angle (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "prandtl_meyer_max_angle" then
         declare
            RR : constant F.Measured_Result := P_Prandtl_Meyer.Prandtl_Meyer_Max_Angle (M (1));
            PL : constant F.Result := P_Prandtl_Meyer.Prandtl_Meyer_Max_Angle (M (1).Value);
         begin
            Verify (Name, RR, PL, 1, Full);
         end;
      elsif Name = "prandtl_meyer_mach" then
         declare
            RR : constant F.Measured_Result := P_Prandtl_Meyer.Prandtl_Meyer_Mach (M (1), M (2));
            PL : constant F.Result := P_Prandtl_Meyer.Prandtl_Meyer_Mach (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh.Rayleigh_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Rayleigh.Rayleigh_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh.Rayleigh_Temperature_Ratio (M (1), M (2));
            PL : constant F.Result := P_Rayleigh.Rayleigh_Temperature_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_density_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh.Rayleigh_Density_Ratio (M (1), M (2));
            PL : constant F.Result := P_Rayleigh.Rayleigh_Density_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_velocity_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh.Rayleigh_Velocity_Ratio (M (1), M (2));
            PL : constant F.Result := P_Rayleigh.Rayleigh_Velocity_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_total_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh.Rayleigh_Total_Temperature_Ratio (M (1), M (2));
            PL : constant F.Result := P_Rayleigh.Rayleigh_Total_Temperature_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_total_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh.Rayleigh_Total_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Rayleigh.Rayleigh_Total_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_mach_from_total_temperature_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh_Inverse.Rayleigh_Mach_From_Total_Temperature_Ratio (M (1), M (2), Branch);
            PL : constant F.Result := P_Rayleigh_Inverse.Rayleigh_Mach_From_Total_Temperature_Ratio (M (1).Value, M (2).Value, Branch);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_mach_from_total_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh_Inverse.Rayleigh_Mach_From_Total_Pressure_Ratio (M (1), M (2), Branch);
            PL : constant F.Result := P_Rayleigh_Inverse.Rayleigh_Mach_From_Total_Pressure_Ratio (M (1).Value, M (2).Value, Branch);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      elsif Name = "rayleigh_mach_from_pressure_ratio" then
         declare
            RR : constant F.Measured_Result := P_Rayleigh_Inverse.Rayleigh_Mach_From_Pressure_Ratio (M (1), M (2));
            PL : constant F.Result := P_Rayleigh_Inverse.Rayleigh_Mach_From_Pressure_Ratio (M (1).Value, M (2).Value);
         begin
            Verify (Name, RR, PL, 2, Full);
         end;
      else
         return;
      end if;
      end;
   end Row;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            Row (Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   --  Correlated, seam and near-limit cases of the forms added last.
   declare
      Full_R : constant F.Correlation (1 .. 2, 1 .. 2) :=
        [[1.0, 1.0], [1.0, 1.0]];
      G      : constant F.Measured := (1.4, 0.01);
      Mc     : constant F.Measured := (2.0, 0.05);
      Corr   : constant F.Measured_Result :=
        P_Rayleigh.Rayleigh_Pressure_Ratio (G, Mc, Full_R);
      Ind    : constant F.Measured_Result :=
        P_Rayleigh.Rayleigh_Pressure_Ratio (G, Mc);
      Seam   : constant F.Measured_Result :=
        P_Normal_Shock.Normal_Shock_Pressure_Ratio (G, (1.0, 0.1));
      Near   : constant F.Measured_Result :=
        P_Rayleigh.Rayleigh_Pressure_Ratio (G, (0.05, 0.1));
      Ok     : Boolean;
   begin
      Rows := Rows + 3;
      Ok :=
        Corr.Ok and then Ind.Ok
        and then Close
          (Corr.Item.Std_Dev,
           abs (Corr.Grad (1) * 0.01 + Corr.Grad (2) * 0.05))
        and then Close
          (Ind.Item.Std_Dev,
           F.Sqrt ((Ind.Grad (1) * 0.01) ** 2 + (Ind.Grad (2) * 0.05) ** 2));
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("MISMATCH correlated rayleigh_pressure_ratio");
      end if;
      if not (Seam.Ok and then Seam.Remark.Near_Limit) then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("MISMATCH seam normal_shock_pressure_ratio");
      end if;
      if not (Near.Ok and then Near.Remark.Near_Limit
              and then F.Image (Near.Remark) = "near_limit: mach")
      then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("MISMATCH near_limit rayleigh_pressure_ratio");
      end if;
   end;
   Ada.Text_IO.Put_Line (Rows'Image & " rows," & Failures'Image & " failures");
   if Rows = 0 or else Failures > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Check_Measured_More;
